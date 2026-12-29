//! Team decisions from Bots/coach.gd.
mod district;
mod grid;
use crate::{
    arena::Arena,
    movement::{Motion, Movement},
    player::{Player, Trigger},
    random::Random,
    simulation::Simulation,
    throws::{Ballistics, Kind},
    training::{Mode, Rules},
    weapons::{Arsenal, Gun, Slot},
};
use glam::{IVec2, Vec2, Vec3, Vec3Swizzles};
pub use grid::Grid;
use std::{
    collections::VecDeque,
    f32::consts::{PI, TAU},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    #[default]
    Medium,
    Expert,
}

pub fn loadout(index: usize) -> Arsenal {
    use Gun::*;
    const PRIMARY: [Gun; 6] = [Blizzard, Avalanche, Icicle, Snowstorm, Lobber, Polar];
    Arsenal::new(
        PRIMARY[index % PRIMARY.len()],
        if index.is_multiple_of(2) {
            Frost
        } else {
            Flurry
        },
    )
}

fn weapon(guns: &Arsenal, distance: f32) -> Option<Gun> {
    let (Some(primary), Some(backup)) = (guns.primary, guns.backup) else {
        return guns.primary.or(guns.backup);
    };
    if guns.refill > 0. {
        return guns.current();
    }
    let using_backup = guns.current() == Some(backup);
    let prefer_backup = if primary == Gun::Avalanche {
        distance > if using_backup { 13. } else { 16. }
    } else {
        distance < if using_backup { 8. } else { 6. }
    };
    if guns.stock(backup) > 0 && (guns.stock(primary) == 0 || prefer_backup) {
        Some(backup)
    } else {
        Some(primary)
    }
}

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

