mod outskirts;
mod supply;
mod timber;

use super::{
    mesh::{
        CLOTH, COLORS, CONTACT, LIT, Mesh, PAINT, SIGN, SLEEVE, SOLID, TOWN, UNLIT, Vertex, rgb,
    },
    winter::{BODY_JOINTS, Bones, HAND_JOINTS, HandBones, Rig, Winter},
};
use crate::interface::{
    Overlay,
    equipment::{Model, Preview},
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec2, Vec3, vec3};
use snowstrike::{
    arena::{Map, Part, PropKind, outskirts::Outskirts},
    player::Player,
    throws::{Kind, Launcher},
    training::{MAX_PLAYERS, Mode, Rules, Training},
    view::{Camera, GRIP_TWIST, Hands, VIEW, actor::Actor, palm_frame, smooth},
    weapons::{Gadget, Gun, Slot},
};
use std::{collections::BTreeMap, ops::Range};
use wgpu::util::DeviceExt;

pub const ICON_GRID: (u32, u32) = (6, 6);
pub const ICON_COUNT: usize = (ICON_GRID.0 * ICON_GRID.1) as usize;
pub const CELL: u32 = 160;
pub const PREVIEWS: (u32, u32) = (1280, 720);
pub const HAND_BASE: usize = 12;
pub const ITEM_BASE: usize = 23;
pub const BLADE: usize = 11;
pub const SHADOW_TILE: u32 = 2048;
const SPLITS: [f32; 4] = [10.5, 21., 52.5, 105.];

