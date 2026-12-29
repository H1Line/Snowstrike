//! A flat hierarchy of bounds for the town's static collision shapes.
//! Dynamic cover is appended after the indexed prefix and scanned separately.
//! Edited wooden structures have a separate, smaller tree rebuilt on changes.
use super::{Arena, Block};
use glam::Vec3;

#[derive(Default)]
pub(super) struct Spatial {
    nodes: Vec<Node>,
    order: Vec<usize>,
}

struct Node {
    lo: Vec3,
    hi: Vec3,
    // Traversal skips the entire subtree when its bounds do not overlap.
    end: usize,
    first: usize,
    count: usize,
}

impl Block {
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let half = self.basis().abs() * (self.size * 0.5);
        (self.center - half, self.center + half)
    }
}

impl Spatial {
    pub fn new(blocks: &[Block]) -> Self {
        let mut index = Self {
            nodes: Vec::new(),
            order: (0..blocks.len()).collect(),
        };
        let bounds: Vec<_> = blocks.iter().map(Block::bounds).collect();
        index.split(&bounds, 0, blocks.len());
        index
    }

    fn split(&mut self, bounds: &[(Vec3, Vec3)], first: usize, count: usize) {
        let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        let ids = &mut self.order[first..first + count];
        for &i in ids.iter() {
            lo = lo.min(bounds[i].0);
            hi = hi.max(bounds[i].1);
        }
        let n = self.nodes.len();
        self.nodes.push(Node {
            lo: lo - Vec3::splat(1e-4),
            hi: hi + Vec3::splat(1e-4),
            first,
            count,
            end: n + 1,
        });
        if count > 6 {
            let axis = (hi - lo).max_position();
            let mid = count / 2;
            let key = |i: usize| (bounds[i].0 + bounds[i].1)[axis];
            ids.select_nth_unstable_by(mid, |&a, &b| key(a).total_cmp(&key(b)));
            self.split(bounds, first, mid);
            self.split(bounds, first + mid, count - mid);
            self.nodes[n].count = 0;
            self.nodes[n].end = self.nodes.len();
        }
    }
}

impl Spatial {
    pub(super) fn query<'a>(
        &'a self,
        blocks: &'a [Block],
        lo: Vec3,
        hi: Vec3,
    ) -> impl Iterator<Item = &'a Block> {
        let mut n = 0;
        let mut next = 0;
        let mut end = 0;
        std::iter::from_fn(move || {
            while next == end {
                let node = self.nodes.get(n)?;
                if lo.cmpgt(node.hi).any() || hi.cmplt(node.lo).any() {
                    n = node.end;
                } else {
                    next = node.first;
                    end = next + node.count;
                    n += 1;
                }
            }
            let i = self.order[next];
            next += 1;
            Some(&blocks[i])
        })
        .chain(&blocks[self.order.len()..])
    }
}

impl Arena {
    pub(crate) fn candidates(&self, lo: Vec3, hi: Vec3) -> impl Iterator<Item = &Block> {
        self.index.query(&self.blocks, lo, hi).chain(
            self.outskirts
                .iter()
                .flat_map(move |level| level.timber.candidates(lo, hi)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{Map, Surface};
    use glam::vec3;

    #[test]
    fn indexed_and_linear_queries_agree_with_open_gates_and_placed_cover() {
        let mut map = Arena::new(Map::District);
        map.activate(1, Some(0), None);
        map.blocks.push(Block::solid(
            vec3(-127., 2., 32.),
            vec3(3., 4., 0.25),
            Surface::Placed(1),
        ));
        let mut scan = Arena::default();
        scan.blocks.clone_from(&map.blocks);
        for i in 0..380 {
            let at = vec3(
                (i * 97 % 320 - 160) as f32,
                (i % 7) as f32 + 0.36,
                (i * 67 % 178 - 89) as f32,
            );
            let dir = Vec3::new(0.5, -0.23, 1.).rotate_y(i as f32);
            let (l, r) = (
                map.ray(at, at + dir * 56., false),
                scan.ray(at, at + dir * 56., false),
            );
            assert_eq!(l.map(|h| h.point), r.map(|h| h.point), "ray from {at}");
            let (l, r) = (map.sweep(at, 1.8, dir), scan.sweep(at, 1.8, dir));
            assert_eq!(
                l.map(|h| h.fraction),
                r.map(|h| h.fraction),
                "sweep from {at}"
            );
        }
        let from = vec3(-127., 2., 31.);
        assert_eq!(
            map.ray(from, from + Vec3::Z, false).unwrap().surface,
            Surface::Placed(1)
        );
    }
}
