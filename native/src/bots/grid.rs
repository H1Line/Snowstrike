//! One-metre navigation cells for offline arenas (Maps/arena.gd).
use crate::arena::{Arena, Shape};
use glam::{IVec2, Vec2, Vec3, Vec3Swizzles, ivec2};

#[derive(Clone, Copy)]
struct Visit {
    at: IVec2,
    cost: f32,
    estimate: f32,
}

impl Visit {
    fn before(self, other: Self) -> bool {
        self.estimate < other.estimate
            || (self.estimate == other.estimate && self.cost > other.cost)
    }
}

// Keep exactly one entry per open cell. Leaving stale entries in a BinaryHeap
// changes which equally short route wins on opposite sides of the same wall.
#[derive(Default)]
struct Frontier(Vec<Visit>);

impl Frontier {
    fn reset(&mut self, start: IVec2) {
        self.0.clear();
        self.0.push(Visit {
            at: start,
            cost: 0.,
            estimate: 0.,
        });
    }

    fn raise(&mut self, mut i: usize, visit: Visit) {
        while i > 0 {
            let parent = (i - 1) / 2;
            if !visit.before(self.0[parent]) {
                break;
            }
            self.0[i] = self.0[parent];
            i = parent;
        }
        self.0[i] = visit;
    }

    fn update(&mut self, visit: Visit, discovered: bool) {
        let i = if discovered {
            self.0.iter().position(|v| v.at == visit.at).unwrap()
        } else {
            self.0.push(visit);
            self.0.len() - 1
        };
        self.raise(i, visit);
    }

    fn pop(&mut self) -> Option<Visit> {
        let first = *self.0.first()?;
        let last = self.0.pop()?;
        if !self.0.is_empty() {
            let mut i = 0;
            while 2 * i + 1 < self.0.len() {
                let left = 2 * i + 1;
                let right = left + 1;
                let child = if right == self.0.len() || self.0[left].before(self.0[right]) {
                    left
                } else {
                    right
                };
                self.0[i] = self.0[child];
                i = child;
            }
            self.raise(i, last);
        }
        Some(first)
    }
}

// The outer walls lie outside the pathfinding region.
#[derive(Clone, Copy)]
struct Region {
    edge: IVec2,
    width: usize,
}

impl Region {
    fn index(self, at: IVec2) -> usize {
        let p = at + self.edge;
        p.y as usize * self.width + p.x as usize
    }
}

/// One copy of the map and reusable A* scratch space per match.
pub struct Grid {
    region: Region,
    solid: Vec<bool>,
    cost: Vec<f32>,
    previous: Vec<IVec2>,
    open: Frontier,
}

impl Grid {
    pub fn training(arena: &Arena) -> Self {
        let town = arena.district.is_some() || arena.outskirts.is_some();
        let edge = arena.map.extents() - if town { IVec2::ZERO } else { IVec2::ONE };
        let width = (edge.x * 2 + 1) as usize;
        let count = width * (edge.y * 2 + 1) as usize;
        let region = Region { edge, width };
        let mut grid = Self {
            region,
            solid: vec![false; count],
            cost: vec![f32::INFINITY; count],
            previous: vec![IVec2::ZERO; count],
            open: Frontier::default(),
        };
        if town {
            grid.refresh(arena);
            return grid;
        }
        for b in &arena.blocks {
            let half = b.size * 0.5;
            if b.surface.is_none() || b.center.y - half.y >= 1.65 || b.center.y + half.y <= 0.42 {
                continue;
            }
            // Models and map blocks use different Rect2.grow margins. Preserve
            // the half-open far edge and single-precision operation order.
            let margin = match b.shape {
                Shape::Prop => 0.48,
                Shape::Box => 0.5,
                _ => continue,
            };
            let lo = b.center.xz() - half.xz() - Vec2::splat(margin);
            let hi = lo + (b.size.xz() + Vec2::splat(2. * margin));
            let lo = lo.ceil().as_ivec2().max(-edge);
            let hi = hi.ceil().as_ivec2().min(edge + IVec2::ONE);
            for z in lo.y..hi.y {
                for x in lo.x..hi.x {
                    grid.solid[region.index(ivec2(x, z))] = true;
                }
            }
        }
        grid
    }

