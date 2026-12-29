//! Offline arenas from Maps/arena.gd. Coordinates are in metres, Y points up.
mod decoration;
use super::{Arena, Block, Shape, Surface};
use PropKind::*;
pub use decoration::Light;
use glam::{IVec2, Vec3, Vec3Swizzles, ivec2, vec3};
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Map {
    Courtyard,
    Station,
    Fortress,
    #[default]
    Park,
    District,
    Outskirts,
}

impl Map {
    /// Maps shared by deathmatch, capture, freeze and league play.
    pub const STANDARD: [Self; 4] = [Self::Courtyard, Self::Station, Self::Fortress, Self::Park];
    pub const ALL: [Self; 6] = [
        Self::Courtyard,
        Self::Station,
        Self::Fortress,
        Self::Park,
        Self::District,
        Self::Outskirts,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Courtyard => "Courtyard",
            Self::Station => "Frost Station",
            Self::Fortress => "Snow Fortress",
            Self::Park => "Тренировочный парк",
            Self::District => "Микрорайон",
            Self::Outskirts => "Окраина",
        }
    }

    pub fn extents(self) -> IVec2 {
        if self == Self::Outskirts {
            return IVec2::splat(209);
        }
        if self == Self::District {
            return ivec2(160, 90);
        }
        if self == Self::Courtyard {
            ivec2(36, 23)
        } else {
            ivec2(29, 20)
        }
    }

    pub fn bases(self) -> [Vec3; 2] {
        let home = Vec3::X * if self == Self::Courtyard { 31. } else { 24. };
        [-home, home]
    }

    pub fn start(self, team: u8, rank: usize) -> (Vec3, f32) {
        let side = if team == 0 { -1. } else { 1. };
        let z = [-5., 5., 0., 7., -7.][rank % 5];
        let x = if self == Self::Courtyard { 30. } else { 23. };
        (vec3(side * x, 0.12, z), side * FRAC_PI_2)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PropKind {
    Fir,
    Tree,
    Barrier,
    Garage,
    Tower,
    Snowman,
    Lamp,
    Bench,
    Crate,
    Arch,
    Birch,
    Board0,
    Board1,
    Flats0,
    Flats1,
    Lab,
    Sign0,
    Sign1,
    Slide,
    Swings,
    Van0,
    Van1,
}

#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub kind: PropKind,
    pub at: Vec3,
    pub yaw: f32,
    pub scale: Vec3,
}

impl Arena {
    pub fn new(map: Map) -> Self {
        if map == Map::District {
            return Self::district();
        }
        if map == Map::Outskirts {
            return Self::outskirts();
        }
        let mut a = Self {
            map,
            ..Self::default()
        };
        let extents = map.extents();
        let (w, d) = (extents.x as f32, extents.y as f32);
        let floor = if map == Map::Courtyard { 64 } else { 40 };
        let wall = if map == Map::Station { 45 } else { 18 };
        a.block(vec3(0., -1., 0.), vec3(w * 2. + 8., 2., d * 2. + 7.), floor);
        for s in [-1., 1.] {
            a.block(
                vec3(0., 1.14, s * (d + 0.8)),
                vec3(w * 2. + 2., 2.4, 1.6),
                wall,
            );
            a.block(
                vec3(s * (w + 0.8), 1.14, 0.),
                vec3(1.6, 2.4, d * 2. + 2.),
                18,
            );
            a.solid(vec3(0., 8., s * (d + 1.)), vec3(w * 2. + 6., 20., 1.));
            a.solid(vec3(s * (w + 1.), 8., 0.), vec3(1., 20., d * 2. + 4.));
            if map == Map::Courtyard {
                a.street(s);
                a.courtyard(s);
                continue;
            }
            for x in (-extents.x..extents.x).step_by(4).map(|v| v as f32) {
                a.scenery(
                    Fir,
                    vec3(x, 0., s * (d + 1.6)),
                    0.,
                    0.95 + x.sin().abs() * 1.36,
                );
            }
            for z in (-extents.y..extents.y).step_by(5).map(|v| v as f32) {
                a.scenery(
                    Fir,
                    vec3(s * (w + 1.6), 0., z),
                    0.,
                    1.3 + z.cos().abs() * 0.76,
                );
            }
            if map == Map::Park {
                a.training_side(s);
                continue;
            }
            for z in [-9., 9.] {
                a.prop(Fir, s * 25., z, vec3(0.7, 4., 0.7), 0.).scale = Vec3::splat(1.19);
                a.prop(Lamp, s * 17., z, vec3(0.36, 4.9, 0.36), 0.);
                a.lights.push(Light {
                    position: vec3(s * 17., 4.75, z),
                    range: 8.4,
                    energy: 1.65,
                    attenuation: 1.,
                    tint: [255, 181, 99],
                    ground: true,
                });
            }
            a.prop(
                if s < 0. { Sign0 } else { Sign1 },
                s * (w - 2.),
                0.,
                vec3(1.1, 1.65, 0.18),
                FRAC_PI_2,
            );
            a.prop(
                Snowman,
                s * 26.,
                s * 6.,
                vec3(0.79, 1.61, 0.79),
                -s * FRAC_PI_2,
            );
            for k in [-1., 1.] {
                a.crate_at(s * 19., k * 2.7);
                a.prop(Barrier, s * 13., k * 8., vec3(3.8, 1.59, 1.18), FRAC_PI_2);
            }
            if map == Map::Station {
                a.station(s)
            } else {
                a.fortress(s)
            }
        }
        if map == Map::Courtyard {
            a.block(vec3(0., 0.01, 0.), vec3(24., 0.05, 10.), 34);
            a.scenery(Arch, vec3(0., 0., -16.), 0., 1.);
            // Only the two pillars obstruct navigation under the arch.
            for j in [-1., 1.] {
                a.solid(vec3(j * 2.7, 1.31, -16.), vec3(0.51, 2.62, 5.2));
            }
            a.solid(vec3(0., 2.77, -16.), vec3(6., 0.38, 5.4));
            a.prop(Slide, 0., 14., vec3(4., 2.14, 4.), 0.);
            a.rink();
        } else {
            a.block(vec3(0., 0.012, 0.), vec3(14., 0.05, 7.), 34);
        }
        // Group identical meshes for instancing without reordering collisions.
        a.props.sort_by_key(|p| p.kind);
        a
    }