fn blocked(bot: &Player, other: &Player, arena: &Arena, sim: &Simulation) -> bool {
    sim.obscured(bot.eye(), other.eye()) || arena.ray(bot.eye(), other.eye(), false).is_some()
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
    let mega = arena.outskirts.is_some();
    let mut closest = if mega { f32::INFINITY } else { 100. };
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
        if distance >= 36. || cost >= best || blocked(bot, other, arena, sim) {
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
    result.goal = if mega && closest > 85. {
        // Signed remainders preserve the stagger of the original negative bot IDs.
        Vec3::new((bot.id % 5 * 5) as f32, 0., (bot.id % 3 * 5) as f32)
    } else {
        selected_goal.unwrap_or(result.goal)
    };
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

struct Mind {
    route: Route,
    tactics: district::Tactics,
    target: Option<Target>,
    healing: bool,
    ready: u32,
    shots: Option<u32>,
    error: Vec2,
}

#[derive(Default)]
pub struct Bot {
    pub motion: Motion,
    mind: Option<Mind>,
}

#[derive(Debug, Default)]
pub struct Command {
    pub movement: Movement,
    pub yaw: f32,
    pub pitch: f32,
    pub gun: Option<Gun>,
    pub reload: bool,
    pub fire: Trigger,
}

impl Command {
    pub fn equip(&self, bot: &mut Player) {
        let next = match self.gun {
            None => Some(Slot::Hands),
            Some(gun) if bot.guns.at(gun.slot()) == Some(gun) => Some(gun.slot()),
            _ => None,
        };
        bot.equip_slot(false, next, self.reload, None);
        bot.yaw = self.yaw;
        bot.pitch = self.pitch;
    }
}

pub struct Coach {
    pub(crate) grid: Grid,
    difficulty: Difficulty,
    pub(crate) random: Random,
}

/// Shared state at the instant a bot makes its decision.
pub struct MatchView<'a> {
    pub players: &'a [Player],
    pub arena: &'a Arena,
    pub sim: &'a Simulation,
    pub rules: &'a Rules,
    pub tick: u32,
}

fn objective(p: &Player, players: &[Player], rules: &Rules, pursuit: Vec3) -> Vec3 {
    let team = p.team as usize;
    match rules.mode {
        Mode::Deathmatch | Mode::Mega => pursuit,
        Mode::Assault => unreachable!("district objectives need the navigation grid"),
        Mode::Capture if rules.flags[1 - team] == Some(p.id) => rules.bases[team],
        Mode::Capture => rules
            .carrier(team, players)
            .map_or(rules.bases[1 - team], |carrier| carrier.position),
        Mode::Freeze => players
            .iter()
            .filter(|other| other.team == p.team && other.hp == 0)
            .min_by(|a, b| {
                p.position
                    .distance(a.position)
                    .total_cmp(&p.position.distance(b.position))
            })
            .map_or(pursuit, |mate| mate.position),
        Mode::League => {
            let (s, c) = (p.id as f32).sin_cos();
            Vec3::new(c, 0., s) * 1.6
        }
    }
}

fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

impl Coach {
    pub fn new(arena: &Arena, difficulty: Difficulty, seed: u64) -> Self {
        Self {
            grid: Grid::training(arena),
            difficulty,
            random: Random::new(seed),
        }
    }

    /// Single-target combat without an objective.
    pub fn think(
        &mut self,
        state: &mut Bot,
        index: usize,
        players: &[Player],
        arena: &Arena,
        sim: &Simulation,
        tick: u32,
    ) -> Command {
        self.decide(
            state,
            index,
            MatchView {
                players,
                arena,
                sim,
                tick,
                rules: &Rules::new(Mode::Deathmatch),
            },
        )
    }

    /// Simulate in roster order. Later bots see the movements of earlier players.
    pub fn decide(&mut self, state: &mut Bot, index: usize, world: MatchView<'_>) -> Command {
        let MatchView {
            players,
            arena,
            sim,
            tick,
            rules,
        } = world;
        let p = &players[index];
        let level = self.difficulty as usize;
        let turn = tick + p.id.unsigned_abs() * 17;
        let healing = p.hand.kind == Kind::Healing;
        let m = state.mind.get_or_insert_with(|| {
            // new_mind rolls the first maneuver delay even outside the district.
            Mind {
                route: Route::new(p, tick),
                tactics: district::Tactics::new(p, tick + self.random.range(17, 70)),
                target: None,
                healing: false,
                ready: 0,
                shots: None,
                error: Vec2::ZERO,
            }
        });
        let phase = rules.assault.as_ref().map(|s| s.phase);
        let changed = phase != m.tactics.phase;
        if turn.is_multiple_of([18, 12, 8][level]) || !m.route.planned || changed {
            let previous = m.target.map(|t| t.id);
            let scan = observe(p, players, previous, healing, arena, sim);
            if previous != scan.target.map(|t| t.id) {
                m.ready = tick + [36, 24, 16][level] + self.random.range(0, 5);
                m.shots = None;
            }
            m.target = scan.target;
            m.healing = healing;
            let goal = if phase.is_some() {
                self.district_goal(m, &world, p, &state.motion)
            } else {
                objective(p, players, rules, scan.goal)
            };
            if changed {
                m.tactics.phase = phase;
                m.route.avoid_until = 0;
                m.route.last_move = tick;
                m.route.position = p.position;
            }
            let far = rules.mode == Mode::Mega && p.position.distance_squared(goal) > 900.;
            let repath = if far {
                !m.route.planned || goal.distance_squared(m.route.goal) > 16.
            } else {
                m.route.needs_plan(goal)
            };
            if changed || repath {
                m.route.plan(goal, self.grid.path(p.position, goal));
            }
        }

        let steering = m.route.steer(p, tick, state.motion.grounded);
        let mut walk = steering.walk;
        let mut look = walk;
        let mut cmd = Command {
            gun: p.guns.current(),
            fire: if p.hand.wind > 0 {
                Trigger::Cancel
            } else {
                Trigger::Up
            },
            ..Default::default()
        };
        let rival = m
            .target
            .filter(|_| m.healing == healing)
            .and_then(|target| {
                players
                    .iter()
                    .find(|other| other.id == target.id && other.hp > 0)
                    .map(|other| (target, other))
            });
        if let Some((observed, other)) = rival {
            cmd.gun = weapon(&p.guns, p.position.distance(other.position));
            let gear = cmd
                .gun
                .map_or(Ballistics::HAND, |gun| gun.stats().ballistics);
            let mut target = observed.tracking - p.eye();
            let distance = f64::from(target.length());
            let travel = distance / f64::from(gear.speed);
            target += observed.velocity * travel as f32 * [0.10, 0.28, 0.50][level];
            target.y += (gear.gravity * travel * travel * 0.5) as f32;
            if m.shots != Some(p.hand.shots) {
                if m.shots.is_some() {
                    m.ready = tick
                        + (p.hand.cooldown * 60.).ceil() as u32
                        + [10, 7, 4][level]
                        + self.random.range(0, 4);
                }
                m.shots = Some(p.hand.shots);
                let mut width = [0.88, 0.65, 0.46][level] + [0.14, 0.09, 0.057][level] * distance;
                if !state.motion.grounded || state.motion.slide > 0. {
                    width *= 1.25;
                }
                m.error = Vec2::new(self.random.signed(width), self.random.signed(width) * 0.62);
            }
            target += target.cross(Vec3::Y).normalize_or_zero() * m.error.x + Vec3::Y * m.error.y;
            look = target.normalize_or_zero();
            if rules.mode == Mode::Deathmatch && distance < 9. {
                walk = look.cross(Vec3::Y).normalize_or_zero() * (turn as f32 * 0.032).sin()
                    + walk * if distance > 5. { 0.3 } else { -0.6 };
            }
        } else if let Some(gun) = cmd.gun {
            cmd.reload = p.guns.refill <= 0.
                && f32::from(p.guns.stock(gun)) < f32::from(gun.stats().capacity) * 0.45;
        }

        if rules.mode == Mode::Freeze && p.position.distance(m.route.goal) < 1.9 {
            walk = Vec3::ZERO;
        }
        let desired = if look.abs().max_element() < 1e-5 {
            p.yaw
        } else {
            (-look.x).atan2(-look.z)
        };
        let elevation = look.y.clamp(-1., 1.).asin().clamp(-1.47, 1.47);
        let rate = [3., 4.1, 5.4][level] / 60.;
        cmd.yaw = wrap(p.yaw + wrap(desired - p.yaw).clamp(-rate, rate));
        cmd.pitch = p.pitch + (elevation - p.pitch).clamp(-rate, rate);
        if let Some((_, other)) = rival
            && tick >= m.ready
            && wrap(desired - cmd.yaw).abs() < 0.055
            && (elevation - cmd.pitch).abs() < 0.055
            && p.position.distance_squared(other.position) < 1024.
        {
            let held = if cmd.gun.is_none() {
                p.hand.wind < 10 + level as u8 * 14
            } else {
                turn % 10 < 6 + level as u32 * 2
            };
            // Check live visibility on release. The cached observation can be several ticks old.
            if (cmd.gun.is_some() || !held) && blocked(p, other, arena, sim) {
                cmd.fire = Trigger::Cancel;
                m.target = None;
            } else {
                cmd.fire = if held { Trigger::Held } else { Trigger::Up };
            }
        }
        if phase.is_some() || rules.mode == Mode::Mega {
            (walk, cmd.movement) =
                self.district_move(m, &world, p, &state.motion, steering, rival.is_some());
        } else {
            cmd.movement.run = steering.run;
            cmd.movement.jump = steering.jump;
        }
        cmd.movement.wish = walk.rotate_y(-cmd.yaw).xz().clamp_length_max(1.);
        cmd
    }

    pub fn fire(&mut self, p: &mut Player, trigger: Trigger, sim: &mut Simulation) {
        p.fire(trigger, &mut self.random, &mut sim.balls);
    }
}
