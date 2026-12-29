//! Procedural landmarks and weather from Maps/outskirts.gd and polygon_art.gd.
use super::{Batches, Instance, Layer, Library, Mesh, Range, Vertex};
use crate::render::mesh::{BLIZZARD, ENAMEL, GROUND, RINGS};
use glam::{Mat4, Quat, Vec3, vec3};
use snowstrike::{
    arena::outskirts::{ANTENNAS, CAMPS, COLORS, Outskirts},
    training::Training,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const RED: u32 = 0xdf573b;
const NAVY: u32 = 0x293558;
const SNOW: u32 = 0xdde9fc;
const GOLD: u32 = 0xffbd51;

fn triangle(mesh: &mut Mesh, a: Vec3, b: Vec3, c: Vec3, color: u32) {
    // SurfaceTool uses clockwise faces. Keep the two-sided material on the flags.
    let normal = (c - a).cross(b - a).normalize();
    let first = mesh.vertices.len() as u32;
    mesh.vertices
        .extend([a, b, c].map(|p| Vertex::painted(p, normal, [0.; 2], color)));
    mesh.indices.extend(first..first + 3);
}

fn tube(mesh: &mut Mesh, a: Vec3, b: Vec3, r: f32, color: u32) {
    let axis = (b - a).normalize();
    let up = if axis.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
    let normal = axis.cross(up).normalize() * r;
    let ring = |j| Quat::from_axis_angle(axis, j as f32 * TAU / 6.) * normal;
    for j in 0..6 {
        let (u, v) = (ring(j), ring(j + 1));
        triangle(mesh, a + u, b + u, a + v, color);
        triangle(mesh, b + u, b + v, a + v, color);
    }
}

// SurfaceTool smooths each vertex across all facets sharing its position.
// Retain the face normal in the unused skin weights for the one-sided depth pass.
fn finish(mut mesh: Mesh) -> Mesh {
    let mut normals = std::collections::HashMap::new();
    let key = |v: &Vertex| v.position.map(|x| if x == 0. { 0 } else { x.to_bits() });
    for v in &mesh.vertices {
        *normals.entry(key(v)).or_insert(Vec3::ZERO) += Vec3::from(v.normal);
    }
    for v in &mut mesh.vertices {
        let n = Vec3::from(v.normal);
        v.weights = n.extend(0.).to_array();
        v.normal = normals[&key(v)].try_normalize().unwrap_or(n).to_array();
    }
    mesh
}

fn garland(length: f32, color: u32) -> Mesh {
    let mut mesh = Mesh::default();
    let mut prev = Vec3::ZERO;
    for j in 1..=20 {
        let t = j as f32 / 20.;
        let next = vec3(length * t, -(t * PI).sin() * 1.05, 0.);
        tube(&mut mesh, prev, next, 0.027, NAVY);
        triangle(
            &mut mesh,
            prev.lerp(next, 0.18),
            prev.lerp(next, 0.82),
            prev.lerp(next, 0.5) - Vec3::Y * 0.64,
            [color, SNOW, GOLD][j % 3],
        );
        prev = next;
    }
    finish(mesh)
}

fn radar(levels: usize) -> Mesh {
    let mut mesh = Mesh::default();
    let up = Vec3::Y * 2.;
    for k in 0..levels {
        let color = [RED, SNOW][k % 2];
        for j in 0..4 {
            let a = vec3(1., 2. * k as f32, 1.).rotate_y(j as f32 * FRAC_PI_2);
            let b = a.rotate_y(FRAC_PI_2);
            tube(&mut mesh, a, a + up, 0.12, color);
            tube(&mut mesh, a, b, 0.09, NAVY);
            tube(&mut mesh, a, b + up, 0.065, color);
            tube(&mut mesh, b, a + up, 0.065, color);
        }
    }
    let pole = up * levels as f32;
    let center = pole + up;
    tube(&mut mesh, pole - up, center, 0.24, NAVY);
    let normal = vec3(0.34, 0.67, 0.68).normalize();
    let tangent = Vec3::X.cross(normal).normalize();
    let edge = |j| {
        center
            + normal * 1.58
            + Quat::from_axis_angle(normal, j as f32 * TAU / 20.) * tangent * 3.35
    };
    for j in 0..20 {
        let (a, b) = (edge(j), edge(j + 1));
        triangle(&mut mesh, center, a, b, [0x98b5dc, SNOW][j % 2]);
        tube(&mut mesh, a, b, 0.07, RED);
        tube(&mut mesh, center, a, 0.044, NAVY);
        if j % 5 == 0 {
            tube(&mut mesh, a, center + normal * 3.65, 0.042, NAVY);
        }
    }
    tube(
        &mut mesh,
        center + normal * 3.39,
        center + normal * 3.93,
        0.36,
        GOLD,
    );
    finish(mesh)
}

pub(super) struct Scenery {
    slopes: [Range<u32>; 2],
    jump: [Range<u32>; 2],
    landmarks: Vec<(Range<u32>, Mat4)>,
}

impl Scenery {
    pub fn new(library: &mut Library) -> Self {
        let mut hill = Mesh::default();
        hill.frustum::<true, 12>(Vec3::ZERO, 0.14, 0.5, 1., 0xffffff);
        let mut ridge = Mesh::default();
        ridge.frustum::<true, 9>(Vec3::ZERO, 13. / 174., 0.5, 1., 0xffffff);
        let mut rings = Mesh::default();
        for (i, (r, color)) in [(1.65, 0x152038), (1.48, 0x6cfff8), (1.32, 0x26548a)]
            .into_iter()
            .enumerate()
        {
            rings.frustum::<true, 16>(Vec3::Y * i as f32 * 0.04, r, r, 0.06, color);
        }
        let mut arrows = Mesh::default();
        for j in 0..3 {
            for side in [-1., 1.] {
                arrows.bar(
                    vec3(side * 0.32, 0.12, j as f32 * 0.48 - 0.64),
                    vec3(0.78, 0.03, 0.17),
                    Quat::from_rotation_y(-side * 0.52),
                    0xffffff,
                );
            }
        }
        let mut landmarks = vec![
            (library.add(&radar(9)), Mat4::IDENTITY),
            (
                library.add(&garland(28., 0xe14332)),
                Mat4::from_translation(vec3(174., 4., 119.)),
            ),
        ];
        for (i, (x, z)) in CAMPS.into_iter().enumerate() {
            let quarter = Mat4::from_rotation_y(i as f32 * FRAC_PI_2);
            for (p, length) in [
                (vec3(-11.21, 4.2, 165.), 22.42),
                (vec3(x - 10., 4., z - 8.), 20.),
            ] {
                landmarks.push((
                    library.add(&garland(length, COLORS[i])),
                    quarter * Mat4::from_translation(p),
                ));
            }
            if let Some((x, z)) = ANTENNAS[i] {
                let pose = Mat4::from_rotation_translation(
                    Quat::from_rotation_y(i as f32),
                    vec3(x, 0., z),
                );
                landmarks.push((library.add(&radar(4 + i)), quarter * pose));
            }
        }
        Self {
            slopes: [library.add(&hill), library.add(&ridge)],
            jump: [library.add(&rings), library.add(&arrows)],
            landmarks,
        }
    }

    pub fn stage(&self, b: &mut Batches, game: &Training, level: &Outskirts, cube: &Range<u32>) {
        let eye = game.view.camera.eye;
        for (i, mesh) in self.slopes.iter().enumerate() {
            for hill in Outskirts::hills()
                .iter()
                .filter(|h| usize::from(h.distant) == i)
            {
                let pose = Mat4::from_scale_rotation_translation(
                    hill.size,
                    Quat::from_rotation_y(hill.yaw),
                    hill.center,
                );
                b.push(Layer::World, mesh, snow(pose, true));
            }
        }
        for (mesh, pose) in &self.landmarks {
            if pose.w_axis.truncate().distance_squared(eye) <= 280. * 280. {
                b.push(Layer::World, mesh, Instance::new(*pose, ENAMEL, 0.));
            }
        }
        for (mesh, material) in self.jump.iter().zip([RINGS, 40.]) {
            for i in 0..4 {
                let angle = Quat::from_rotation_y(i as f32 * FRAC_PI_2);
                for at in Outskirts::trampolines(i) {
                    let pose = Mat4::from_rotation_translation(angle, at);
                    b.push(Layer::World, mesh, Instance::new(pose, material, 0.));
                }
            }
        }
        if level.storm.phase > 0 {
            for width in [2., 2.04, 2.1] {
                let size = level.storm.radius as f32 * width;
                let pose = Mat4::from_scale_rotation_translation(
                    vec3(size, 70., size),
                    Quat::IDENTITY,
                    Vec3::Y * 30.,
                );
                let mut veil = Instance::new(pose, BLIZZARD, 0.);
                veil.params[2] = game.view.timer;
                b.push(Layer::Cloud, cube, veil);
            }
        }
    }
}

pub(super) fn snow(model: Mat4, grid: bool) -> Instance {
    let mut floor = Instance::new(model, GROUND, 0.);
    floor.params[2] = if grid { 1. } else { 0. };
    floor
}
