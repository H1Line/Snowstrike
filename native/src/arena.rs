//! Movement, navigation, projectiles and rendering share one copy of the map.
pub mod district;
mod hull;
mod layout;
pub mod outskirts;
mod spatial;
pub mod timber;
mod town;
pub use layout::{Light, Map, Prop, PropKind};
pub use town::{Part, Piece};

use crate::simulation::Unit;
use glam::{Mat3, Quat, Vec3, Vec3Swizzles, vec3};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Surface {
    Snow,
    Ice,
    Soft,
    Placed(u64),
    Timber(timber::Key),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Shape {
    Box,
    Prop,
    Roll(f32),
    Pitch(f32),
    Wall(f32),
    Ramp { yaw: f32, pitch: f32 },
    Bank { yaw: f32, hull: &'static hull::Hull },
    Cylinder,
}

#[derive(Debug, Clone, Copy)]
pub struct Block {
    pub center: Vec3,
    pub size: Vec3,
    pub(crate) shape: Shape,
    /// Index of the bridge piece for steering on narrow elevated decks.
    pub(crate) bridge: Option<usize>,
    /// Invisible perimeter walls have no material. Painted lines have no collision.
    pub tile: Option<u8>,
    pub surface: Option<Surface>,
}

#[derive(Debug, Clone, Copy)]
pub struct RayHit {
    pub point: Vec3,
    pub normal: Vec3,
    pub surface: Surface,
}

impl Block {
    pub fn solid(center: Vec3, size: Vec3, surface: Surface) -> Self {
        Self {
            center,
            size,
            shape: Shape::Box,
            bridge: None,
            tile: None,
            surface: Some(surface),
        }
    }

    pub fn basis(&self) -> Mat3 {
        match self.shape {
            Shape::Wall(yaw) => Mat3::from_rotation_y(yaw),
            Shape::Roll(angle) => Mat3::from_rotation_z(angle),
            Shape::Pitch(angle) => Mat3::from_rotation_x(angle),
            Shape::Ramp { yaw, pitch } => Mat3::from_rotation_y(yaw) * Mat3::from_rotation_x(pitch),
            Shape::Bank { yaw, .. } => Mat3::from_rotation_y(yaw),
            _ => Mat3::IDENTITY,
        }
    }

    // Slab intersection in the box's own axes. As in the original ray query,
    // a ray starting inside a solid reports a hit at its origin, with no normal.
    pub(crate) fn intersect(&self, from: Vec3, delta: Vec3) -> Option<(f32, Vec3)> {
        if self.shape == Shape::Cylinder {
            return self.intersect_cylinder(from - self.center, delta);
        }
        // Jolt stores the orientation of a rotated box as a unit quaternion
        // and applies its inverse transform to the ray. Subtracting the centre
        // before rotating changes which side of an ice edge a spawn falls on.
        let basis = self.basis();
        let (basis, p) = if matches!(self.shape, Shape::Wall(_)) {
            let rotation = Mat3::from_quat(Quat::from_mat3(&basis).normalize());
            let inv = rotation.transpose();
            (rotation, inv * from - inv * self.center)
        } else {
            (basis, basis.transpose() * (from - self.center))
        };
        let d = basis.transpose() * delta;
        if let Shape::Bank { hull, .. } = self.shape {
            return hull.intersect(p, d).map(|(t, n)| (t, basis * n));
        }
        let half = self.size * 0.5;
        let (mut near, mut far) = (0.0_f32, 1.0_f32);
        let mut normal = Vec3::ZERO;
        for i in 0..3 {
            if d[i].abs() < 1e-8 {
                if p[i].abs() > half[i] {
                    return None;
                }
                continue;
            }
            let t0 = (-half[i] - p[i]) / d[i];
            let t1 = (half[i] - p[i]) / d[i];
            if t0.min(t1) > near {
                near = t0.min(t1);
                normal = -d[i].signum() * basis.col(i);
            }
            far = far.min(t0.max(t1));
            if near > far {
                return None;
            }
        }
        Some((near, normal))
    }

    fn intersect_cylinder(&self, start: Vec3, delta: Vec3) -> Option<(f32, Vec3)> {
        let half = self.size.y * 0.5;
        let radius = self.size.x * 0.5;
        let p = start.xz();
        let d = delta.xz();
        let a = d.length_squared();
        let b = p.dot(d);
        let c = p.length_squared() - radius * radius;
        let (mut near, mut far) = (0_f32, 1_f32);
        let mut normal = Vec3::ZERO;
        if a < 1e-14 {
            if c > 0. {
                return None;
            }
        } else {
            let disc = b * b - a * c;
            if disc < 0. {
                return None;
            }
            let root = disc.sqrt();
            let t = (-b - root) / a;
            if t > 0. {
                near = t;
                let side = (p + d * t).normalize_or_zero();
                normal = vec3(side.x, 0., side.y);
            }
            far = far.min((-b + root) / a);
        }
        if delta.y.abs() < 1e-8 {
            if start.y.abs() > half {
                return None;
            }
        } else {
            let bottom = (-half - start.y) / delta.y;
            let top = (half - start.y) / delta.y;
            if bottom.min(top) > near {
                near = bottom.min(top);
                normal = -delta.y.signum() * Vec3::Y;
            }
            far = far.min(bottom.max(top));
        }
        (near <= far).then_some((near, normal))
    }
}

#[derive(Default)]
pub struct Arena {
    pub blocks: Vec<Block>,
    index: spatial::Spatial,
    pub transit: crate::movement::transit::Routes,
    pub district: Option<Box<district::District>>,
    pub outskirts: Option<Box<outskirts::Outskirts>>,
    pub pieces: Vec<Piece>,
    pub map: Map,
    pub props: Vec<Prop>,
    pub decorations: Vec<Block>,
    pub lights: Vec<Light>,
    pub units: Vec<Unit>,
}

impl Arena {
    pub fn spawn(&self, team: u8, rank: usize) -> (Vec3, f32) {
        if let Some(level) = &self.outskirts {
            return level.spawn(self, team, rank, 0);
        }
        match &self.district {
            Some(district) => district.current().spawn(team, rank),
            None => self.map.start(team, rank),
        }
    }

    pub fn ray(&self, from: Vec3, to: Vec3, pierce_soft: bool) -> Option<RayHit> {
        self.ray_ignoring(from, to, pierce_soft, None)
    }

    pub(crate) fn ray_ignoring(
        &self,
        from: Vec3,
        to: Vec3,
        pierce_soft: bool,
        ignore: Option<u64>,
    ) -> Option<RayHit> {
        let delta = to - from;
        let mut nearest = f32::INFINITY;
        let mut result = None;
        for block in self.candidates(from.min(to), from.max(to)) {
            let Some(surface) = block.surface else {
                continue;
            };
            if (pierce_soft && surface == Surface::Soft)
                || ignore.is_some_and(|id| surface == Surface::Placed(id))
            {
                continue;
            }
            if let Some((t, normal)) = block.intersect(from, delta)
                && t < nearest
            {
                nearest = t;
                result = Some(RayHit {
                    point: from + delta * t,
                    normal,
                    surface,
                });
            }
        }
        result
    }

    pub fn training() -> Self {
        Self::new(Map::Park)
    }

    fn block(&mut self, center: Vec3, size: Vec3, tile: u8) {
        let surface = if tile == 34 {
            Surface::Ice
        } else {
            Surface::Snow
        };
        self.blocks.push(Block {
            tile: Some(tile),
            ..Block::solid(center, size, surface)
        });
    }

    fn decoration(&mut self, center: Vec3, size: Vec3, roll: f32, tile: u8) {
        self.decorations.push(Block {
            center,
            size,
            shape: if roll == 0. {
                Shape::Box
            } else {
                Shape::Roll(roll)
            },
            tile: Some(tile),
            bridge: None,
            surface: None,
        });
    }

    fn training_side(&mut self, s: f32) {
        for j in 0..6 {
            let height = 0.34 * (j + 1) as f32;
            self.block(
                vec3(s * (20. - j as f32 * 1.35), height * 0.5, -13.),
                vec3(1.35, height, 4.),
                4,
            );
        }
        self.block(vec3(s * 10., 1.88, -13.), vec3(5.2, 0.32, 4.), 38);
        self.block(vec3(s * 3., 1.88, -13.), vec3(4., 0.32, 4.), 40);
        self.side_ramp(s * 20., 13., 2.1, 8., s, true);
        self.block(vec3(s * 25., 1.05, 13.), vec3(2., 2.1, 4.), 4);
        self.block(vec3(s * 10., 0.01, 13.), vec3(12., 0.045, 4.), 34);
        self.block(vec3(s * 10., 1.53, 13.), vec3(0.51, 0.42, 4.), 37);
        for z in [10.82, 15.18] {
            self.block(vec3(s * 10., 1.54, z), vec3(0.61, 3.08, 0.38), 23);
        }
        for z in [11., 15.] {
            self.block(vec3(s * 2., 1.91, z), vec3(4., 3.82, 0.38), 38);
        }
        for j in 1..=6 {
            for z in [-5., 5.] {
                self.decoration(
                    vec3(s * j as f32 * 4., 0.011, z),
                    vec3(0.1, 0.013, 1.1),
                    0.,
                    45,
                );
            }
        }
    }
}
