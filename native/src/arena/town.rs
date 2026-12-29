//! Static data shared by Neighbourhood and Outskirts. Read only the authored
//! nodes and numeric attributes we use. No scripts or external paths are loaded.
mod geometry;
use super::{Arena, Block, Light, Shape, Surface, hull::Hull};
use glam::{Mat3, Mat4, Vec3, vec3};
use std::sync::OnceLock;

macro_rules! parts {
    ($($part:ident),* $(,)?)=>{
        #[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
        pub enum Part {$($part),*}
        impl Part {
            pub const ALL:&[Self]=&[$(Self::$part),*];
            pub(super) fn named(name:&str)->Option<Self> {
                match name {$(stringify!($part)=>Some(Self::$part),)* _=>None}
            }
            fn template(self)->&'static Template {
                match self {$(Self::$part=>{
                    static DATA:OnceLock<Template>=OnceLock::new();
                    DATA.get_or_init(||Template::read(include_str!(concat!("../../../Maps/District/",stringify!($part),".tscn"))))
                },)*}
            }
            fn mesh(self)->&'static [u8] {
                match self {$(Self::$part=>include_bytes!(concat!("../../../Maps/District/",stringify!($part),".res")),)*}
            }
        }
    };
}

parts!(
    Anchor,
    Annex,
    Arch,
    Birch,
    Boiler,
    Boost,
    Cable,
    Court,
    CourtMains,
    Cover1,
    Cover2,
    Cover3,
    Drums,
    Fence12,
    Fence16,
    Fence24,
    Fence32,
    Fence4,
    Fence8,
    Fir,
    FireEscape,
    Flats,
    Floe,
    Garage0,
    Garage1,
    Garage2,
    Garage3,
    Garage4,
    Garage5,
    Gate,
    HeatExchange,
    Hoop,
    Lamp,
    Lookout,
    Marker,
    Pallets340,
    Pallets515,
    Pallets716,
    Pavilion,
    Pennant,
    Pipe16,
    Pipe24,
    Pipe8,
    Play0,
    Play1,
    Play2,
    PloughBank,
    ReturnBend,
    Rope,
    School,
    SchoolMains,
    Seat,
    ServiceDeck,
    Slide300,
    Slide340,
    Slide450,
    Slide515,
    Slide540,
    Slide716,
    Snowbank,
    Snowman,
    Spruce,
    Steps300,
    Steps340,
    Steps450,
    Steps515,
    Steps540,
    Steps716,
    Stock,
    Swing,
    Target,
    Tower,
    Tube,
    Tyres,
    Van,
    Wall10,
    Wall14,
    Wall6,
    WallLanding
);

pub struct Piece {
    pub part: Part,
    pub pose: Mat4,
    pub contact: Option<Mat4>,
    pub gate: Option<usize>,
    pub distance: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Node(&'static str);

impl Node {
    pub fn all(s: &'static str) -> impl Iterator<Item = Self> {
        s.split("[node ").skip(1).map(Self)
    }

    pub fn attribute(self, key: &str) -> &'static str {
        self.0
            .lines()
            .next()
            .unwrap()
            .split_once(key)
            .and_then(|(_, v)| v.split_once('"'))
            .map_or("", |(v, _)| v)
    }

    pub fn get(self, key: &str) -> &'static str {
        self.0
            .lines()
            .skip(1)
            .find_map(|line| line.strip_prefix(key)?.strip_prefix(" = "))
            .unwrap_or("")
    }

    pub fn number(self, key: &str) -> f32 {
        self.get(key).parse().unwrap_or_default()
    }

    pub fn vector(self, key: &str) -> Vec3 {
        if self.get(key).is_empty() {
            return Vec3::ZERO;
        }
        vector(self.get(key))
    }

    pub fn color(self, key: &str) -> [u8; 3] {
        (vector(self.get(key)) * 255.)
            .round()
            .to_array()
            .map(|n| n as u8)
    }

    pub fn pose(self, offset: Vec3) -> Placement {
        let scale = self.vector("scale");
        Placement {
            at: self.vector("position") + offset,
            angles: self.vector("rotation"),
            scale: if scale == Vec3::ZERO {
                Vec3::ONE
            } else {
                scale
            },
        }
    }
}

fn numbers(value: &str) -> impl Iterator<Item = f32> + '_ {
    value
        .split_once('(')
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0
        .split(',')
        .map(|x| x.trim().parse::<f32>().unwrap())
}