    fn solid(&mut self, at: Vec3, size: Vec3) {
        self.blocks.push(Block::solid(at, size, Surface::Snow));
    }

    fn scenery(&mut self, kind: PropKind, at: Vec3, yaw: f32, scale: f32) -> &mut Prop {
        self.props.push(Prop {
            kind,
            at,
            yaw,
            scale: Vec3::splat(scale),
        });
        self.props.last_mut().unwrap()
    }

    fn prop(&mut self, kind: PropKind, x: f32, z: f32, size: Vec3, yaw: f32) -> &mut Prop {
        // All collidable models are turned by multiples of a quarter turn.
        let size = if yaw.sin().abs() > 0.6 {
            size.zyx()
        } else {
            size
        };
        let surface = if kind == Barrier {
            Surface::Soft
        } else {
            Surface::Snow
        };
        self.blocks.push(Block {
            shape: Shape::Prop,
            ..Block::solid(vec3(x, size.y * 0.5, z), size, surface)
        });
        self.scenery(kind, vec3(x, 0., z), yaw, 1.)
    }

    fn crate_at(&mut self, x: f32, z: f32) {
        self.prop(Crate, x, z, vec3(1.21, 1.26, 1.21), 0.);
    }

    pub(super) fn side_ramp(&mut self, x: f32, z: f32, h: f32, length: f32, s: f32, icy: bool) {
        let angle = h.atan2(length) * s;
        let span = length.hypot(h);
        self.blocks.push(Block {
            shape: Shape::Roll(angle),
            tile: Some(if icy { 34 } else { 4 }),
            ..Block::solid(
                vec3(x, h * 0.5 - 0.125, z),
                vec3(span, 0.25, 3.8),
                if icy { Surface::Ice } else { Surface::Snow },
            )
        });
        for j in [-1., 1.] {
            self.decoration(
                vec3(x, h * 0.5 + 0.02, z + j * 1.79),
                vec3(span, 0.04, 0.12),
                angle,
                14,
            );
        }
    }

    fn ramp(&mut self, x: f32, z: f32, width: f32, h: f32, depth: f32, s: f32) {
        let shape = Shape::Pitch(h.atan2(depth) * s);
        let span = h.hypot(depth);
        self.blocks.push(Block {
            shape,
            tile: Some(34),
            ..Block::solid(
                vec3(x, h * 0.5 - 0.115, z),
                vec3(width, 0.23, span),
                Surface::Ice,
            )
        });
        for j in [-1., 1.] {
            self.decorations.push(Block {
                center: vec3(x + j * (width * 0.5 - 0.06), h * 0.5 + 0.013, z),
                size: vec3(0.1, 0.06, span),
                shape,
                tile: Some(11),
                bridge: None,
                surface: None,
            });
        }
    }

