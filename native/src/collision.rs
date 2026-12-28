//! Upright capsule queries for movement and transfer on the park's box geometry.
use crate::{
    arena::{Arena, Block, Shape, Surface},
    player::HULL_RADIUS,
};
use glam::{Vec2, Vec3, Vec3Swizzles, vec2, vec3};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Sweep {
    pub fraction: f32,
    pub normal: Vec3,
    pub surface: Surface,
}

fn signed_gap(x: f32, half: f32) -> f32 {
    x - x.clamp(-half, half)
}

impl Block {
    /// Radius check for the upright placement probe from Snowballs/field.gd.
    /// Clip a ramp's cross-section to the probe's height before testing XZ.
    pub(crate) fn overlaps_probe(&self, base: Vec3, radius: f32, height: f32) -> bool {
        let half = self.size * 0.5;
        let p = base - self.center;
        if self.roll != 0. {
            let rotation = Vec2::from_angle(self.roll);
            let corners = [
                vec2(-half.x, -half.y),
                vec2(half.x, -half.y),
                vec2(half.x, half.y),
                vec2(-half.x, half.y),
            ]
            .map(|v| rotation.rotate(v));
            let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
            for i in 0..4 {
                let a = corners[i];
                let b = corners[(i + 1) % 4];
                if (p.y..=p.y + height).contains(&a.y) {
                    lo = lo.min(a.x);
                    hi = hi.max(a.x);
                }
                for y in [p.y, p.y + height] {
                    if (a.y < y) != (b.y < y) {
                        let x = a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y);
                        lo = lo.min(x);
                        hi = hi.max(x);
                    }
                }
            }
            return lo <= hi
                && vec2(p.x - p.x.clamp(lo, hi), signed_gap(p.z, half.z)).length_squared()
                    <= radius * radius;
        }
        if p.y > half.y || p.y + height < -half.y {
            return false;
        }
        if self.shape == Shape::Cylinder {
            return p.xz().length_squared() <= (radius + half.x).powi(2);
        }
        let local = self.basis().transpose() * p;
        vec2(signed_gap(local.x, half.x), signed_gap(local.z, half.z)).length_squared()
            <= radius * radius
    }

    // Vector from the box to the nearest point of the capsule axis. All park
    // ramps rotate about Z, so the XY and Z minimizations are independent.
    fn separation(&self, feet: Vec3, height: f32) -> Vec3 {
        let offset = feet - self.center;
        let local = if matches!(self.shape, Shape::Wall(_)) {
            self.basis().transpose() * offset
        } else {
            offset
        };
        let half = self.size * 0.5;
        let bottom = local.y + HULL_RADIUS;
        let top = local.y + height - HULL_RADIUS;
        let dz = signed_gap(local.z, half.z);
        if self.shape == Shape::Cylinder {
            let radial = local.xz();
            let gap = radial - radial.clamp_length_max(half.x);
            return vec3(gap.x, signed_gap(0_f32.clamp(bottom, top), half.y), gap.y);
        }
        if self.roll == 0. {
            let gap = vec3(
                signed_gap(local.x, half.x),
                signed_gap(0_f32.clamp(bottom, top), half.y),
                dz,
            );
            return if matches!(self.shape, Shape::Wall(_)) {
                self.basis() * gap
            } else {
                gap
            };
        }

        let rotation = Vec2::from_angle(self.roll);
        let mut closest = Vec2::splat(f32::INFINITY);
        for y in [bottom, top] {
            let end = vec2(rotation.x, -rotation.y).rotate(vec2(local.x, y));
            let offset = end - end.clamp(-half.truncate(), half.truncate());
            if offset.length_squared() < closest.length_squared() {
                closest = rotation.rotate(offset);
            }
        }
        // An edge of the slope may touch the cylinder between the two caps.
        for x in [-half.x, half.x] {
            for y in [-half.y, half.y] {
                let v = rotation.rotate(vec2(x, y));
                let gap = vec2(local.x - v.x, v.y.clamp(bottom, top) - v.y);
                if gap.length_squared() < closest.length_squared() {
                    closest = gap;
                }
            }
        }
        closest.extend(dz)
    }
}

impl Arena {
    pub(crate) fn fits(&self, feet: Vec3, height: f32) -> bool {
        self.blocks.iter().filter(|b| b.surface.is_some()).all(|b| {
            b.separation(feet + Vec3::Y * 0.025, height)
                .length_squared()
                >= HULL_RADIUS * HULL_RADIUS
        })
    }

    pub(crate) fn sweep(&self, feet: Vec3, height: f32, delta: Vec3) -> Option<Sweep> {
        let mut result = None;
        let mut fraction = 1.;
        for block in &self.blocks {
            let Some(surface) = block.surface else {
                continue;
            };
            let span = if matches!(block.shape, Shape::Wall(_)) {
                block.size.xz().length()
            } else {
                block.size.z
            };
            if (feet.z - block.center.z).abs() > span * 0.5 + HULL_RADIUS + delta.z.abs() {
                continue;
            }

            // Conservative advancement along the sweep. The current separating
            // plane bounds the earliest possible time of contact with a convex box.
            let mut t = 0.;
            for _ in 0..12 {
                let offset = block.separation(feet + delta * t, height);
                let normal = offset.normalize_or_zero();
                let closing = -delta.dot(normal);
                if closing < 1e-6 {
                    break;
                }
                let distance = offset.length() - HULL_RADIUS;
                if distance <= 0.00001 {
                    fraction = t;
                    result = Some(Sweep {
                        fraction,
                        normal,
                        surface,
                    });
                    break;
                }
                t += distance / closing;
                if t > fraction {
                    break;
                }
            }
        }
        result
    }
}