fn vector(value: &str) -> Vec3 {
    let mut nums = numbers(value);
    vec3(
        nums.next().unwrap(),
        nums.next().unwrap(),
        nums.next().unwrap(),
    )
}

#[derive(Clone, Copy)]
pub(super) struct Placement {
    pub at: Vec3,
    pub angles: Vec3,
    pub scale: Vec3,
}

impl Placement {
    pub fn matrix(self) -> Mat4 {
        let basis = Mat3::from_rotation_y(self.angles.y)
            * Mat3::from_rotation_x(self.angles.x)
            * Mat3::from_diagonal(self.scale);
        Mat4::from_mat3_translation(basis, self.at)
    }
}

struct Template {
    bounds: OnceLock<(Vec3, Vec3)>,
    bodies: Vec<Body>,
    contact: Option<Mat4>,
    lights: Vec<Light>,
    ice: bool,
    distance: f32,
}

struct Body {
    at: Vec3,
    angles: Vec3,
    size: Vec3,
    hull: Option<Hull>,
}

impl Template {
    fn read(data: &'static str) -> Self {
        let mut template = Self {
            bounds: OnceLock::new(),
            ice: data.contains("groups=[\"ice\"]"),
            bodies: Vec::new(),
            contact: None,
            lights: Vec::new(),
            distance: 0.,
        };
        for node in Node::all(data) {
            match node.attribute("type=\"") {
                "MeshInstance3D" if node.attribute("name=\"") == "Contact" => {
                    template.contact = Some(node.pose(Vec3::ZERO).matrix());
                }
                "MeshInstance3D" => template.distance = node.number("visibility_range_end"),
                "OmniLight3D" => template.lights.push(Light {
                    position: node.vector("position"),
                    range: node.number("omni_range"),
                    attenuation: node.number("omni_attenuation"),
                    energy: node.number("light_energy"),
                    tint: node.color("light_color"),
                    ground: false,
                }),
                "CollisionShape3D" => {
                    let id = node.get("shape").split('"').nth(1).unwrap();
                    let raw = data
                        .split_once(&format!("id=\"{id}\"]\n"))
                        .unwrap()
                        .1
                        .lines()
                        .next()
                        .unwrap();
                    let mut at = node.vector("position");
                    let (size, hull) = if raw.starts_with("points") {
                        let coords: Vec<_> = numbers(raw).collect();
                        let mut points: Vec<_> = coords
                            .as_chunks::<3>()
                            .0
                            .iter()
                            .copied()
                            .map(Vec3::from_array)
                            .collect();
                        let lo = points.iter().copied().reduce(Vec3::min).unwrap();
                        let hi = points.iter().copied().reduce(Vec3::max).unwrap();
                        let center = (hi + lo) * 0.5;
                        at += center;
                        for p in &mut points {
                            *p -= center;
                        }
                        (hi - lo, Some(Hull::new(&points)))
                    } else {
                        (vector(raw), None)
                    };
                    template.bodies.push(Body {
                        at,
                        angles: node.vector("rotation"),
                        size,
                        hull,
                    });
                }
                _ => {}
            }
        }
        template
    }
}

impl Arena {
    pub(super) fn place(&mut self, part: Part, placement: Placement, gate: Option<usize>) {
        let template = part.template();
        let pose = placement.matrix();
        let bridge = matches!(part, Part::Rope | Part::Tube).then_some(self.pieces.len());
        self.pieces.push(Piece {
            part,
            pose,
            gate,
            distance: template.distance,
            contact: template.contact.map(|m| pose * m),
        });
        self.lights
            .extend(template.lights.iter().map(|light| Light {
                position: pose.transform_point3(light.position),
                ..*light
            }));
        let surface = if template.ice {
            Surface::Ice
        } else {
            Surface::Snow
        };
        for body in &template.bodies {
            let at = pose.transform_point3(body.at);
            let yaw = body.angles.y + placement.angles.y;
            let pitch = body.angles.x;
            let shape = if let Some(hull) = &body.hull {
                debug_assert_eq!(placement.scale, Vec3::ONE);
                Shape::Bank { yaw, hull }
            } else if pitch != 0. {
                Shape::Ramp { yaw, pitch }
            } else if yaw != 0. {
                Shape::Wall(yaw)
            } else {
                Shape::Box
            };
            self.blocks.push(Block {
                shape,
                bridge,
                ..Block::solid(at, body.size * placement.scale, surface)
            });
        }
    }
}
