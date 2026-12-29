//! The authored planks and overlays share their sectors with the collision map.
use super::{Batches, Instance, Layer, Library, Mesh, Vertex, intersects, rgb};
use crate::render::mesh::TIMBER;
use glam::{Mat4, Vec3, Vec3Swizzles, vec2, vec3};
use snowstrike::arena::timber::{CELL, HALF, Kind, Piece, Selection, Timber, Triangle, prism};
use std::{f32::consts::FRAC_PI_2, ops::Range};

struct Model {
    solid: Range<u32>,
    panels: [Range<u32>; 4],
    arrows: Range<u32>,
}

pub(super) struct Models([Vec<Model>; 5]);

fn triangle(m: &mut Mesh, kind: Kind, points: Triangle, turn: f32) {
    let rotated = points.map(|v| v.rotate_y(turn));
    let [a, b, c] = rotated;
    let n = (c - a).cross(b - a).normalize();
    for (v, position) in points.into_iter().zip(rotated) {
        let uv = match kind {
            Kind::Wall => v.xy(),
            Kind::Side => v.zy(),
            Kind::Stairs => vec2(v.x, v.y - v.z),
            _ => v.xz(),
        };
        m.indices.push(m.vertices.len() as u32);
        m.vertices
            .push(Vertex::painted(position, n, uv.to_array(), 0xffffff));
    }
}

fn stairs(mesh: &mut Mesh, mask: u8) {
    // The original computes absolute coordinates in double precision before
    // offsetting each tread. Rounding them early changes which vertices meet.
    let step = 2.7_f64 / 12.;
    for i in 0..12 {
        let h = f64::from(i) * step;
        let riser = vec3(-HALF, h as f32, (1.35 - h) as f32);
        let top = riser + Vec3::Y * step as f32;
        let back = top - Vec3::Z * step as f32;
        for (u, v) in [(riser, top), (top, back), (back, riser)] {
            let span = Vec3::X * CELL;
            for points in [[u, v, u + span], [u + span, v, v + span]] {
                triangle(mesh, Kind::Stairs, points, f32::from(mask) * FRAC_PI_2);
            }
        }
    }
}

impl Model {
    fn build(library: &mut Library, kind: Kind, mask: u8) -> Self {
        let sectors = &kind.geometry(mask).sectors;
        let mut solid = Mesh::default();
        let mut arrows = Mesh::default();
        if kind == Kind::Stairs {
            stairs(&mut solid, mask);
        }
        let panels = std::array::from_fn(|i| {
            let mut overlay = Mesh::default();
            let group = &sectors[i];
            let center = group.iter().flatten().copied().sum::<Vec3>() / (group.len() * 3) as f32;
            for &tri in group {
                triangle(&mut overlay, kind, tri.map(|v| v.lerp(center, 0.032)), 0.);
                if kind == Kind::Stairs || !kind.enabled(mask, i) {
                    continue;
                }
                let points = prism(tri, kind.axis());
                for face in [
                    [0, 2, 4],
                    [5, 3, 1],
                    [0, 1, 2],
                    [2, 1, 3],
                    [2, 3, 4],
                    [4, 3, 5],
                    [4, 5, 0],
                    [0, 5, 1],
                ] {
                    triangle(&mut solid, kind, face.map(|j| points[j]), 0.);
                }
            }
            if kind == Kind::Stairs {
                let [mid, a, b] = group[0];
                let out = (a + b) * 0.5 - mid;
                let wing = (a - b) * 0.13;
                triangle(
                    &mut arrows,
                    kind,
                    [
                        center + out * 0.16,
                        center - out * 0.14 + wing,
                        center - out * 0.14 - wing,
                    ],
                    0.,
                );
            }
            library.add(&overlay)
        });
        Self {
            solid: library.add(&solid.smooth_facets()),
            panels,
            arrows: library.add(&arrows),
        }
    }
}

impl Models {
    pub(super) fn new(library: &mut Library) -> Self {
        Self(Kind::ALL.map(|kind| {
            (0..kind.variants())
                .map(|mask| Model::build(library, kind, mask))
                .collect()
        }))
    }

    fn model(&self, piece: Piece) -> &Model {
        &self.0[piece.key.kind as usize][piece.mask as usize]
    }

    pub(super) fn stage(&self, b: &mut Batches, wood: &Timber, clip: Mat4, lights: &[Mat4; 4]) {
        let half = Vec3::splat(HALF + 0.07);
        for &piece in wood.pieces() {
            let center = piece.key.location() + Vec3::Y * HALF;
            let pose = Mat4::from_translation(piece.key.location());
            let mesh = &self.model(piece).solid;
            if intersects(clip, center, half) {
                b.push(Layer::Scenery, mesh, Instance::new(pose, TIMBER, 0.));
            }
            for (i, &light) in lights.iter().enumerate() {
                if intersects(light, center, half) {
                    b.push(Layer::Casters(i), mesh, Instance::new(pose, TIMBER, 0.));
                }
            }
        }
    }

    pub(super) fn selection(&self, b: &mut Batches, target: Selection) {
        let piece = target.piece;
        let model = self.model(piece);
        let pose = Mat4::from_translation(piece.key.location());
        let mut draw = |mesh: &Range<u32>, color: u32| {
            let rgba = Vec3::from(rgb(color >> 8)).extend((color & 255) as f32 / 255.);
            let mut instance = Instance::unlit(pose, rgba.to_array());
            instance.params[1] = 4.;
            b.push(Layer::Cloud, mesh, instance);
        };
        for (i, mesh) in model.panels.iter().enumerate() {
            let enabled = if piece.key.kind == Kind::Stairs {
                piece.mask as usize == i
            } else {
                piece.mask & (1 << i) != 0
            };
            let color = match (enabled, i == target.sector) {
                (true, false) => 0x50d5ffb0,
                (false, false) => 0xff745aa8,
                (true, true) => 0xffd976dc,
                (false, true) => 0xf03959e0,
            };
            draw(mesh, color);
        }
        if !model.arrows.is_empty() {
            draw(&model.arrows, 0xffffffff);
        }
    }
}