    fn courtyard(&mut self, s: f32) {
        self.side_ramp(s * 25., -16., 2.8, 10., -s, false);
        for x in [17., 9.] {
            self.prop(Garage, s * x, -16., vec3(6., 2.8, 5.5), 0.);
        }
        self.prop(Fir, s * 33.5, 12., vec3(0.69, 4., 0.69), 0.)
            .scale = Vec3::splat(1.26);
        self.prop(Tree, s * 28.5, -11., vec3(0.38, 4., 0.38), 0.);
        self.scenery(Swings, vec3(s * 12., 0., 18.47), 0., 1.);
        for k in [-1., 1.] {
            self.solid(vec3(s * 12. + k * 2., 1.63, 18.47), vec3(0.2, 3.26, 2.18));
        }
        let (van, yaw) = if s > 0. { (Van1, PI) } else { (Van0, 0.) };
        self.prop(van, s * 23., 0., vec3(2.4, 2.44, 6.6), yaw);
        for j in [-1., 1.] {
            self.prop(Lamp, s * 13.4, j * 5.25, vec3(0.32, 4.9, 0.32), 0.);
            self.prop(Lamp, s * 31., j * 9., vec3(0.32, 4.9, 0.32), 0.);
            self.prop(
                Board1,
                s * 11.88,
                j * 3.48,
                vec3(3.04, 1.1, 0.24),
                FRAC_PI_2,
            );
            self.prop(Board0, s * 7.9, j * 5., vec3(8., 1.1, 0.24), 0.);
        }
        for (x, z) in [(16., -9.), (15., 9.)] {
            self.blocks.push(Block {
                tile: Some(40),
                ..Block::solid(vec3(s * x, 0.61, z), vec3(5., 1.22, 1.32), Surface::Soft)
            });
        }
        self.prop(Barrier, s * 5., -9.6, vec3(3.8, 1.59, 1.18), 0.);
        self.side_ramp(s * 6., 14., 2.14, 8., -s, true);
        self.prop(Bench, s * 5., 9., vec3(2.12, 1.06, 0.59), PI);
        for z in [12., 16.] {
            self.block(vec3(s * 21., 1.42, z), vec3(8., 2.84, 0.5), 14);
        }
        self.block(vec3(s * 21., 0.01, 14.), vec3(9., 0.06, 3.55), 34);
    }

    fn station(&mut self, s: f32) {
        for k in [-1., 1.] {
            for x in [9., 16.] {
                self.prop(Lab, s * x, k * 14., vec3(6., 3.8, 5.1), 0.);
            }
            self.block(vec3(s * 12., 3.28, k * 9.25), vec3(15., 0.42, 5.), 23);
            self.block(vec3(s * 7., 1.52, k * 7.), vec3(5., 3.1, 0.35), 38);
            self.ramp(s * 5., k * 12., 2.8, 3.49, 9., k);
        }
        for k in [-1., 1.] {
            for j in [5., 11., 18.] {
                self.block(vec3(s * j, 1.55, k * 10.88), vec3(0.37, 3.1, 0.37), 37);
            }
            self.block(vec3(s * 12., 3.37, k * 6.66), vec3(15., 0.3, 0.22), 29);
            self.block(vec3(s * 12., 3.9, k * 11.54), vec3(15., 1.1, 0.24), 26);
        }
        self.prop(Lab, s * 9., 0., vec3(6., 3.8, 5.1), 0.);
        for j in [1., 3., 5.] {
            self.crate_at(s * j, s * 15.);
        }
    }

    fn fortress(&mut self, s: f32) {
        for k in [-1., 1.] {
            for i in 0..4 {
                self.block(
                    vec3(s * 15., 4.78, k * (2.76 + i as f32 * 2.35)),
                    vec3(3., 0.66, 1.24),
                    4,
                );
            }
            self.block(
                vec3(s * 15., 2.4, k * 8.),
                vec3(3.08, 0.48, 6.99),
                if s > 0. { 38 } else { 37 },
            );
            self.prop(Tower, s * 17., k * 14., vec3(4.98, 5.4, 4.98), 0.);
            self.block(vec3(s * 15., 2.23, k * 8.), vec3(3., 4.46, 7.), 44);
            self.block(vec3(s * 15., 2.23, k * 2.9), vec3(3., 4.46, 2.2), 44);
            self.ramp(s * 12., k * 12., 3.1, 4.46, 11., -k);
            self.block(vec3(s * 13.8, 4.31, k * 17.), vec3(5., 0.3, 1.72), 40);
            self.prop(Barrier, s * 5., k * 9., vec3(3.8, 1.59, 1.18), 0.);
        }
        self.block(
            vec3(s * 15., 3.16, 0.),
            vec3(3.22, 0.37, 4.),
            if s > 0. { 9 } else { 6 },
        );
        self.block(vec3(s * 15., 3.6, 0.), vec3(3., 1.72, 10.), 4);
        self.prop(Tower, s * 3.5, s * 14., vec3(4.98, 5.4, 4.98), 0.);
    }
}