    /// District gates affect navigation until the last player clears the door.
    pub fn refresh(&mut self, arena: &Arena) {
        let layout = arena.district.as_ref();
        self.solid.fill(layout.is_some());
        let edge = self.region.edge;
        let mut fill = |lo: Vec3, hi: Vec3, margin: f32, solid: bool| {
            if lo.y > 1.7 || hi.y < 0.4 {
                return;
            }
            let first = (lo.xz() - Vec2::splat(margin)).ceil().as_ivec2().max(-edge);
            let last = (hi.xz() + Vec2::splat(margin)).floor().as_ivec2().min(edge);
            for z in first.y..=last.y {
                for x in first.x..=last.x {
                    self.solid[self.region.index(ivec2(x, z))] = solid;
                }
            }
        };
        if let Some(layout) = layout {
            for (i, s) in layout.sections.iter().enumerate() {
                if layout.traversable(i as u8) {
                    let area = s.bounds;
                    fill(
                        area.center - area.size * 0.5,
                        area.center + area.size * 0.5,
                        0.,
                        false,
                    );
                }
            }
        }
        for b in &arena.blocks {
            // The authored grid excludes the walkable terrain triangles.
            if matches!(b.surface, None | Some(crate::arena::Surface::Placed(_)))
                || matches!(b.shape, Shape::Bank { hull, .. } if hull.terrain)
            {
                continue;
            }
            let (lo, hi) = b.bounds();
            fill(lo, hi, 0.55, true);
        }
    }

    pub fn clear(&self, at: IVec2) -> bool {
        at.abs().cmple(self.region.edge).all() && !self.solid[self.region.index(at)]
    }

    pub fn nearest(&self, position: Vec3) -> IVec2 {
        let center = position
            .xz()
            .round()
            .as_ivec2()
            .clamp(-self.region.edge, self.region.edge);
        for r in 0..=4 {
            for x in -r..=r {
                for z in -r..=r {
                    let cell = center + ivec2(x, z);
                    if self.clear(cell) {
                        return cell;
                    }
                }
            }
        }
        IVec2::ZERO
    }

    /// Excludes the cell under the bot. No path means the original direct steering fallback.
    pub fn path(&mut self, from: Vec3, goal: Vec3) -> Vec<IVec2> {
        let start = self.nearest(from);
        let end = self.nearest(goal);
        if start == end || !self.clear(start) || !self.clear(end) {
            return Vec::new();
        }
        self.cost.fill(f32::INFINITY);
        self.cost[self.region.index(start)] = 0.;
        self.open.reset(start);
        while let Some(Visit { at, cost, .. }) = self.open.pop() {
            if at == end {
                let mut path = Vec::new();
                let mut cell = end;
                while cell != start {
                    path.push(cell);
                    cell = self.previous[self.region.index(cell)];
                }
                path.reverse();
                return path;
            }
            // Closed cells are never revisited.
            self.cost[self.region.index(at)] = f32::NEG_INFINITY;
            let sides = [IVec2::NEG_Y, IVec2::X, IVec2::Y, IVec2::NEG_X];
            let clear = sides.map(|d| self.clear(at + d));
            // Cardinal neighbours clockwise from north, diagonals from north-west.
            for (i, side) in [0, 1, 2, 3, 3, 0, 1, 2].into_iter().enumerate() {
                if !clear[side] {
                    continue;
                }
                let mut next = at + sides[side];
                let step = if i < 4 {
                    1.
                } else {
                    let adjacent = (side + 1) % 4;
                    next += sides[adjacent];
                    if !clear[adjacent] || !self.clear(next) {
                        continue;
                    }
                    std::f32::consts::SQRT_2
                };
                let candidate = cost + step;
                let j = self.region.index(next);
                if candidate < self.cost[j] {
                    let discovered = self.cost[j].is_finite();
                    self.cost[j] = candidate;
                    self.previous[j] = at;
                    self.open.update(
                        Visit {
                            at: next,
                            cost: candidate,
                            estimate: candidate + (end - next).as_vec2().length(),
                        },
                        discovered,
                    );
                }
            }
        }
        Vec::new()
    }
}
