//! Convex embankments beneath the district's ice slides and stairs.
//! Points are local to the centre of the collision shape's bounding box.
use glam::{Vec2, Vec3, Vec3Swizzles};

#[derive(Debug, PartialEq)]
pub struct Hull {
    faces: Vec<Face>,
    pub terrain: bool,
}

#[derive(Debug, PartialEq)]
struct Face {
    triangle: [Vec3; 3],
    normal: Vec3,
}

impl Hull {
    pub(super) fn triangles(&self) -> impl Iterator<Item = [Vec3; 3]> + '_ {
        self.faces.iter().map(|face| face.triangle)
    }

    // All four authored hulls have at most eight points. Keep coplanar
    // triangles for the distance query so that the entire face is covered.
    pub fn new(points: &[Vec3]) -> Self {
        let mut faces = Vec::new();
        for (i, &a) in points.iter().enumerate() {
            for (j, &b) in points.iter().enumerate().skip(i + 1) {
                for &c in &points[j + 1..] {
                    let normal = (b - a).cross(c - a).normalize_or_zero();
                    if normal == Vec3::ZERO {
                        continue;
                    }
                    for (n, triangle) in [(normal, [a, b, c]), (-normal, [a, c, b])] {
                        if points.iter().all(|v| n.dot(*v - a) < 1e-5) {
                            faces.push(Face {
                                normal: n,
                                triangle,
                            });
                        }
                    }
                }
            }
        }
        Self {
            faces,
            terrain: false,
        }
    }

    // Outskirts uses 12-sided truncated cones with a flat walkable crown.
    // Triangulate each face once, including the caps, in outward winding.
    pub fn hill(radius: f32, height: f32) -> Self {
        let mut faces = Vec::with_capacity(48);
        let mut add = |a: Vec3, b: Vec3, c: Vec3| {
            faces.push(Face {
                triangle: [a, b, c],
                normal: (b - a).cross(c - a).normalize(),
            });
        };
        let top = Vec3::Y * (0.5 * height);
        let ring =
            |i: usize| Vec3::Z.rotate_y((i % 12) as f32 * std::f32::consts::TAU / 12.) * radius;
        for i in 0..12 {
            let (a, b) = (ring(i), ring(i + 1));
            let (lo_a, lo_b) = (a - top, b - top);
            let (hi_a, hi_b) = (a * 0.28 + top, b * 0.28 + top);
            add(lo_a, lo_b, hi_a);
            add(hi_a, lo_b, hi_b);
            add(top, hi_a, hi_b);
            add(-top, lo_b, lo_a);
        }
        Self {
            faces,
            terrain: true,
        }
    }

    pub fn intersect(&self, p: Vec3, d: Vec3) -> Option<(f32, Vec3)> {
        let (mut near, mut far) = (0_f32, 1_f32);
        let mut normal = Vec3::ZERO;
        for face in &self.faces {
            let n = face.normal;
            let dist = n.dot(face.triangle[0] - p);
            let dir = n.dot(d);
            if dir.abs() < 1e-8 {
                if dist < 0. {
                    return None;
                }
            } else if dir > 0. {
                far = far.min(dist / dir);
            } else if dist / dir > near {
                near = dist / dir;
                normal = n;
            }
            if near > far {
                return None;
            }
        }
        Some((near, normal))
    }

    // Closest pair between the vertical capsule segment and a triangular
    // surface is either an endpoint projection or lies on an edge.
    pub fn separation(&self, base: Vec3, height: f32) -> Vec3 {
        let top = base.y + height;
        let mut gap = Vec3::splat(f32::INFINITY);
        let mut keep = |v: Vec3| {
            if v.length_squared() < gap.length_squared() {
                gap = v;
            }
        };
        for face in &self.faces {
            let n = face.normal;
            let [a, b, c] = face.triangle;
            let edges = [(a, b), (b, c), (c, a)];
            for p in [base, base.with_y(top)] {
                if edges
                    .iter()
                    .all(|&(u, v)| n.dot((v - u).cross(p - u)) >= -1e-5)
                {
                    keep(n * n.dot(p - a));
                }
            }
            for (u, v) in edges {
                let edge = v - u;
                let horizontal = edge.xz().length_squared();
                if horizontal > 0. {
                    let t = (base - u).xz().dot(edge.xz()) / horizontal;
                    let q = u + edge * t.clamp(0., 1.);
                    keep(base.with_y(q.y.clamp(base.y, top)) - q);
                }
                for p in [base, base.with_y(top)] {
                    let t = (p - u).dot(edge) / edge.length_squared();
                    keep(p - (u + edge * t.clamp(0., 1.)));
                }
            }
        }
        gap
    }

    // Handle a spawn overlapping a staircase. Use the nearest separating
    // plane while the capsule axis is inside the hull.
    pub fn recovery(&self, base: Vec3, height: f32, radius: f32) -> Vec3 {
        let mut depth = f32::INFINITY;
        let mut outward = Vec3::ZERO;
        for face in &self.faces {
            let n = face.normal;
            let dist = n.dot(base - face.triangle[0]) + (height * n.y).min(0.);
            if dist >= radius {
                return Vec3::ZERO;
            }
            if radius - dist < depth {
                depth = radius - dist;
                outward = n;
            }
        }
        if depth < radius {
            let gap = self.separation(base, height);
            return gap.normalize_or_zero() * (radius - gap.length()).max(0.);
        }
        outward * depth
    }

    pub fn overlaps(&self, p: Vec3, radius: f32, height: f32) -> bool {
        // Clip each face to the vertical range of the placement cylinder
        // and measure the distance to the resulting projected segments.
        if self.intersect(p, Vec3::Y * height).is_some() {
            return true;
        }
        let near = |a: Vec2, b: Vec2| {
            let edge = b - a;
            let t = if edge == Vec2::ZERO {
                0.
            } else {
                ((p.xz() - a).dot(edge) / edge.length_squared()).clamp(0., 1.)
            };
            (a + t * edge).distance_squared(p.xz()) <= radius * radius
        };
        for face in &self.faces {
            let [a, b, c] = face.triangle;
            let mut first = [None, None];
            for (u, v) in [(a, b), (b, c), (c, a)] {
                let mut span = [u, v];
                for (i, y) in [p.y, p.y + height].into_iter().enumerate() {
                    if (u.y < y) != (v.y < y) {
                        let cross = u.lerp(v, (y - u.y) / (v.y - u.y));
                        if let Some(other) = first[i]
                            && near(other, cross.xz())
                        {
                            return true;
                        }
                        first[i] = Some(cross.xz());
                        span[usize::from((u.y < y) == (i == 1))] = cross;
                    }
                }
                if u.y.min(v.y) <= p.y + height
                    && u.y.max(v.y) >= p.y
                    && near(span[0].xz(), span[1].xz())
                {
                    return true;
                }
            }
        }
        false
    }
}