// Each split covers the bounding sphere of a slice of the camera frustum.
// Align its centre to whole texels in light space to keep still shadows from
// swimming as the player walks. Leave room for tall casters behind the eye.
fn cascades(camera: Camera, sun: Vec3) -> ([Mat4; 4], [f32; 4]) {
    let view = Mat4::look_at_rh(Vec3::ZERO, -sun, Vec3::Y);
    let slope = (camera.fov.to_radians() * 0.5).tan() * VIEW.length() / VIEW.y;
    let mut near = 0.04;
    let mut pitch = [0.; 4];
    let projections = std::array::from_fn(|i| {
        let far = SPLITS[i];
        let center = camera.eye + camera.orientation * Vec3::NEG_Z * ((near + far) * 0.5);
        let radius = (slope * far).hypot((far - near) * 0.5) * 1.002;
        near = far;
        pitch[i] = radius * 2. / SHADOW_TILE as f32;
        let mid = view.transform_point3(center);
        let aligned = (mid / pitch[i]).round() * pitch[i];
        Mat4::orthographic_rh(
            aligned.x - radius,
            aligned.x + radius,
            aligned.y - radius,
            aligned.y + radius,
            -mid.z - radius - 40.,
            -mid.z + radius,
        ) * view
    });
    (projections, pitch)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Frame {
    projection: [[f32; 4]; 4],
    inv_projection: [[f32; 4]; 4],
    camera: [[f32; 4]; 4],
    light: [[[f32; 4]; 4]; 4],
    split: [f32; 4],
    texel: [f32; 4],
    eye: [f32; 4],
    atmosphere: [f32; 4],
    sun: [f32; 4],
    lights: [[[f32; 4]; 2]; 24],
    // Bank zero holds the view arms and inventory icons. One more bank per
    // third-person character keeps all poses available in the shadow pass.
    hands: HandBones,
    actors: [Bones; MAX_PLAYERS - 1],
}

// Keep both arrays adjacent. WGSL indexes them as a single joint palette.
const _: () = assert!(size_of::<Frame>() <= 65536);

impl Frame {
    fn new(game: &Training) -> Self {
        let c = game.view.camera;
        let vp = c.projection();
        let town = game.ceremony.is_none() && !game.arena.pieces.is_empty();
        let sun = if town {
            Vec3::Z.rotate_x(-0.72).rotate_y(-0.55)
        } else {
            vec3(-0.365, 0.629, 0.686)
        };
        let (light, texel) = if town {
            cascades(c, sun)
        } else {
            let (w, h) = if game.ceremony.is_some() {
                (12., 10.)
            } else {
                (44., 40.)
            };
            let light = Mat4::orthographic_rh(-w, w, -h, h, 1., 145.)
                * Mat4::look_at_rh(sun * 70., Vec3::ZERO, Vec3::Y);
            ([light; 4], [0.; 4])
        };
        let mut lights = [[[0.; 4]; 2]; 24];
        let mut ground_count = 0;
        let count = if game.ceremony.is_some() {
            lights[0] = [[0., 3.8, 2.4, 10.], [2., 2., 2., 1.]];
            1
        } else {
            let mut candidates = game
                .arena
                .lights
                .iter()
                .filter(|l| !town || c.eye.distance_squared(l.position) < 74. * 74.)
                .collect::<Vec<_>>();
            if candidates.len() > lights.len() {
                candidates.select_nth_unstable_by_key(lights.len(), |l| {
                    c.eye.distance_squared(l.position).to_bits()
                });
                candidates.truncate(lights.len());
            }
            if town {
                // The snow samples only the first group. Buildings receive both.
                candidates.sort_by_key(|l| !l.ground);
                ground_count = candidates.partition_point(|l| l.ground);
            }
            for (pair, light) in lights.iter_mut().zip(&candidates) {
                let fade = if town {
                    ((74. - c.eye.distance(light.position)) / 22.).clamp(0., 1.)
                } else {
                    1.
                };
                let mut color = Vec3::from(light.tint.map(f32::from)) / 255.;
                if town {
                    color = color.powf(2.2) * 1.08;
                }
                let tint = color * (light.energy * fade);
                *pair = [
                    light.position.extend(light.range).to_array(),
                    tint.extend(light.attenuation).to_array(),
                ];
            }
            candidates.len()
        };
        Self {
            projection: vp.to_cols_array_2d(),
            inv_projection: vp.inverse().to_cols_array_2d(),
            camera: Mat4::from_rotation_translation(c.orientation, c.eye).to_cols_array_2d(),
            light: light.map(|m| m.to_cols_array_2d()),
            texel,
            split: SPLITS,
            eye: c.eye.extend(count as f32).to_array(),
            sun: sun.extend(ground_count as f32).to_array(),
            atmosphere: if town && let Some(level) = &game.arena.outskirts {
                if level.storm.outside(c.eye) {
                    [0.81, 0.9, 1., 0.21]
                } else {
                    [0.53, 0.59, 0.78, 0.0036]
                }
            } else if town {
                [0.53, 0.59, 0.78, 0.0048]
            } else {
                [0.529, 0.588, 0.718, 0.008]
            },
            lights,
            hands: [Mat4::IDENTITY.to_cols_array_2d(); HAND_JOINTS],
            actors: [[Mat4::IDENTITY.to_cols_array_2d(); BODY_JOINTS]; MAX_PLAYERS - 1],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Instance {
    model: [[f32; 4]; 4],
    params: [f32; 4],
    tint: [f32; 4],
}

impl Instance {
    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        const ATTRIBS: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
            7=>Float32x4,8=>Float32x4,9=>Float32x4,10=>Float32x4,11=>Float32x4,12=>Float32x4];
        wgpu::VertexBufferLayout {
            array_stride: size_of::<Self>() as _,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &ATTRIBS,
        }
    }

    fn new(model: Mat4, material: f32, mode: f32) -> Self {
        Self {
            model: model.to_cols_array_2d(),
            params: [material, mode, 0., 0.],
            tint: [1.; 4],
        }
    }
    fn unlit(model: Mat4, tint: [f32; 4]) -> Self {
        Self {
            tint,
            ..Self::new(model, UNLIT, 0.)
        }
    }
    fn team(mut self, blue: bool) -> Self {
        self.params[2] = if blue { 1. } else { 0. };
        self
    }

    fn actor(mut self, bank: usize, pose: &Actor) -> Self {
        self.params[3] = (HAND_JOINTS + bank * BODY_JOINTS) as f32;
        self.tint[3] = pose.face as u8 as f32;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    World,
    Casters(usize),
    Scenery,
    Contact,
    Effect,
    Cloud,
    Hands,
    Preview,
    Tablet(usize),
    Icon(usize),
}

// Clip local bounds against the six projection planes. A prop behind the
// player can still cast a visible shadow, so test the two views independently.
fn intersects(clip: Mat4, center: Vec3, half: Vec3) -> bool {
    let [x, y, z, w] = std::array::from_fn(|i| clip.row(i));
    [w + x, w - x, w + y, w - y, z, w - z]
        .into_iter()
        .all(|plane| plane.dot(center.extend(1.)) + plane.truncate().abs().dot(half) >= -0.001)
}

struct Call {
    mesh: Range<u32>,
    instances: Range<u32>,
    layer: Layer,
}

#[derive(Default)]
struct Batches {
    instances: Vec<Instance>,
    calls: Vec<Call>,
}

impl Batches {
    // Maps/objectives.gd draws a dashed, unshaded perimeter. The centre
    // of the collision box is one metre above the zone's ground anchor.
    fn territory(
        &mut self,
        mesh: &Range<u32>,
        zone: &snowstrike::arena::district::Area,
        team: usize,
    ) {
        let [r, g, b] = rgb([0xff8563, 0x82daff][team]);
        let origin = zone.center + Vec3::Y * (0.065 - 1.);
        for (axis, across) in [(Vec3::X, Vec3::Z), (Vec3::Z, Vec3::X)] {
            let length = axis.dot(zone.size);
            let count = (length * 0.5).ceil();
            let scale = axis * (length / count * 0.7) + across * 0.13 + Vec3::Y * 0.025;
            for side in [-0.5, 0.5] {
                let edge = origin + across * (across.dot(zone.size) * side);
                for i in 0..count as usize {
                    let at = edge + axis * (length * ((i as f32 + 0.5) / count - 0.5));
                    let pose = Mat4::from_scale_rotation_translation(scale, Quat::IDENTITY, at);
                    self.push(Layer::Effect, mesh, Instance::unlit(pose, [r, g, b, 1.]));
                }
            }
        }
    }

    fn push(&mut self, layer: Layer, mesh: &Range<u32>, instance: Instance) {
        let at = self.instances.len() as u32;
        self.instances.push(instance);
        if let Some(last) = self.calls.last_mut()
            && last.layer == layer
            && last.mesh == *mesh
        {
            last.instances.end += 1;
        } else {
            self.calls.push(Call {
                mesh: mesh.clone(),
                instances: at..at + 1,
                layer,
            });
        }
    }
}

#[derive(Default)]
struct Library {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}

impl Library {
    fn add(&mut self, mesh: &Mesh) -> Range<u32> {
        let first = self.indices.len() as u32;
        let base = self.vertices.len() as u32;
        self.vertices.extend_from_slice(&mesh.vertices);
        self.indices.extend(mesh.indices.iter().map(|&i| i + base));
        first..self.indices.len() as u32
    }
}

pub struct Scene {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    instances: wgpu::Buffer,
    rig: Rig,
    cube: Range<u32>,
    stage: Range<u32>,
    podium: [Range<u32>; 2],
    sphere: Range<u32>,
    sleeve: Range<u32>,
    plane: Range<u32>,
    town: Vec<Range<u32>>,
    signs: super::district::Regions,
    outskirts: outskirts::Scenery,
    supply: supply::Models,
    timber: timber::Models,
    props: BTreeMap<PropKind, (Range<u32>, f32)>,
    frozen: Range<u32>,
    orbs: Vec<Range<u32>>,
    items: [Range<u32>; 13],
    drop_fit: [Mat4; 10],
    projectiles: [Range<u32>; 3],
    turret_base: Range<u32>,
    turret_head: Range<u32>,
    blade: Range<u32>,
    world_blade: Range<u32>,
    parts: Vec<Range<u32>>,
    arms: [Range<u32>; 4],
    batches: Batches,
    icons: Batches,
    preview_fit: [Mat4; ICON_COUNT],
    pub extents: [Vec2; ICON_COUNT],
}

fn bounds(mesh: &Mesh) -> (Vec3, Vec3) {
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    for v in &mesh.vertices {
        let p = Vec3::from(v.position);
        lo = lo.min(p);
        hi = hi.max(p);
    }
    ((lo + hi) * 0.5, hi - lo)
}

// Fit the diagonal of long barrels once so spinning a model cannot zoom it.
fn preview_fit(mesh: &Mesh) -> Mat4 {
    let (center, span) = bounds(mesh);
    let size = if span.z > span.x * 1.3 {
        span.length() * 1.04
    } else {
        span.max_element() * 1.62
    };
    Mat4::from_scale(Vec3::splat(2. / size.max(0.01))) * Mat4::from_translation(-center)
}

fn uniform_scale(pos: Vec3, size: f32) -> Mat4 {
    Mat4::from_scale_rotation_translation(Vec3::splat(size), Quat::IDENTITY, pos)
}

// Orthographic preview cameras in UI/career_menu.gd. Center a projectile using
// its transformed bounding box and the blade using its projected vertices.
fn silhouette(mesh: &Mesh, round: bool) -> (Mat4, Vec2) {
    silhouette_at(mesh, round, 0.)
}

fn silhouette_at(mesh: &Mesh, round: bool, yaw: f32) -> (Mat4, Vec2) {
    let view = if round {
        Mat4::look_at_rh(vec3(2., 1., 3.), Vec3::ZERO, Vec3::Y)
    } else {
        Mat4::from_rotation_z(0.19)
            * Mat4::look_at_rh(vec3(3., 1.15, -1.15), Vec3::ZERO, Vec3::Y)
            * Mat4::from_rotation_y(yaw)
    };
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    for v in &mesh.vertices {
        let mut p = Vec3::from(v.position);
        if !round {
            p = view.transform_point3(p);
        }
        lo = lo.min(p);
        hi = hi.max(p);
    }
    let mut center = (lo + hi) * 0.5;
    let mut size = hi - lo;
    if round {
        center = view.transform_point3(center);
        size = view.x_axis.truncate().abs() * size.x
            + view.y_axis.truncate().abs() * size.y
            + view.z_axis.truncate().abs() * size.z;
    }
    let width = size.truncate().max_element() * 1.03;
    (
        Mat4::from_scale(Vec3::splat(2. / width)) * Mat4::from_translation(-center) * view,
        size.truncate() / width,
    )
}

fn buffer<T: Pod>(
    device: &wgpu::Device,
    label: &str,
    items: &[T],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents: bytemuck::cast_slice(items),
        usage,
    })
}

impl Scene {
    pub fn new(device: &wgpu::Device, signs: super::district::Regions) -> Result<Self> {
        let mut library = Library::default();
        let winter = Winter::load()?;
        let parts = winter.parts.iter().map(|mesh| library.add(mesh)).collect();
        let arms = [
            library.add(&winter.left[0]),
            library.add(&winter.left[1]),
            library.add(&winter.right[0]),
            library.add(&winter.right[1]),
        ];
        let mitten = library.add(&winter.icon);
        let cube = library.add(&Mesh::cube());
        let stage = library.add(&Mesh::stage());
        let podium = [0xf46d50, 0x42bffe].map(|accent| library.add(&Mesh::podium(accent)));
        let sphere = library.add(&Mesh::sphere(9, 6));
        let sleeve = library.add(&Mesh::sleeve());
        let plane = library.add(&Mesh::plane());
        let outskirts = outskirts::Scenery::new(&mut library);
        let supply = supply::Models::new(&mut library);
        let timber = timber::Models::new(&mut library);
        let town = Part::ALL
            .iter()
            .map(|&part| super::district::load(part).map(|m| library.add(&m)))
            .collect::<Result<Vec<_>>>()?;
        // Assets/kit.gd uses painted materials on front/ meshes. Other props
        // also have vertex colours, but retain the scene's full illumination.
        macro_rules! prop {
            ($kind:ident, $file:literal, $material:expr) => {
                (
                    PropKind::$kind,
                    (
                        library.add(&Mesh::prop(include_bytes!(concat!(
                            "../../../Assets/models/",
                            $file,
                            ".glb"
                        )))?),
                        $material,
                    ),
                )
            };
        }
        let props = BTreeMap::from([
            prop!(Fir, "front/fir", PAINT),
            prop!(Tree, "front/tree", PAINT),
            prop!(Barrier, "front/barrier", PAINT),
            prop!(Garage, "front/garage", PAINT),
            prop!(Tower, "front/tower", PAINT),
            prop!(Snowman, "front/snowman", PAINT),
            prop!(Lamp, "front/lamp", PAINT),
            prop!(Bench, "front/bench", PAINT),
            prop!(Crate, "front/crate", PAINT),
            prop!(Arch, "arch", LIT),
            prop!(Birch, "birch1", LIT),
            prop!(Board0, "board0", LIT),
            prop!(Board1, "board1", LIT),
            prop!(Flats0, "flats0", LIT),
            prop!(Flats1, "flats1", LIT),
            prop!(Lab, "lab", LIT),
            prop!(Sign0, "sign0", LIT),
            prop!(Sign1, "sign1", LIT),
            prop!(Slide, "slidebase", LIT),
            prop!(Swings, "swings", LIT),
            prop!(Van0, "van0", LIT),
            prop!(Van1, "van1", LIT),
        ]);
        let frozen = library.add(&Mesh::prop(include_bytes!(
            "../../../Assets/models/frozen.glb"
        ))?);
        let mut icons = Batches::default();
        let mut extents = [Vec2::ONE; ICON_COUNT];
        let mut fits = [Mat4::IDENTITY; ICON_COUNT];
        let blade = library.add(&Mesh::blade(true));
        let mut items = [const { 0..0 }; 13];
        let mut drop_fit = [Mat4::IDENTITY; 10];
        for gun in Gun::ALL {
            let bytes: &[u8] = match gun {
                Gun::Frost => include_bytes!("../../../Assets/models/front/mini.glb"),
                Gun::Blizzard => include_bytes!("../../../Assets/models/front/standard.glb"),
                Gun::Flurry => include_bytes!("../../../Assets/models/front/flurry.glb"),
                Gun::Avalanche => include_bytes!("../../../Assets/models/front/heavy.glb"),
                Gun::Icicle => include_bytes!("../../../Assets/models/front/icicle.glb"),
                Gun::Snowstorm => include_bytes!("../../../Assets/models/front/snowstorm.glb"),
                Gun::Lobber => include_bytes!("../../../Assets/models/front/lobber.glb"),
                Gun::Polar => include_bytes!("../../../Assets/models/front/polar.glb"),
                Gun::Guided => include_bytes!("../../../Assets/models/front/seeker.glb"),
            };
            let mesh = Mesh::prop(bytes)?;
            let (center, span) = bounds(&mesh);
            let length = if gun.slot() == Slot::Primary {
                1.55
            } else {
                1.05
            };
            drop_fit[gun as usize] =
                Mat4::from_scale(Vec3::splat(length / span.max_element().max(0.01)))
                    * Mat4::from_translation(-center);
            let range = library.add(&mesh);
            let icon = ITEM_BASE + gun as usize;
            fits[icon] = preview_fit(&mesh);
            let (pose, size) = silhouette(&mesh, false);
            icons.push(Layer::Icon(icon), &range, Instance::new(pose, PAINT, 3.));
            extents[icon] = size;
            items[gun as usize] = range;
        }
        let projectiles = [
            library.add(&Mesh::prop(include_bytes!(
                "../../../Assets/models/front/jet.glb"
            ))?),
            library.add(&Mesh::prop(include_bytes!(
                "../../../Assets/models/front/sentry_pod.glb"
            ))?),
            library.add(&Mesh::prop(include_bytes!(
                "../../../Assets/models/front/fort_pod.glb"
            ))?),
        ];
        let mut turret = Mesh::prop(include_bytes!(
            "../../../Assets/models/front/sentry_base.glb"
        ))?;
        let head = Mesh::prop(include_bytes!(
            "../../../Assets/models/front/sentry_head.glb"
        ))?;
        // Adjacent ranges draw together in the catalog. In a match the head
        // rotates independently, with the original base fixed to the floor.
        let turret_base = library.add(&turret);
        let turret_head = library.add(&head);
        turret.vertices.extend(head.vertices);
        for (gadget, mesh) in [
            (
                Gadget::Rocket,
                Mesh::prop(include_bytes!("../../../Assets/models/front/rocket.glb"))?,
            ),
            (Gadget::Turret, turret),
            (
                Gadget::Fort,
                Mesh::prop(include_bytes!("../../../Assets/models/front/igloo.glb"))?,
            ),
        ] {
            let range = if gadget == Gadget::Turret {
                turret_base.start..turret_head.end
            } else {
                library.add(&mesh)
            };
            let icon = ITEM_BASE + gadget as usize;
            let yaw = if gadget == Gadget::Fort { 1.36 } else { 0. };
            let (pose, size) = silhouette_at(&mesh, false, yaw);
            icons.push(Layer::Icon(icon), &range, Instance::new(pose, PAINT, 3.));
            fits[icon] = preview_fit(&mesh);
            extents[icon] = size;
            items[gadget as usize] = range;
        }
        let small = Mesh::blade(false);
        let world_blade = library.add(&small);
        let (pose, size) = silhouette(&small, false);
        icons.push(
            Layer::Icon(BLADE),
            &world_blade,
            Instance::new(pose, PAINT, 3.),
        );
        extents[BLADE] = size;
        let basic = Mesh::prop(include_bytes!("../../../Assets/models/front/orb0.glb"))?;
        let variants = [
            include_bytes!("../../../Assets/models/front/orb1.glb").as_slice(),
            include_bytes!("../../../Assets/models/front/orb2.glb").as_slice(),
            include_bytes!("../../../Assets/models/front/orb3.glb").as_slice(),
            include_bytes!("../../../Assets/models/front/orb4.glb").as_slice(),
        ];
        let mut orbs = Vec::new();
        for kind in 0..=10 {
            let mut mesh = if (1..=4).contains(&kind) {
                Mesh::prop(variants[kind - 1])?
            } else {
                basic.clone()
            };
            mesh.details(kind);
            fits[kind] = preview_fit(&mesh);
            let range = library.add(&mesh);
            let (model, extent) = silhouette(&mesh, true);
            extents[kind] = extent;
            icons.push(Layer::Icon(kind), &range, Instance::new(model, PAINT, 3.));
            let grip = palm_frame(vec3(-0.84, -0.32, 1.85), vec3(-0.39, 0.92, 0.08));
            let ortho = Mat4::from_scale(Vec3::splat(2. / 0.54));
            let wrist = Mat4::from_scale_rotation_translation(
                Vec3::splat(1.08),
                grip,
                vec3(0.026, 0.004, 0.),
            );
            let held = Mat4::from_scale_rotation_translation(
                Vec3::splat(0.81),
                Quat::from_rotation_y(GRIP_TWIST),
                vec3(-0.077, 0.003, 0.173),
            );
            icons.push(
                Layer::Icon(HAND_BASE + kind),
                &mitten,
                Instance::new(ortho * wrist, CLOTH + 3., 3.),
            );
            icons.push(
                Layer::Icon(HAND_BASE + kind),
                &range,
                Instance::new(ortho * held, PAINT, 3.),
            );
            orbs.push(range);
        }
        let vertices = buffer(
            device,
            "model vertices",
            &library.vertices,
            wgpu::BufferUsages::VERTEX,
        );
        let indices = buffer(
            device,
            "model indices",
            &library.indices,
            wgpu::BufferUsages::INDEX,
        );
        let instances = Self::instance_buffer(device, 2048);
        Ok(Self {
            vertices,
            indices,
            instances,
            rig: winter.rig,
            cube,
            stage,
            podium,
            sphere,
            sleeve,
            plane,
            town,
            signs,
            outskirts,
            supply,
            timber,
            props,
            frozen,
            orbs,
            items,
            drop_fit,
            projectiles,
            turret_base,
            turret_head,
            blade,
            world_blade,
            parts,
            arms,
            batches: Batches::default(),
            icons,
            preview_fit: fits,
            extents,
        })
    }

    fn instance_buffer(device: &wgpu::Device, count: usize) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("scene instances"),
            size: (size_of::<Instance>() * count) as _,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    pub fn stage(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        game: &Training,
        icons: bool,
        overlay: &Overlay,
    ) -> Frame {
        let mut frame = Frame::new(game);
        self.batches.calls.clear();
        self.batches.instances.clear();
        self.tablet(&overlay.delivery, game.view.timer);
        let b = &mut self.batches;
        let preview = overlay.equipment().and_then(|editor| editor.preview());
        if let Some(Preview { model, angle }) = preview {
            let (mesh, icon) = match model {
                Model::Gun(gun) => (&self.items[gun as usize], ITEM_BASE + gun as usize),
                Model::Gadget(g) => (&self.items[g as usize], ITEM_BASE + g as usize),
                Model::Orb(kind) => (&self.orbs[kind as usize], kind as usize),
            };
            let pose = Mat4::from_rotation_x(angle.y)
                * Mat4::from_rotation_y(angle.x)
                * self.preview_fit[icon];
            b.push(Layer::Preview, mesh, Instance::new(pose, PAINT, 3.));
            if !icons {
                // Only the spinning model changes during a drag. There is one
                // instance and the atlas has already been populated.
                queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(&b.instances));
                return frame;
            }
        }
        let projectile =
            |gadget: Gadget| &self.projectiles[gadget as usize - Gadget::Rocket as usize];
        let held_item = |p: &Player, close: bool| {
            if let Some(gadget) = p.guns.active_gadget() {
                if gadget.is_pod() {
                    projectile(gadget)
                } else {
                    &self.items[gadget as usize]
                }
            } else if let Some(gun) = p.guns.current() {
                &self.items[gun as usize]
            } else if p.guns.slot == Slot::Blade {
                if close {
                    &self.blade
                } else {
                    &self.world_blade
                }
            } else {
                &self.orbs[p.hand.kind as usize]
            }
        };
        let mut skater = |b: &mut Batches, bank: usize, target: &Player, actor: &Actor| {
            let (model, held) = self.rig.actor(&mut frame.actors[bank], target, actor);
            for (i, part) in self.parts.iter().enumerate() {
                let blue = target.team == 1 && matches!(i, 1..=3);
                b.push(
                    Layer::World,
                    part,
                    Instance::new(model, CLOTH + i as f32, 0.)
                        .team(blue)
                        .actor(bank, actor),
                );
            }
            if actor.show_item(target) {
                b.push(
                    Layer::World,
                    held_item(target, false),
                    Instance::new(held, PAINT, 0.),
                );
            }
        };
        if let Some(stage) = &game.ceremony {
            b.push(
                Layer::World,
                &self.stage,
                Instance::new(Mat4::IDENTITY, SOLID, 0.),
            );
            for (rank, p) in stage.winners.iter().enumerate() {
                b.push(
                    Layer::World,
                    &self.podium[stage.team],
                    Instance::new(Mat4::from_translation(p.position), SOLID, 0.),
                );
                skater(b, rank, p, &Actor::portrait(p, stage.time, rank));
            }
            self.upload(device, queue, icons);
            return frame;
        }
        if let Some(mega) = &game.rules.mega {
            self.supply
                .stage(b, game, mega, &overlay.delivery, &self.cube);
            for item in &mega.loot.items {
                let i = item.gun as usize;
                let time = game.view.timer;
                let at = item.position + Vec3::Y * (0.06 * (time * 3. + item.id as f32).sin());
                let angle = time * 0.64 + item.id as f32;
                let pose = Mat4::from_rotation_translation(Quat::from_rotation_y(angle), at)
                    * self.drop_fit[i];
                b.push(Layer::World, &self.items[i], Instance::new(pose, PAINT, 0.));
            }
        }
        for u in &game.arena.units {
            let pose = Mat4::from_rotation_translation(Quat::from_rotation_y(u.yaw), u.position);
            if u.gadget == Gadget::Turret {
                b.push(
                    Layer::World,
                    &self.turret_base,
                    Instance::new(Mat4::from_translation(u.position), PAINT, 0.),
                );
                b.push(
                    Layer::World,
                    &self.turret_head,
                    Instance::new(pose, PAINT, 0.),
                );
            } else {
                b.push(
                    Layer::World,
                    &self.items[u.gadget as usize],
                    Instance::new(pose, PAINT, 0.),
                );
            }
        }
        for block in game.arena.blocks.iter().chain(&game.arena.decorations) {
            if let Some(tile) = block.tile {
                let model = Mat4::from_scale_rotation_translation(
                    block.size,
                    Quat::from_mat3(&block.basis()),
                    block.center,
                );
                b.push(
                    Layer::World,
                    &self.cube,
                    Instance::new(model, f32::from(tile), 0.),
                );
            }
        }
        for prop in &game.arena.props {
            let (mesh, material) = &self.props[&prop.kind];
            let pose = Mat4::from_scale_rotation_translation(
                prop.scale,
                Quat::from_rotation_y(prop.yaw),
                prop.at,
            );
            b.push(Layer::World, mesh, Instance::new(pose, *material, 0.));
        }
        if !game.arena.pieces.is_empty() {
            let ground = game.arena.blocks[0].size;
            b.push(
                Layer::World,
                &self.plane,
                outskirts::snow(Mat4::from_scale(ground), game.arena.outskirts.is_some()),
            );
            let eye = game.view.camera.eye;
            let (signs, range) = if let Some(level) = &game.arena.outskirts {
                self.outskirts.stage(b, game, level, &self.cube);
                (Outskirts::signs(), 65.)
            } else {
                (game.arena.district.as_ref().unwrap().signs, 70.)
            };
            for sign in signs {
                if sign.at.distance_squared(eye) > range * range {
                    continue;
                }
                let region = self.signs[sign.text];
                let pose = Mat4::from_scale_rotation_translation(
                    vec3(region[2] * sign.pixels, 1., region[3] * sign.pixels),
                    Quat::from_rotation_y(sign.yaw)
                        * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
                    sign.at,
                );
                let mut instance = Instance::new(pose, SIGN, 0.);
                instance.tint = region.map(|v| v / super::district::LABEL_SIZE as f32);
                b.push(Layer::Contact, &self.plane, instance);
            }
            let projection = Mat4::from_cols_array_2d(&frame.projection);
            let lights = frame.light.map(|m| Mat4::from_cols_array_2d(&m));
            if let Some(level) = &game.arena.outskirts {
                self.timber.stage(b, &level.timber, projection, &lights);
            }
            let mut visible = Vec::new();
            let mut shadows = [const { Vec::new() }; 4];
            for piece in &game.arena.pieces {
                if let Some(gate) = piece.gate
                    && game
                        .arena
                        .district
                        .as_ref()
                        .is_some_and(|d| d.gates[gate].open)
                {
                    continue;
                }
                let d2 = piece.pose.w_axis.truncate().distance_squared(eye);
                if piece.distance > 0. && d2 > piece.distance * piece.distance {
                    continue;
                }
                if d2 < 76. * 76.
                    && let Some(shadow) = piece.contact
                {
                    b.push(
                        Layer::Contact,
                        &self.plane,
                        Instance::new(shadow, CONTACT, 0.),
                    );
                }
                let (min, size) = piece.part.bounds().expect("loaded town mesh");
                let half = size * 0.5;
                let center = min + half;
                if intersects(projection * piece.pose, center, half) {
                    visible.push(piece);
                }
                for (casters, light) in shadows.iter_mut().zip(lights) {
                    if intersects(light * piece.pose, center, half) {
                        casters.push(piece);
                    }
                }
            }
            let casters = shadows
                .into_iter()
                .enumerate()
                .map(|(i, list)| (Layer::Casters(i), list));
            for (layer, mut list) in std::iter::once((Layer::Scenery, visible)).chain(casters) {
                list.sort_unstable_by_key(|p| p.part);
                for piece in list {
                    b.push(
                        layer,
                        &self.town[piece.part as usize],
                        Instance::new(piece.pose, TOWN, 0.),
                    );
                }
            }
        }
        if let Some(i) = game.motion.transit.highlight {
            let [a, z] = game.arena.transit.lines[i].wire;
            let span = z - a;
            let pose = Mat4::from_scale_rotation_translation(
                vec3(1., span.length(), 1.),
                Quat::from_rotation_arc(Vec3::Y, span.normalize()),
                (a + z) * 0.5,
            );
            b.push(Layer::World, &self.sleeve, Instance::new(pose, SLEEVE, 0.));
        }
        let snowman = &self.props[&PropKind::Snowman].0;

        if game.rules.mode == Mode::Capture {
            for (i, tile) in [6., 9.].into_iter().enumerate() {
                let carrier = game.rules.carrier(i, &game.players);
                if carrier.is_some_and(|p| p.id == game.players[0].id) {
                    continue;
                }
                let (at, scale) = carrier.map_or((game.rules.bases[i], 1.), |p| {
                    (p.position + Vec3::Y * 2.08, 0.45)
                });
                let yaw = if i == 0 { -1. } else { 1. } * std::f32::consts::FRAC_PI_2;
                let pose = uniform_scale(at, scale) * Mat4::from_rotation_y(yaw);
                b.push(Layer::World, snowman, Instance::new(pose, PAINT, 0.));
                let band = pose
                    * Mat4::from_translation(Vec3::Y * 1.28)
                    * Mat4::from_scale(vec3(0.88, 0.16, 0.88));
                b.push(Layer::World, &self.cube, Instance::new(band, tile, 0.));
            }
        } else if let Some(assault) = &game.rules.assault {
            let district = game.arena.district.as_ref().unwrap();
            for (i, zone) in district.current().zones.iter().enumerate() {
                b.territory(&self.cube, zone, assault.owner(i));
            }
        } else if game.rules.mode == Mode::League {
            let segments = (Rules::RADIUS * 7.8).round() as u32;
            for i in 0..segments {
                let angle = std::f32::consts::TAU * i as f32 / segments as f32;
                let pose = Mat4::from_rotation_y(angle)
                    * Mat4::from_translation(vec3(0., 0.05, Rules::RADIUS))
                    * Mat4::from_scale(vec3(0.61, 0.1, 0.21));
                b.push(Layer::World, &self.cube, Instance::new(pose, 11., 0.));
            }
        }

        let mut bank = 0;
        for (index, target) in game.players.iter().enumerate() {
            if index == game.focus() {
                continue;
            }
            if target.hp == 0 {
                b.push(
                    Layer::World,
                    if game.rules.mode == Mode::Freeze {
                        &self.frozen
                    } else {
                        snowman
                    },
                    Instance::new(
                        Mat4::from_rotation_translation(
                            Quat::from_rotation_y(target.yaw),
                            target.position,
                        ),
                        PAINT,
                        0.,
                    ),
                );
            } else {
                skater(b, bank, target, &game.actors[index]);
                bank += 1;
            }
        }

        for ball in &game.sim.balls {
            let k = ball.shot.kind as usize;
            let dir = ball.velocity.normalize_or_zero();
            let q = if dir.length_squared() > 0. && dir.y.abs() < 0.998 {
                Quat::from_mat4(&Mat4::look_to_rh(Vec3::ZERO, dir, Vec3::Y).inverse())
            } else {
                Quat::IDENTITY
            };
            let model = Mat4::from_rotation_translation(q, ball.position);
            let mesh = match ball.launcher {
                Launcher::Gadget(gadget) => projectile(gadget),
                _ if ball.shot.kind == Kind::Shard => &self.orbs[0],
                _ => &self.orbs[k],
            };
            b.push(Layer::World, mesh, Instance::new(model, PAINT, 0.));
            let (offset, size, col) = if ball.launcher == Launcher::Gadget(Gadget::Rocket) {
                (0.61, vec3(0.085, 0.085, 1.05), 0xffaf48)
            } else {
                (0.19, vec3(0.059, 0.059, 0.36), COLORS[k])
            };
            let trail = model * Mat4::from_translation(Vec3::Z * offset) * Mat4::from_scale(size);
            b.push(
                Layer::Effect,
                &self.cube,
                Instance::unlit(trail, Vec3::from(rgb(col)).extend(1.).to_array()),
            );
        }

        let local = game.viewer();
        let v = &game.view;
        let palm = self.rig.pivots[1];
        let blade = local.guns.slot == Slot::Blade;
        let gun = local.guns.firearm();
        let scope = local.guns.current() == Some(Gun::Polar);
        let hands = if let Some(gun) = gun {
            Hands::gun(gun, local.guns.refill, v)
        } else if blade {
            Hands::icicle(v.action, v.sway, palm)
        } else {
            Hands::overhand(local, &game.motion, v.pose, v.sway, v.run, palm)
        };
        self.rig.hands(&mut frame.hands, &hands, blade);
        if local.hp > 0 && (!scope || v.aim < 0.89) {
            let poses = [hands.left, hands.left, hands.sleeve, hands.right];
            for (i, mesh) in self.arms.iter().enumerate() {
                b.push(
                    Layer::Hands,
                    mesh,
                    Instance::new(poses[i], CLOTH + 2. + (i % 2) as f32, 1.).team(local.team == 1),
                );
            }
        }
        if local.hp > 0 && hands.visible {
            let item = held_item(local, true);
            let mut instance = Instance::new(
                hands.ball,
                PAINT,
                if blade || gun.is_some() { 1. } else { 2. },
            );
            if scope {
                instance.params[2] = smooth(0.55, 0.93, v.aim);
            }
            b.push(Layer::Hands, item, instance);
        }

        if game.settings.fx {
            let mut seed = 0x65d1b32_u32;
            let mut random = || {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 8) as f32 / 16777216.
            };
            let town = !game.arena.pieces.is_empty();
            let size = if town {
                Vec2::splat(48.)
            } else {
                (game.arena.map.extents().as_vec2() + Vec2::splat(3.)) * 2.
            };
            let base = if town {
                v.camera.eye + Vec3::Y * 3.
            } else {
                Vec3::Y * 7.
            };
            let flakes = if game.arena.map == Map::Courtyard {
                2300
            } else {
                1450
            };
            let gravity = if game
                .arena
                .outskirts
                .as_ref()
                .is_some_and(|o| o.storm.outside(v.camera.eye))
            {
                vec3(17., -4., 4.)
            } else {
                vec3(0.18, -0.58, 0.025)
            };
            for _ in 0..flakes {
                let t = (random() * 7. + (v.timer * 24.).floor() / 24.).rem_euclid(7.);
                let pos =
                    base + vec3(
                        (random() - 0.5) * size.x,
                        random() * if town { 8. } else { 6. },
                        (random() - 0.5) * size.y,
                    ) + vec3(0.6, -1., 0.1).normalize() * (0.45 + random() * 0.6) * t
                        + gravity * (0.5 * t * t);
                if pos.y > 0. {
                    let flake = Mat4::from_scale_rotation_translation(
                        vec3(0.046, 0.046, 0.001),
                        v.camera.orientation,
                        pos,
                    );
                    b.push(Layer::Effect, &self.cube, Instance::unlit(flake, [1.; 4]));
                }
            }
            for burst in &game.bursts {
                use snowstrike::training::BurstSource;
                let color = match burst.source {
                    BurstSource::Out => [1.; 3],
                    BurstSource::Impact(k) => rgb(COLORS[k as usize]),
                    BurstSource::Salvo => rgb(0xffbb52),
                };
                let age = burst.age;
                let scale = burst.scale;
                let count = ((if burst.big { 37. } else { 18. }) * scale.sqrt()).round() as u32;
                for i in 0..count {
                    let direction =
                        vec3(random() - 0.5, random(), random() - 0.5).normalize_or_zero();
                    let velocity =
                        direction * (1.5 + random() * if burst.big { 5.4 } else { 2.3 }) * scale;
                    let pos = burst.origin + velocity * age - Vec3::Y * 6. * age * age;
                    let size =
                        (0.46 + 0.76 * random()) * scale * if burst.big { 0.105 } else { 0.055 };
                    let model = uniform_scale(pos, size) * Mat4::from_rotation_y(i as f32);
                    b.push(
                        Layer::Effect,
                        &self.cube,
                        Instance::unlit(model, Vec3::from(color).extend(1.).to_array()),
                    );
                }
            }
        }
        for cloud in &game.sim.clouds {
            for i in 0..22 {
                let y = 1. - (i as f32 + 0.5) / 11.;
                let axis = Vec3::Z.rotate_y(i as f32 * 2.4);
                let offset = if i == 0 {
                    Vec3::ZERO
                } else {
                    (axis * (1. - y * y).sqrt() + Vec3::Y * y) * 2.5
                };
                let model = uniform_scale(cloud.center + offset, if i == 0 { 8. } else { 5. });
                b.push(
                    Layer::Cloud,
                    &self.sphere,
                    Instance::unlit(model, [0.87, 0.9, 1., 0.43]),
                );
            }
        }
        if let Some(target) = overlay.selected_timber(game) {
            self.timber.selection(b, target);
        }
        self.upload(device, queue, icons);
        frame
    }

    fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, icons: bool) {
        let b = &mut self.batches;
        if icons {
            for call in &self.icons.calls {
                for i in call.instances.clone() {
                    b.push(call.layer, &call.mesh, self.icons.instances[i as usize]);
                }
            }
        }
        let bytes = bytemuck::cast_slice(&b.instances);
        if self.instances.size() < bytes.len() as u64 {
            self.instances = Self::instance_buffer(device, b.instances.len().next_power_of_two());
        }
        queue.write_buffer(&self.instances, 0, bytes);
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, layer: Layer) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_vertex_buffer(1, self.instances.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        for call in &self.batches.calls {
            if call.layer != layer {
                continue;
            }
            if let Layer::Icon(i) = layer {
                let x = (i as u32 % ICON_GRID.0) * CELL;
                let y = (i as u32 / ICON_GRID.0) * CELL;
                pass.set_viewport(x as f32, y as f32, CELL as f32, CELL as f32, 0., 1.);
                pass.set_scissor_rect(x, y, CELL, CELL);
            } else if let Layer::Tablet(i) = layer {
                let x = i as u32 * 640;
                pass.set_viewport(x as f32, 0., 640., 640., 0., 1.);
                pass.set_scissor_rect(x, 0, 640, 640);
            } else if layer == Layer::Preview {
                pass.set_viewport(0., 0., 720., 720., 0., 1.);
                pass.set_scissor_rect(0, 0, 720, 720);
            }
            pass.draw_indexed(call.mesh.clone(), 0, call.instances.clone());
        }
    }
}
