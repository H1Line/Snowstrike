//! Upright capsule queries for movement and transfer on the arena geometry.
use crate::{
    arena::{Arena, Block, Shape, Surface, timber::Kind},
    player::HULL_RADIUS,
};
use glam::{Vec2, Vec3, Vec3Swizzles, vec2, vec3};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Sweep {
    pub fraction: f32,
    pub normal: Vec3,
    pub surface: Surface,
    pub bridge: Option<usize>,
}

fn signed_gap(x: f32, half: f32) -> f32 {
    x - x.clamp(-half, half)
}

impl Block {
    fn rounding(&self) -> f32 {
        if matches!(self.shape, Shape::Bank { .. } | Shape::Cylinder) {
            0.
        } else {
            (self.size.min_element() * 0.04).min(0.04)
        }
    }

    /// Also test the capsule's axis itself. A thin ramp can intersect it
    /// between the two hemispheres even when both ends are clear.
    pub(crate) fn overlaps_player(&self, feet: Vec3, height: f32) -> bool {
        let axis = feet + Vec3::Y * HULL_RADIUS;
        self.intersect(axis, Vec3::Y * (height - 2. * HULL_RADIUS))
            .is_some()
            || self.separation(feet, height, 0.).length_squared() < HULL_RADIUS * HULL_RADIUS
    }

    // Work in the XY cross-section of a slope. Reflecting across X=Z turns
    // the north/south ramps into east/west ones and reverses the rotation.
    fn profile(&self, offset: Vec3) -> (Vec3, Vec3, f32) {
        let half = self.size * 0.5;
        match self.shape {
            Shape::Roll(angle) => (offset, half, angle),
            Shape::Pitch(angle) => (offset.zyx(), half.zyx(), -angle),
            Shape::Wall(_) => (self.basis().transpose() * offset, half, 0.),
            Shape::Ramp { yaw, pitch } => (offset.rotate_y(-yaw).zyx(), half.zyx(), -pitch),
            _ => (offset, half, 0.),
        }
    }

