//! Placement checks against the arena's actual walls, ramps, banks and capsules.
use super::{Arena, Block, CELL, Kind, Piece, Surface, Timber};
use crate::{arena::Shape, player::Player};
use glam::Vec3;

#[derive(Default)]
struct Convex {
    vertices: Vec<Vec3>,
    normals: Vec<Vec3>,
    edges: Vec<Vec3>,
}

fn add_axis(axes: &mut Vec<Vec3>, dir: Vec3) {
    if let Some(unit) = dir.try_normalize()
        && !axes.iter().any(|a| a.dot(unit).abs() > 1. - 1e-6)
    {
        axes.push(unit);
    }
}

impl Convex {
    fn new(b: &Block) -> Self {
        let basis = b.basis();
        let mut shape = Self::default();
        if let Shape::Bank { hull, .. } = b.shape {
            for triangle in hull.triangles() {
                let [a, b, c] = triangle.map(|v| b.center + basis * v);
                add_axis(&mut shape.normals, (b - a).cross(c - a));
                for edge in [b - a, c - b, a - c] {
                    add_axis(&mut shape.edges, edge);
                }
                for v in [a, b, c] {
                    if !shape.vertices.contains(&v) {
                        shape.vertices.push(v);
                    }
                }
            }
        } else {
            for i in 0..3 {
                shape.normals.push(basis.col(i));
                shape.edges.push(basis.col(i));
            }
            for i in 0..8 {
                let sign = |bit| if (i & bit) == 0 { -0.5 } else { 0.5 };
                let offset = b.size * Vec3::new(sign(1), sign(2), sign(4));
                shape.vertices.push(b.center + basis * offset);
            }
        }
        shape
    }

    fn interval(&self, axis: Vec3) -> (f32, f32) {
        self.vertices
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), v| {
                let at = v.dot(axis);
                (lo.min(at), hi.max(at))
            })
    }

    // Separating axes are face normals of either polyhedron or the cross
    // product of two edges, one from each polyhedron.
    fn overlaps(&self, other: &Self) -> bool {
        let separated = |axis: Vec3| {
            let (lo, hi) = self.interval(axis);
            let (min, max) = other.interval(axis);
            lo >= max || min >= hi
        };
        if self
            .normals
            .iter()
            .chain(&other.normals)
            .any(|&axis| separated(axis))
        {
            return false;
        }
        for &a in &self.edges {
            for &b in &other.edges {
                let axis = a.cross(b);
                if axis.length_squared() > 1e-10 && separated(axis) {
                    return false;
                }
            }
        }
        true
    }
}

fn obstructs(panel: &Block, other: &Block) -> bool {
    let (a, b) = panel.bounds();
    let (u, v) = other.bounds();
    if a.cmpge(v).any() || u.cmpge(b).any() {
        return false;
    }
    match (panel.shape, other.shape) {
        (Shape::Box, Shape::Box) => true,
        (_, Shape::Cylinder) => panel.overlaps_probe(
            other.center - Vec3::Y * other.size.y * 0.5,
            other.size.x * 0.5,
            other.size.y,
        ),
        _ => Convex::new(panel).overlaps(&Convex::new(other)),
    }
}

impl Timber {
    pub(super) fn valid(
        &self,
        map: &Arena,
        piece: &mut Piece,
        players: &[Player],
        builder: &Player,
        edit: bool,
    ) -> bool {
        if !piece.in_bounds() {
            return false;
        }
        let key = piece.key;
        let underfoot = key.kind == Kind::Floor && builder.position.y >= key.location().y - 0.01;
        for panel in piece.blocks() {
            let (lo, hi) = panel.bounds();
            // The first static body on Outskirts is the snow plane. Wooden
            // panels may meet or intersect other wooden panels.
            if map.candidates(lo, hi).any(|b| {
                b.surface.is_some()
                    && !matches!(b.surface, Some(Surface::Timber(_)))
                    && !std::ptr::eq(b, &map.blocks[0])
                    && obstructs(&panel, b)
            }) {
                return false;
            }
            if players.iter().any(|p| {
                p.hp > 0
                    && !(underfoot && p.id == builder.id)
                    && panel.overlaps_player(p.position, p.pose().height)
            }) {
                return false;
            }
        }
        let mut linked = false;
        for point in piece.anchors() {
            linked |= self.joints.contains_key(&point);
            if point.y == 0 {
                piece.rooted = true;
            }
            if !piece.rooted {
                let pos = point.as_vec3() * (CELL * 0.25);
                if let Some(hit) = map.ray(pos + Vec3::Y * 0.15, pos - Vec3::Y * 0.2, false)
                    && !matches!(hit.surface, Surface::Timber(_) | Surface::Placed(_))
                {
                    piece.rooted = true;
                }
            }
        }
        edit || linked || piece.rooted
    }
}
