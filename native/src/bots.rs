//! Team deathmatch observation and path following from Bots/coach.gd.
use crate::{arena::Arena, player::Player, simulation::Simulation};
use glam::{IVec2, Vec3, Vec3Swizzles};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    pub id: i32,
    pub tracking: Vec3,
    pub velocity: Vec3,
}

#[derive(Debug, Default)]
pub struct Observation {
    pub goal: Vec3,
    pub target: Option<Target>,
}

/// Keep the last observation between planning ticks. An unseen enemy can still
/// be a movement goal, but cannot be selected for a shot.
pub fn observe(
    bot: &Player,
    players: &[Player],
    previous: Option<i32>,
    healing: bool,
    arena: &Arena,
    sim: &Simulation,
) -> Observation {
    let mut result = Observation::default();
    let mut closest = 100.;
    let mut best = 100.;
    let mut selected_goal = None;
    for other in players {
        if other.id == bot.id || other.hp == 0 {
            continue;
        }
        let ally = other.team == bot.team;
        let distance = bot.position.distance(other.position);
        if !ally && distance < closest {
            closest = distance;
            result.goal = other.position;
        }
        if ally != healing || (ally && other.hp > 80) {
            continue;
        }
        let cost = f64::from(distance) * if previous == Some(other.id) { 0.77 } else { 1. };
        if distance >= 36.
            || cost >= best
            || sim.obscured(bot.eye(), other.eye())
            || arena.ray(bot.eye(), other.eye(), false).is_some()
        {
            continue;
        }
        best = cost;
        selected_goal = Some(other.position);
        result.target = Some(Target {
            id: other.id,
            tracking: other.eye() - Vec3::Y * 0.38,
            velocity: other.velocity,
        });
    }
    result.goal = selected_goal.unwrap_or(result.goal);
    result
}

#[derive(Debug, Default)]
pub struct Steering {
    pub walk: Vec3,
    pub run: bool,
    pub jump: bool,
}

pub struct Route {
    cells: VecDeque<IVec2>,
    goal: Vec3,
    planned: bool,
    holding: bool,
    last_move: u32,
    position: Vec3,
    retries: u32,
    avoid_until: u32,
    escape: Vec3,
}

impl Route {
    pub fn new(bot: &Player, tick: u32) -> Self {
        Self {
            cells: VecDeque::new(),
            goal: bot.position,
            planned: false,
            holding: false,
            last_move: tick,
            position: bot.position,
            retries: 0,
            avoid_until: 0,
            escape: Vec3::ZERO,
        }
    }

    pub fn needs_plan(&self, goal: Vec3) -> bool {
        !self.planned || self.goal.distance_squared(goal) > 0.9
    }

    /// The starting cell is excluded. Empty routes steer directly to the goal.
    pub fn plan(&mut self, goal: Vec3, cells: impl IntoIterator<Item = IVec2>) {
        self.goal = goal;
        self.cells.clear();
        self.cells.extend(cells);
        self.planned = true;
    }

    pub fn steer(&mut self, bot: &Player, tick: u32, grounded: bool) -> Steering {
        let spot = bot.position;
        let mut delta = self.goal - spot;
        delta.y = 0.;
        while let Some(cell) = self.cells.front() {
            let point = Vec3::new(cell.x as f32, spot.y, cell.y as f32);
            if spot.distance(point) > 0.52 {
                delta = point - spot;
                break;
            }
            self.cells.pop_front();
        }
        let distance = delta.length();
        let last = self.cells.len() <= 1;
        self.holding = last && distance < if self.holding { 0.98 } else { 0.48 };
        let mut command = Steering {
            run: true,
            ..Default::default()
        };
        if self.holding {
            self.last_move = tick;
            self.position = spot;
            self.avoid_until = 0;
            self.retries = 0;
            return command;
        }
        command.walk = delta.normalize_or_zero();
        if last && distance < 2.2 {
            command.run = false;
            command.walk *= ((distance - 0.35) / 1.4).clamp(0., 1.);
        }
        if tick - self.last_move >= 36 {
            if spot.xz().distance(self.position.xz()) < 0.65 && distance > 0.65 {
                self.retries += 1;
                self.planned = false;
                let side = if bot.id.rem_euclid(2) == (self.retries % 2) as i32 {
                    -1.
                } else {
                    1.
                };
                self.escape =
                    (command.walk * 0.35 + command.walk.cross(Vec3::Y) * side).normalize_or_zero();
                self.avoid_until = tick + 22;
                command.jump = grounded;
            } else {
                self.retries = 0;
            }
            self.last_move = tick;
            self.position = spot;
        }
        if tick < self.avoid_until {
            command.walk = self.escape;
        } else if tick == self.avoid_until {
            self.planned = false;
        }
        command
    }
}
