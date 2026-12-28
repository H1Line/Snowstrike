//! Park geometry and placed cover. Movement and projectile queries share the layout.

use crate::simulation::Unit;
use glam::{Mat3, Vec3, Vec3Swizzles, vec3};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Snow,
    Ice,
    Soft,
    Placed(u64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Shape {
    Box,
    Wall(f32),
    Cylinder,
}

#[derive(Debug, Clone, Copy)]
pub struct Block {
    pub center: Vec3,
    pub size: Vec3,
    pub roll: f32,
    pub(crate) shape: Shape,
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
            roll: 0.,
            shape: Shape::Box,
            tile: None,
            surface: Some(surface),
        }
    }

    pub fn basis(&self) -> Mat3 {
        if let Shape::Wall(yaw) = self.shape {
            Mat3::from_rotation_y(yaw)
        } else {
            Mat3::from_rotation_z(self.roll)
        }
    }

    // Slab intersection in the box's own axes. As in the original ray query,
    // a ray starting inside a solid reports a hit at its origin, with no normal.
    fn intersect(&self, from: Vec3, delta: Vec3) -> Option<(f32, Vec3)> {
        if self.shape == Shape::Cylinder {
            return self.intersect_cylinder(from - self.center, delta);
        }
        let basis = self.basis();
        let p = basis.transpose() * (from - self.center);
        let d = basis.transpose() * delta;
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
    pub firs: Vec<(Vec3, f32)>,
    pub units: Vec<Unit>,
}

impl Arena {
    pub fn training_start(team: u8, rank: usize) -> (Vec3, f32) {
        let side = if team == 0 { -1. } else { 1. };
        let z = [-5., 5., 0., 7., -7.][rank % 5];
        (
            vec3(23. * side, 0.12, z),
            side * std::f32::consts::FRAC_PI_2,
        )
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
        for block in &self.blocks {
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
        let mut arena = Self::default();
        arena.block(vec3(0., -1., 0.), vec3(66., 2., 47.), 40);
        for side in [-1., 1.] {
            arena.block(vec3(0., 1.14, side * 20.8), vec3(60., 2.4, 1.6), 18);
            arena.block(vec3(side * 29.8, 1.14, 0.), vec3(1.6, 2.4, 42.), 18);
            arena.blocks.push(Block::solid(
                vec3(0., 8., side * 21.),
                vec3(64., 20., 1.),
                Surface::Snow,
            ));
            arena.blocks.push(Block::solid(
                vec3(side * 30., 8., 0.),
                vec3(1., 20., 44.),
                Surface::Snow,
            ));
            for x in (-29..29).step_by(4).map(|v| v as f32) {
                arena
                    .firs
                    .push((vec3(x, 0., side * 21.6), 0.95 + x.sin().abs() * 1.36));
            }
            for z in (-20..20).step_by(5).map(|v| v as f32) {
                arena
                    .firs
                    .push((vec3(side * 30.6, 0., z), 1.3 + z.cos().abs() * 0.76));
            }
            arena.training_side(side);
        }
        arena.block(vec3(0., 0.012, 0.), vec3(14., 0.05, 7.), 34);
        arena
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
        self.blocks.push(Block {
            center,
            size,
            roll,
            shape: Shape::Box,
            tile: Some(tile),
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
        let roll = s * 2.1_f32.atan2(8.);
        let span = 2.1_f32.hypot(8.);
        self.blocks.push(Block {
            roll,
            tile: Some(34),
            ..Block::solid(
                vec3(s * 20., 0.925, 13.),
                vec3(span, 0.25, 3.8),
                Surface::Ice,
            )
        });
        for z in [13. - 1.79, 13. + 1.79] {
            self.decoration(vec3(s * 20., 1.07, z), vec3(span, 0.04, 0.12), roll, 14);
        }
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