    /// Radius check for the upright placement probe from Snowballs/field.gd.
    /// Clip a ramp's cross-section to the probe's height before testing XZ.
    pub(crate) fn overlaps_probe(&self, base: Vec3, radius: f32, height: f32) -> bool {
        if let Shape::Bank { yaw, hull } = self.shape {
            return hull.overlaps((base - self.center).rotate_y(-yaw), radius, height);
        }
        let (p, half, angle) = self.profile(base - self.center);
        if angle != 0. {
            let rotation = Vec2::from_angle(angle);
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
        vec2(signed_gap(p.x, half.x), signed_gap(p.z, half.z)).length_squared() <= radius * radius
    }

    // Vector from the box to the nearest point of the capsule axis.
    fn separation(&self, feet: Vec3, height: f32, rounding: f32) -> Vec3 {
        if let Shape::Bank { yaw, hull } = self.shape {
            let base = (feet - self.center).rotate_y(-yaw) + Vec3::Y * HULL_RADIUS;
            return hull
                .separation(base, height - 2. * HULL_RADIUS)
                .rotate_y(yaw);
        }
        let (local, mut half, angle) = self.profile(feet - self.center);
        half -= Vec3::splat(rounding);
        let bottom = local.y + HULL_RADIUS;
        let top = local.y + height - HULL_RADIUS;
        let dz = signed_gap(local.z, half.z);
        if self.shape == Shape::Cylinder {
            let radial = local.xz();
            let gap = radial - radial.clamp_length_max(half.x);
            return vec3(gap.x, signed_gap(0_f32.clamp(bottom, top), half.y), gap.y);
        }
        if angle == 0. {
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

        let rotation = Vec2::from_angle(angle);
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
        let gap = closest.extend(dz);
        match self.shape {
            Shape::Pitch(_) => gap.zyx(),
            Shape::Ramp { yaw, .. } => gap.zyx().rotate_y(yaw),
            _ => gap,
        }
    }
}

impl Arena {
    pub(crate) fn resolve_overlaps(&self, mut feet: Vec3, height: f32) -> Vec3 {
        const MARGIN: f32 = 0.001;
        let margin = vec3(HULL_RADIUS, 0., HULL_RADIUS);
        let mut passes = 4;
        let mut first = true;
        while passes > 0 {
            passes -= 1;
            let mut adjust = Vec3::ZERO;
            let mut contacts = 0_usize;
            for b in self.candidates(feet - margin, feet + margin + Vec3::Y * height) {
                let correction = if let Shape::Bank { yaw, hull } = b.shape {
                    let base = (feet - b.center).rotate_y(-yaw) + Vec3::Y * HULL_RADIUS;
                    hull.recovery(base, height - 2. * HULL_RADIUS, HULL_RADIUS)
                        .rotate_y(yaw)
                } else if let Some(Surface::Timber(key)) = b.surface
                    && key.kind == Kind::Floor
                {
                    // Placing a floor under the builder can leave their feet
                    // inside the boards. Recover before sweeping, including
                    // the character's 1 mm margin at the edge of a panel.
                    let rounding = b.rounding();
                    let radius = HULL_RADIUS + rounding;
                    let gap = b.separation(feet, height, rounding);
                    if gap.y <= 0. || gap.length_squared() >= radius * radius {
                        continue;
                    }
                    // We coalesce each pair of triangular prisms into a box.
                    // Keep the extra contacts on shared edges and diagonals
                    // for the initial recovery, without adding internal walls.
                    if first && gap.xz().abs().max_element() <= rounding + MARGIN {
                        let point = (feet - key.location()).xz().abs();
                        contacts += 1 + usize::from((point.x - point.y).abs() <= MARGIN);
                    }
                    gap.normalize() * (radius + MARGIN - gap.length())
                } else {
                    continue;
                };
                if correction.length_squared() > adjust.length_squared() {
                    adjust = correction;
                }
            }
            if adjust.length_squared() < 1e-10 {
                break;
            }
            if first {
                // One extra projection per additional contact in a four-point manifold.
                passes += contacts.clamp(1, 4) - 1;
                first = false;
            }
            feet += adjust * 0.4;
        }
        feet
    }
    pub(crate) fn fits(&self, feet: Vec3, height: f32) -> bool {
        let margin = vec3(HULL_RADIUS, 0., HULL_RADIUS);
        self.candidates(feet - margin, feet + margin + Vec3::Y * (height + 0.025))
            .filter(|b| b.surface.is_some())
            .all(|b| {
                b.separation(feet + Vec3::Y * 0.025, height, 0.)
                    .length_squared()
                    >= HULL_RADIUS * HULL_RADIUS
            })
    }

    pub(crate) fn sweep(&self, feet: Vec3, height: f32, delta: Vec3) -> Option<Sweep> {
        let mut result = None;
        let mut fraction = 1.;
        let margin = vec3(HULL_RADIUS, 0., HULL_RADIUS);
        let dest = feet + delta;
        for block in self.candidates(
            feet.min(dest) - margin,
            feet.max(dest) + margin + Vec3::Y * height,
        ) {
            let Some(surface) = block.surface else {
                continue;
            };
            let span = match block.shape {
                Shape::Wall(_) => block.size.xz().length(),
                Shape::Pitch(_) => block.size.yz().length(),
                Shape::Ramp { .. } | Shape::Bank { .. } => block.size.length(),
                _ => block.size.z,
            };
            if (feet.z - block.center.z).abs() > span * 0.5 + HULL_RADIUS + delta.z.abs() {
                continue;
            }

            // Conservative advancement along the sweep. The current separating
            // plane bounds the earliest possible time of contact with a convex box.
            let rounding = block.rounding();
            let mut t = 0.;
            for _ in 0..12 {
                let offset = block.separation(feet + delta * t, height, rounding);
                let normal = offset.normalize_or_zero();
                let closing = -delta.dot(normal);
                if closing < 1e-6 {
                    break;
                }
                let distance = offset.length() - HULL_RADIUS - rounding;
                if distance <= 0.00001 {
                    fraction = t;
                    result = Some(Sweep {
                        fraction,
                        normal,
                        surface,
                        bridge: block.bridge,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Map;

    #[test]
    fn placement_cylinder_uses_the_sloped_cross_section_on_both_axes() {
        for map in Map::ALL {
            let arena = Arena::new(map);
            for ramp in arena
                .blocks
                .iter()
                .filter(|b| matches!(b.shape, Shape::Pitch(_) | Shape::Roll(_)))
            {
                let center = ramp.center;
                let slope = ramp.basis().y_axis;
                let downhill = vec3(slope.x, 0., slope.z).normalize();
                assert!(ramp.overlaps_probe(center, 0.48, 0.88));
                assert!(!ramp.overlaps_probe(center + Vec3::Y, 0.48, 0.88));
                assert!(!ramp.overlaps_probe(center + downhill * 2., 0.48, 0.88));
                assert!(ramp.overlaps_probe(center - downhill * 2., 0.48, 0.88));
            }
        }
    }
}
