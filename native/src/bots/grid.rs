//! One-metre navigation cells for the training park (Maps/arena.gd).
use crate::arena::Arena;
use glam::{IVec2, Vec2, Vec3, Vec3Swizzles, ivec2};

// The two perimeter walls are outside the pathfinding region.
const EDGE: IVec2 = ivec2(28, 19);
const WIDTH: usize = (EDGE.x * 2 + 1) as usize;
const COUNT: usize = WIDTH * (EDGE.y * 2 + 1) as usize;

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

fn index(at: IVec2) -> usize {
    let p = at + EDGE;
    p.y as usize * WIDTH + p.x as usize
}

/// One copy of the map and reusable A* scratch space per match.
pub struct Grid {
    solid: Vec<bool>,
    cost: Vec<f32>,
    previous: Vec<IVec2>,
    open: Frontier,
}

impl Grid {
    pub fn training(arena: &Arena) -> Self {
        let mut solid = vec![false; COUNT];
        for b in &arena.blocks {
            let half = b.size * 0.5;
            if b.surface.is_none()
                || b.roll != 0.
                || b.center.y - half.y >= 1.65
                || b.center.y + half.y <= 0.42
            {
                continue;
            }
            // register_bounds grows a half-open rectangle by half a cell.
            let lo = (b.center.xz() - half.xz() - Vec2::splat(0.5))
                .ceil()
                .as_ivec2()
                .max(-EDGE);
            let hi = (b.center.xz() + half.xz() + Vec2::splat(0.5))
                .ceil()
                .as_ivec2()
                .min(EDGE + IVec2::ONE);
            for z in lo.y..hi.y {
                for x in lo.x..hi.x {
                    solid[index(ivec2(x, z))] = true;
                }
            }
        }
        Self {
            solid,
            cost: vec![f32::INFINITY; COUNT],
            previous: vec![IVec2::ZERO; COUNT],
            open: Frontier::default(),
        }
    }

    fn clear(&self, at: IVec2) -> bool {
        at.abs().cmple(EDGE).all() && !self.solid[index(at)]
    }

    pub fn nearest(&self, position: Vec3) -> IVec2 {
        let center = position.xz().round().as_ivec2().clamp(-EDGE, EDGE);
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
        self.cost[index(start)] = 0.;
        self.open.reset(start);
        while let Some(Visit { at, cost, .. }) = self.open.pop() {
            if at == end {
                let mut path = Vec::new();
                let mut cell = end;
                while cell != start {
                    path.push(cell);
                    cell = self.previous[index(cell)];
                }
                path.reverse();
                return path;
            }
            // Closed cells are never revisited.
            self.cost[index(at)] = f32::NEG_INFINITY;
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
                let j = index(next);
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
