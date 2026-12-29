//! The same four sectors drive aiming, anchoring, rendering and collision.
use super::{CELL, HALF, Key, Kind, NORTH};
use crate::arena::{Block, Shape, Surface, hull::Hull};
use glam::{IVec3, Vec3, vec3};
use std::{
    f32::consts::{FRAC_PI_2, FRAC_PI_4, SQRT_2},
    sync::LazyLock,
};

pub type Triangle = [Vec3; 3];

const CORNERS: [Vec3; 4] = [
    vec3(-HALF, 0., -HALF),
    vec3(-HALF, 0., HALF),
    vec3(HALF, 0., HALF),
    vec3(HALF, 0., -HALF),
];

pub struct Geometry {
    pub sectors: [Vec<Triangle>; 4],
    anchors: Vec<IVec3>,
    shapes: Vec<Panel>,
}

struct Panel {
    center: Vec3,
    size: Vec3,
    hull: Option<Hull>,
}

impl Kind {
    pub fn axis(self) -> Vec3 {
        match self {
            Self::Wall => Vec3::Z,
            Self::Side => Vec3::X,
            _ => Vec3::Y,
        }
    }

    pub fn enabled(self, mask: u8, sector: usize) -> bool {
        matches!(self, Self::Stairs | Self::Roof) || mask & (1 << sector) != 0
    }

    pub fn geometry(self, mask: u8) -> &'static Geometry {
        static PIECES: LazyLock<[Vec<Geometry>; 5]> = LazyLock::new(|| {
            Kind::ALL.map(|kind| {
                (0..kind.variants())
                    .map(|mask| Geometry::new(kind, mask))
                    .collect()
            })
        });
        &PIECES[self as usize][mask as usize]
    }
}

pub fn prism(tri: Triangle, axis: Vec3) -> [Vec3; 6] {
    std::array::from_fn(|i| tri[i / 2] + axis * if i % 2 == 0 { 0.07 } else { -0.07 })
}

fn sectors(kind: Kind, mask: u8, i: usize) -> Vec<Triangle> {
    let center = Vec3::Y * HALF;
    let corner = CORNERS[i];
    match kind {
        Kind::Stairs => {
            let high = NORTH.rotate_y(f32::from(mask) * FRAC_PI_2).round();
            let at = |p: Vec3| p + center * (1. + p.dot(high) / HALF);
            vec![[center, at(CORNERS[(i + 3) % 4]), at(corner)]]
        }
        Kind::Roof => {
            let at = |j| {
                CORNERS[j]
                    + if mask & (1_u8 << j) == 0 {
                        Vec3::Y * CELL
                    } else {
                        Vec3::ZERO
                    }
            };
            let a = at(i);
            [(i + 1) % 4, (i + 3) % 4]
                .map(|j| [a, (a + at(j)) * 0.5, center])
                .to_vec()
        }
        _ => {
            let [a, b, c, d] =
                [corner, corner.with_z(0.), Vec3::ZERO, corner.with_x(0.)].map(|v| match kind {
                    Kind::Wall => vec3(v.x, HALF - v.z, -HALF),
                    Kind::Side => vec3(-HALF, HALF - v.z, v.x),
                    _ => v,
                });
            vec![[a, b, c], [a, c, d]]
        }
    }
}

impl Geometry {
    fn new(kind: Kind, mask: u8) -> Self {
        let sectors = std::array::from_fn(|i| sectors(kind, mask, i));
        let mut anchors = Vec::new();
        let mut shapes = Vec::new();
        for (i, group) in sectors.iter().enumerate() {
            if !kind.enabled(mask, i) {
                continue;
            }
            for &v in group.iter().flatten() {
                let key = (v * 4. / CELL).round().as_ivec3();
                if !anchors.contains(&key) {
                    anchors.push(key);
                }
            }
            if kind == Kind::Roof {
                for &tri in group {
                    let points = prism(tri, Vec3::Y);
                    let min = points.into_iter().reduce(Vec3::min).unwrap();
                    let max = points.into_iter().reduce(Vec3::max).unwrap();
                    let center = (max + min) * 0.5;
                    let hull = Hull::new(&points.map(|v| v - center));
                    shapes.push(Panel {
                        center,
                        size: max - min,
                        hull: Some(hull),
                    });
                }
            } else if kind != Kind::Stairs {
                // Both triangular prisms in a flat quadrant form exactly one box.
                let [a, _, b] = group[0];
                shapes.push(Panel {
                    center: (a + b) * 0.5,
                    size: (b - a).abs() + kind.axis() * 0.14,
                    hull: None,
                });
            }
        }
        if kind == Kind::Stairs {
            shapes.push(Panel {
                center: Vec3::Y * HALF,
                size: vec3(CELL, 0.10, CELL * SQRT_2),
                hull: None,
            });
        }
        Self {
            sectors,
            anchors,
            shapes,
        }
    }

    pub(super) fn anchors(&self, key: Key) -> impl Iterator<Item = IVec3> + '_ {
        self.anchors.iter().map(move |a| key.cell * 4 + *a)
    }

    pub(super) fn blocks(&'static self, key: Key, mask: u8) -> impl Iterator<Item = Block> {
        self.shapes.iter().map(move |panel| {
            let shape = if let Some(hull) = &panel.hull {
                Shape::Bank { yaw: 0., hull }
            } else if key.kind == Kind::Stairs {
                Shape::Ramp {
                    yaw: f32::from(mask) * FRAC_PI_2,
                    pitch: FRAC_PI_4,
                }
            } else {
                Shape::Box
            };
            Block {
                shape,
                ..Block::solid(
                    key.location() + panel.center,
                    panel.size,
                    Surface::Timber(key),
                )
            }
        })
    }
}

/// Double-sided picking also visits triangles in removed panels.
pub(super) fn distance(origin: Vec3, dir: Vec3, [a, b, c]: Triangle) -> Option<f32> {
    let (u, v) = (b - a, c - a);
    let cross = dir.cross(v);
    let det = u.dot(cross);
    if det.abs() < 1e-6 {
        return None;
    }
    let offset = origin - a;
    let x = offset.dot(cross) / det;
    let q = offset.cross(u);
    let y = dir.dot(q) / det;
    let t = v.dot(q) / det;
    (x >= 0. && y >= 0. && x + y <= 1. && t > 1e-5).then_some(t)
}
