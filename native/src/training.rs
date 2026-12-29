//! Shared team simulation for practice, private matches and the reference lane.
pub mod assault;
mod ceremony;
pub mod mega;
pub(crate) mod replication;
pub mod room;
mod rules;
use crate::{
    DT,
    arena::{Arena, Map, outskirts::Storm},
    bots::{Bot, Coach, Difficulty, MatchView, loadout},
    movement::{Motion, Movement},
    player::{Player, Trigger, WIND_MIN},
    simulation::{Event, Simulation},
    throws::{Guide, Kind},
    view::{ArcGuide, View, actor::Actor},
    weapons::{Arsenal, Slot},
};
pub use ceremony::Ceremony;
use glam::{Vec2, Vec3, vec3};
pub use rules::{Mode, Rules};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const LANE_ORIGIN: Vec3 = vec3(-8., 0.055, 0.);
pub const LANE_TARGET: Vec3 = vec3(6., 0.055, 0.);
const BOT_NAMES: [&str; 19] = [
    "Юла",
    "Кедр",
    "Лис",
    "Норд",
    "Плюш",
    "Мох",
    "Фьорд",
    "Вьюга",
    "Шишка",
    "Тайга",
    "Лёд",
    "Сова",
    "Рысь",
    "Буран",
    "Снегирь",
    "Сугроб",
    "Янтарь",
    "Искра",
    "Скат",
];
/// Standard practice seats five players per side. Mega has ten per side.
pub const MAX_BOTS: usize = 9;
pub const MAX_PLAYERS: usize = BOT_NAMES.len() + 1;
/// A selected side stays fixed across matches. Dedicated modes redraw Auto.
pub const AUTO_TEAM: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Practice {
    pub bots: usize,
    pub difficulty: Difficulty,
    pub team: u8,
    pub map: Map,
    pub mode: Mode,
}

impl Default for Practice {
    fn default() -> Self {
        Self {
            bots: 3,
            difficulty: Difficulty::Medium,
            team: 0,
            map: Map::Park,
            mode: Mode::Deathmatch,
        }
    }
}

struct Teams {
    setup: Practice,
    seed: u64,
    coach: Coach,
}

// Player zero owns the local camera. Every other participant has independent
// movement state, but only server-controlled bots need an AI plan.
enum Driver {
    Human(Motion),
    Bot(Box<Bot>),
}

impl Driver {
    fn motion(&self) -> &Motion {
        match self {
            Self::Human(motion) => motion,
            Self::Bot(bot) => &bot.motion,
        }
    }

    fn motion_mut(&mut self) -> &mut Motion {
        match self {
            Self::Human(motion) => motion,
            Self::Bot(bot) => &mut bot.motion,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, serde::Serialize, serde::Deserialize)]
pub enum Message {
    Elimination { owner: Option<usize>, victim: usize },
    Fall { victim: usize },
    Storm { moving: bool },
    Lives { deaths: u16 },
    Delivery(mega::Delivery),
    Horn,
    Text(String),
}

impl Message {
    pub fn major(&self) -> bool {
        matches!(
            self,
            Self::Horn
                | Self::Storm { .. }
                | Self::Lives { .. }
                | Self::Delivery(mega::Delivery::Arrived | mega::Delivery::Received)
        )
    }
}

#[derive(Debug)]
pub struct Notice {
    pub message: Message,
    pub count: u32,
    pub age: f32,
    pub y: f32,
}
pub const SUPPLY: [u8; 11] = [0, 16, 0, 16, 12, 3, 12, 2, 4, 4, 2];
pub const WHEEL_SIZE: usize = 6;
pub const SPECIAL: [Kind; 9] = [
    Kind::Ice,
    Kind::Lemon,
    Kind::Frost,
    Kind::Bounce,
    Kind::Stone,
    Kind::Transfer,
    Kind::Grenade,
    Kind::Smoke,
    Kind::Frag,
];

pub fn ammo_order(specials: &[Kind]) -> Vec<Kind> {
    let mut order = vec![Kind::Snow];
    for &k in specials {
        if SPECIAL.contains(&k) && !order.contains(&k) {
            order.push(k);
            if order.len() == WHEEL_SIZE {
                break;
            }
        }
    }
    order
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Input {
    pub build: Option<crate::arena::timber::Action>,
    pub movement: Movement,
    pub fire: Trigger,
    pub heal: bool,
    pub assist: bool,
    pub ammo: Option<Kind>,
    pub slot: Option<Slot>,
    pub reload: bool,
    pub look: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    feature = "client",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct Settings {
    pub fov: f32,
    pub sensitivity: f32,
    pub volume: u8,
    pub fullscreen: bool,
    pub bob: bool,
    pub fx: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            fov: 77.,
            sensitivity: 2.4,
            volume: 70,
            fullscreen: true,
            bob: true,
            fx: true,
        }
    }
}

#[derive(Default)]
pub struct Wheel {
    pub cursor: Vec2,
    pub held: f64,
    pub down: bool,
}

impl Wheel {
    pub fn open(&self) -> bool {
        self.down && self.held >= 0.24
    }

    pub fn angle(index: usize, count: usize) -> f32 {
        (if count == 2 { -PI * 0.25 } else { -FRAC_PI_2 }) + TAU * index as f32 / count as f32
    }

    pub fn choice(&self, kinds: &[Kind], p: &Player) -> Option<Kind> {
        if !self.open() || self.cursor.length_squared() <= 16. * 16. {
            return None;
        }
        let count = kinds.len();
        let delta = self.cursor.to_angle() - Self::angle(0, count);
        let index = (delta * count as f32 / TAU).round() as i32;
        let kind = kinds[index.rem_euclid(count as i32) as usize];
        p.hand.available(kind).then_some(kind)
    }
}

pub struct Training {
    pub arena: Arena,
    pub players: Vec<Player>,
    pub motion: Motion,
    pub sim: Simulation,
    pub view: View,
    pub actors: Vec<Actor>,
    focus: usize,
    pub settings: Settings,
    pub kinds: Vec<Kind>,
    pub wheel: Wheel,
    pub paused: bool,
    pub lobby: bool,
    /// Only present on a connected client. Authority stays with the room.
    pub online: Option<crate::net::Online>,
    mail: Option<Vec<(Option<i32>, Message)>>,
    pub tick: u32,
    pub time: f64,
    pub end_left: f64,
    pub scores: [u8; 2],
    pub rules: Rules,
    pub ceremony: Option<Ceremony>,
    pub hit_left: f32,
    pub hurt_left: f32,
    pub damage_direction: f32,
    pub feed: Vec<Notice>,
    pub eliminations: Vec<(usize, f32)>,
    pub bursts: Vec<Burst>,
    pub guide: Option<Guide>,
    guide_tick: u32,
    guide_kind: Kind,
    teams: Option<Teams>,
    drivers: Vec<Driver>,
    travel: f32,
}

#[derive(Clone, Copy)]
pub enum BurstSource {
    Out,
    Impact(Kind),
    Salvo,
}

pub struct Burst {
    pub origin: Vec3,
    pub age: f32,
    pub scale: f32,
    pub source: BurstSource,
    pub big: bool,
}

impl Burst {
    fn new(eye: Vec3, origin: Vec3, source: BurstSource) -> Self {
        Self {
            origin,
            age: 0.,
            scale: (eye.distance(origin) / 1.8).clamp(0.22, 1.),
            big: !matches!(source, BurstSource::Impact(kind) if !kind.is_grenade()),
            source,
        }
    }
}

impl Training {
    /// Retain the single target for throw comparisons, including lateral travel at 5 m/s.
    pub fn new(specials: &[Kind], moving: bool) -> Self {
        let local = Player::new(1, 0, LANE_ORIGIN, -FRAC_PI_2);
        let mut target = Player::new(2, 1, LANE_TARGET, FRAC_PI_2);
        target.nick = "Кедр".into();
        let mut game = Self::start(
            specials,
            vec![local, target],
            Arena::new(Map::Park),
            Mode::Deathmatch,
        );
        game.travel = if moving { 5. } else { 0. };
        game
    }

    pub fn practice(specials: &[Kind], mut setup: Practice, seed: u64) -> Self {
        setup.map = setup.mode.map_for(setup.map);
        let mut arena = Arena::new(setup.map);
        let mut coach = Coach::new(&arena, setup.difficulty, seed);
        if let Some(level) = &mut arena.outskirts {
            level.side = coach.random.range(0, 3) as u8;
        }
        let count = setup.bots.min(setup.mode.max_bots());
        let team = if setup.team == AUTO_TEAM {
            if Mode::required_by(setup.map).is_some() {
                coach.random.range(0, 1) as u8
            } else {
                0
            }
        } else {
            setup.team.min(1)
        };
        let (at, yaw) = arena.spawn(team, 0);
        let mut players = vec![Player::new(1, team, at, yaw)];
        let mut totals = [0, 0];
        totals[team as usize] = 1;
        for (i, &nick) in BOT_NAMES.iter().take(count).enumerate() {
            // joined() fills the smaller team, preferring Coral on ties.
            let team = u8::from(totals[1] < totals[0]);
            let rank = &mut totals[team as usize];
            let (at, yaw) = arena.spawn(team, *rank);
            *rank += 1;
            let mut bot = Player::new(-1 - i as i32, team, at, yaw);
            bot.nick = nick.into();
            bot.guns = loadout(i);
            players.push(bot);
        }
        let mut game = Self::start(specials, players, arena, setup.mode);
        game.sim = Simulation::new(seed);
        game.teams = Some(Teams { setup, seed, coach });
        game.drivers = (0..count).map(|_| Driver::Bot(Box::default())).collect();
        game
    }

    fn start(specials: &[Kind], mut players: Vec<Player>, arena: Arena, mode: Mode) -> Self {
        let p = &mut players[0];
        p.nick = "Иней".into();
        let kinds = ammo_order(specials);
        for &k in &kinds {
            p.hand.bag[k as usize] = SUPPLY[k as usize];
        }
        let view = View::new(p);
        let map = arena.map;
        Self {
            arena,
            actors: (0..players.len()).map(|_| Actor::default()).collect(),
            players,
            motion: Motion::default(),
            sim: Simulation::default(),
            view,
            focus: 0,
            settings: Settings::default(),
            kinds,
            wheel: Wheel::default(),
            paused: false,
            lobby: false,
            online: None,
            mail: None,
            tick: 0,
            time: mode.duration(),
            rules: Rules::on_map(mode, map),
            ceremony: None,
            end_left: 9.,
            scores: [0; 2],
            hit_left: 0.,
            hurt_left: 0.,
            damage_direction: 0.,
            feed: Vec::new(),
            eliminations: Vec::new(),
            bursts: Vec::new(),
            guide: None,
            guide_tick: 0,
            guide_kind: Kind::Snow,
            teams: None,
            drivers: Vec::new(),
            travel: 0.,
        }
    }

    pub fn restart(&mut self) {
        let mut next = match &self.teams {
            Some(teams) => Self::practice(&self.kinds, teams.setup, teams.seed.wrapping_add(1)),
            None => Self::new(&self.kinds, self.travel != 0.),
        };
        next.players[0].nick = std::mem::take(&mut self.players[0].nick);
        let kit = self
            .rules
            .mega
            .as_ref()
            .and_then(|mega| mega.loot.original.as_ref())
            .unwrap_or(&self.players[0].guns);
        next.players[0].guns = Arsenal::from_guns(kit.equipped()).with_gadget(kit.gadget);
        next.settings = self.settings;
        *self = next;
    }

    pub fn pause(&mut self, paused: bool) {
        self.paused = paused;
        self.cancel_input();
    }

    pub fn is_leader(&self) -> bool {
        self.online
            .as_ref()
            .is_some_and(|link| link.leader == Some(self.players[0].id))
    }

    pub fn cancel_input(&mut self) {
        self.motion.transit.clear_input();
        self.view.cancel_aim();
        self.wheel = Wheel::default();
        self.guide = None;
        self.players[0].hand.wind = 0;
    }

    pub fn arc(&self) -> Option<ArcGuide> {
        ArcGuide::project(self.view.camera, self.guide?, self.players[0].hand.wind)
    }

    pub(crate) fn trace(&mut self) {
        let p = &self.players[0];
        if p.hand.wind < WIND_MIN || !p.guns.throwable() || self.paused || p.hp == 0 {
            self.guide = None;
        } else if self.guide.is_none()
            || self.guide_kind != p.hand.kind
            || self.tick.saturating_sub(self.guide_tick) >= 2
        {
            self.guide_tick = self.tick;
            self.guide_kind = p.hand.kind;
            self.guide = Some(p.thrown_projectile().preview(&self.arena, &self.players));
        }
    }

    fn target_tick(&mut self) {
        let target = &mut self.players[1];
        target.equip(false, None);
        let speed = self.travel * if target.cold > 0. { 0.55 } else { 1. };
        if target.position.z * speed.signum() >= 5. {
            self.travel = -self.travel;
        }
        target.velocity.z = speed.copysign(self.travel);
        target.position.z =
            (f64::from(target.position.z) + f64::from(target.velocity.z) * DT) as f32;
    }

    pub fn motion_for(&self, index: usize) -> Option<&Motion> {
        if index == 0 {
            Some(&self.motion)
        } else {
            self.drivers.get(index - 1).map(Driver::motion)
        }
    }

    pub fn focus(&self) -> usize {
        self.focus
    }

    pub fn viewer(&self) -> &Player {
        &self.players[self.focus]
    }

    /// Only living teammates are valid camera targets. The original cycles in
    /// ascending player ID order, which is the reverse of bot join order.
    pub fn select_ally(&mut self, direction: i32) {
        let local = &self.players[0];
        if local.hp > 0 {
            self.focus = 0;
            return;
        }
        let eligible = |p: &Player| p.hp > 0 && p.team == local.team;
        if direction == 0 && eligible(self.viewer()) {
            return;
        }
        let mut allies = [0; MAX_PLAYERS - 1];
        let mut n = 0;
        for (i, p) in self.players.iter().enumerate().skip(1) {
            if eligible(p) {
                allies[n] = i;
                n += 1;
            }
        }
        allies[..n].sort_unstable_by_key(|&i| self.players[i].id);
        let index = allies[..n]
            .iter()
            .position(|&i| i == self.focus)
            .map_or(0, |i| {
                (i as i32 + direction.signum()).rem_euclid(n as i32) as usize
            });
        self.focus = allies[index];
        if self.focus != 0 {
            self.hurt_left = 0.;
            self.hit_left = 0.;
        }
    }

    fn wait_for_spawn(&mut self, i: usize) {
        let p = &mut self.players[i];
        if p.wait <= 0. {
            return;
        }
        p.wait -= DT;
        if p.wait > 0. {
            return;
        }
        if !self.lobby
            && let Some(assault) = &mut self.rules.assault
            && !assault.respawn(p.team)
        {
            // Retry next tick. Taking a new site can replenish an empty reserve.
            p.wait = 0.001;
            return;
        }
        self.spawn(i);
    }

    fn spawn(&mut self, i: usize) {
        let team = self.players[i].team;
        let (at, yaw) = if self.teams.is_some() {
            if i > 0 {
                match &mut self.drivers[i - 1] {
                    Driver::Human(motion) => *motion = Motion::default(),
                    Driver::Bot(bot) => **bot = Bot::default(),
                }
            }
            let rank = self.players[..i]
                .iter()
                .filter(|other| other.team == team)
                .count();
            if let Some(level) = &self.arena.outskirts {
                level.spawn(&self.arena, team, rank, self.players[i].deaths)
            } else {
                self.arena.spawn(team, rank)
            }
        } else if i == 0 {
            (LANE_ORIGIN, -FRAC_PI_2)
        } else {
            (LANE_TARGET, FRAC_PI_2)
        };
        self.players[i].respawn(at, yaw);
        if i == 0 {
            self.motion = Motion::default();
        }
    }

    /// Keep empty sectors in place, but omit incompatible ammunition entirely.
    pub fn wheel_kinds(&self) -> Vec<Kind> {
        let gun = self.players[0].guns.current();
        self.kinds
            .iter()
            .copied()
            .filter(|&k| gun.is_none_or(|g| g.accepts(k)))
            .collect()
    }

    // The local camera and radial menu still respond during preparation.
    // Movement, equipment timers and firing wait for the first active tick.
    pub(crate) fn local_view(&mut self, look: Vec2) {
        if self.wheel.down {
            self.wheel.held += DT;
        }
        let p = &mut self.players[0];
        if !self.wheel.open() && look != Vec2::ZERO {
            let change = look * self.settings.sensitivity * 0.00085 / self.view.zoom;
            p.yaw = (p.yaw - change.x + PI).rem_euclid(TAU) - PI;
            p.pitch = (p.pitch - change.y).clamp(-1.52, 1.52);
        }
    }

    fn human_tick(&mut self, i: usize, input: Input, staged: bool) {
        let p = &mut self.players[i];
        let previous = p.guns.slot;
        p.equip_slot(input.heal, input.slot, input.reload, input.ammo);
        if i == 0 && previous != p.guns.slot {
            self.wheel = Wheel::default();
        }
        let wheel = i == 0 && self.wheel.open();
        if i == 0 && (wheel || p.guns.firearm().is_none()) {
            self.view.cancel_aim();
        }
        if !staged {
            let motion = if i == 0 {
                &mut self.motion
            } else {
                self.drivers[i - 1].motion_mut()
            };
            let mut movement = input.movement;
            movement.board |= input.assist;
            if wheel {
                motion.transit.clear_input();
                movement.grab_pressed = false;
            }
            self.sim.move_player(p, motion, &self.arena, movement);
        }

        self.sim.effects(p, &self.arena);
        let fire = if wheel { Trigger::Cancel } else { input.fire };
        if p.guns.slot == Slot::Blade {
            if matches!(fire, Trigger::Held | Trigger::Tap) {
                self.sim.strike(&mut self.arena, &mut self.players, i);
            }
        } else {
            self.sim.launch(&self.arena, &mut self.players, i, fire);
        }
    }

    fn bot_tick(&mut self, i: usize) {
        let Some(teams) = &mut self.teams else {
            self.target_tick();
            self.sim.effects(&mut self.players[i], &self.arena);
            return;
        };
        let Driver::Bot(state) = &mut self.drivers[i - 1] else {
            unreachable!("only bots receive AI commands");
        };
        let command = teams.coach.decide(
            state,
            i,
            MatchView {
                players: &self.players,
                arena: &self.arena,
                sim: &self.sim,
                rules: &self.rules,
                tick: self.tick,
            },
        );
        let bot = &mut self.players[i];
        command.equip(bot);
        self.sim
            .move_player(bot, &mut state.motion, &self.arena, command.movement);
        self.sim.effects(bot, &self.arena);
        teams.coach.fire(bot, command.fire, &mut self.sim);
    }

    pub(crate) fn post(&mut self, message: Message) {
        if let Some(mail) = &mut self.mail {
            // Index-based eliminations are reconstructed from stable player
            // IDs in the hit event, in each client's own roster order.
            if matches!(
                message,
                Message::Text(_) | Message::Storm { .. } | Message::Horn
            ) {
                mail.push((None, message));
            }
            return;
        }
        let count = self
            .feed
            .iter()
            .position(|row| row.message == message)
            .map_or(1, |i| self.feed.remove(i).count + 1);
        self.feed.insert(
            0,
            Notice {
                message,
                count,
                age: 0.,
                y: 0.,
            },
        );
        // Two independent lanes in UI/match_events.gd.
        let mut rows = [0; 2];
        self.feed.retain(|row| {
            let lane = usize::from(row.message.major());
            rows[lane] += 1;
            rows[lane] <= [4, 2][lane]
        });
    }

    fn feedback(&mut self, event: Event) {
        self.handle_event(event, true);
    }

    pub(crate) fn show_event(&mut self, event: Event) {
        self.sim.events.push(event);
        self.handle_event(event, false);
    }

    fn handle_event(&mut self, event: Event, authority: bool) {
        let eye = self.view.camera.eye;
        match event {
            Event::TimberDestroyed { owner, team } if authority => {
                if let Some(mega) = &mut self.rules.mega
                    && let Some(p) = self.players.iter().find(|p| p.id == owner)
                {
                    mega.supply.destroyed(p, team);
                }
            }
            Event::Hurt {
                owner,
                target,
                amount,
                lethal,
                fall,
                ..
            } => {
                let Some(victim) = self.players.iter().position(|p| p.id == target) else {
                    return;
                };
                if authority
                    && !self.lobby
                    && let Some(mega) = &mut self.rules.mega
                {
                    mega.supply
                        .hit(&self.players, victim, owner, amount, lethal, self.time);
                }
                let owner = self
                    .players
                    .iter()
                    .position(|p| p.id == owner && p.id != target);
                if owner == Some(0) {
                    self.hit_left = 0.16;
                }
                if victim == 0
                    && let Some(i) = owner
                {
                    let delta = self.players[i].position - self.players[0].position;
                    self.hurt_left = 0.72;
                    self.damage_direction = delta.x.atan2(-delta.z);
                }
                if !lethal {
                    return;
                }
                let p = &mut self.players[victim];
                if self.lobby {
                    if authority {
                        p.wait = 2.;
                    }
                    return;
                }
                if authority {
                    p.deaths += 1;
                    self.rules.eliminated(p, &mut self.scores);
                    if p.wait < 0.
                        && let Some(mega) = &mut self.rules.mega
                    {
                        mega.loot.spill(p);
                    }
                }
                if self.settings.fx {
                    self.bursts
                        .push(Burst::new(eye, p.position, BurstSource::Out));
                }
                if authority && let Some(i) = owner {
                    self.players[i].kills += 1;
                }
                if victim == 0 {
                    self.view.cancel_aim();
                    self.wheel = Wheel::default();
                    self.guide = None;
                }
                if owner == Some(0) {
                    self.eliminations.insert(0, (victim, 0.));
                    self.eliminations.truncate(3);
                }
                self.post(if fall {
                    Message::Fall { victim }
                } else {
                    Message::Elimination { owner, victim }
                });
                if victim == 0 && self.rules.mode == Mode::Mega {
                    self.post(Message::Lives {
                        deaths: self.players[0].deaths,
                    });
                }
            }
            Event::Impact { contact, kind, .. } if self.settings.fx => {
                self.bursts
                    .push(Burst::new(eye, contact.point, BurstSource::Impact(kind)));
            }
            Event::Salvo { center, team } if self.settings.fx => {
                if let Some(mega) = &mut self.rules.mega {
                    mega.fireworks.push(mega::Fireworks {
                        center,
                        team,
                        age: 0.,
                    });
                    self.bursts.extend(
                        mega::supply::OFFSETS
                            .map(|offset| Burst::new(eye, center + offset, BurstSource::Salvo)),
                    );
                }
            }
            Event::Warp(id) | Event::RocketJump(id) if authority => {
                let motion = if id == self.players[0].id {
                    &mut self.motion
                } else if let Some(i) = self.players[1..].iter().position(|p| p.id == id)
                    && let Some(driver) = self.drivers.get_mut(i)
                {
                    driver.motion_mut()
                } else {
                    return;
                };
                if matches!(event, Event::Warp(_)) {
                    motion.on_warp();
                } else {
                    motion.leave_ground();
                }
            }
            _ => {}
        }
    }

    fn advance(&mut self, inputs: &[Input], staged: bool) {
        if self.paused || self.online.is_some() {
            return;
        }
        let input = inputs[0];
        if self.finished() {
            self.end_left -= DT;
            if self.end_left <= 0. {
                self.restart();
            }
            return;
        }
        self.tick += 1;
        self.sim.events.clear();
        if self.players[0].hp > 0 {
            self.local_view(input.look);
        }
        if self.players[0].hp == 0 || self.rules.waiting() {
            self.motion.transit.clear_input();
        }
        if self.rules.waiting() {
            self.advance_round();
            return;
        }
        for (i, input) in inputs.iter().enumerate() {
            if let Some(action) = input.build {
                self.build(i, action, self.players[i].yaw, self.players[i].pitch);
            }
        }
        if let Some(level) = &mut self.arena.outskirts {
            // Front moves before this tick's deployment, movement and damage.
            let previous = level.storm;
            level.storm = Storm::at(self.time);
            let storm = level.storm;
            if storm.phase > 0 && (storm.phase, storm.moving) != (previous.phase, previous.moving) {
                self.post(Message::Storm {
                    moving: storm.moving,
                });
            }
        }
        if !self.lobby {
            self.supply_tick();
        }
        for i in 0..self.players.len() {
            let first = self.sim.events.len();
            if self.players[i].hp == 0 {
                self.wait_for_spawn(i);
            } else if i == 0 || matches!(self.drivers.get(i - 1), Some(Driver::Human(_))) {
                self.human_tick(i, inputs.get(i).copied().unwrap_or_default(), staged);
            } else if !staged {
                self.bot_tick(i);
            }
            // Melee damage is immediate. A victim later in the roster already
            // spends this tick waiting for respawn. Keep events for the audio pass.
            for n in first..self.sim.events.len() {
                self.feedback(self.sim.events[n]);
            }
        }
        let first = self.sim.events.len();
        self.sim.fly(&mut self.arena, &mut self.players);
        for i in first..self.sim.events.len() {
            self.feedback(self.sim.events[i]);
        }
        if !staged && !self.lobby {
            self.advance_rules(inputs);
        }
        self.select_ally(0);
        self.trace();
    }

    pub fn step(&mut self, input: Input) {
        self.advance(std::slice::from_ref(&input), false);
    }

    pub fn update_view(&mut self, dt: f32) {
        if self.paused && self.online.is_none() {
            return;
        }
        if self.ceremony.is_none()
            && let Some(team) = self.winner()
        {
            self.ceremony = Ceremony::new(team, &self.players);
        }
        if let Some(stage) = &mut self.ceremony {
            self.view.camera = stage.advance(dt);
            return;
        }
        self.hit_left = (self.hit_left - dt).max(0.);
        self.hurt_left = (self.hurt_left - dt).max(0.);
        self.feed.retain_mut(|row| {
            row.age += dt;
            row.age < 1.98
        });
        let mut offsets = [0.; 2];
        for row in &mut self.feed {
            let lane = usize::from(row.message.major());
            row.y += (offsets[lane] - row.y) * (1. - (-dt * 19.).exp());
            offsets[lane] += [33., 53.][lane];
        }
        self.eliminations.retain_mut(|(_, age)| {
            *age += dt;
            *age < 2.
        });
        self.bursts.retain_mut(|burst| {
            burst.age += dt;
            burst.age < (if burst.big { 0.68 } else { 0.33 }) * burst.scale.sqrt()
        });
        if let Some(mega) = &mut self.rules.mega {
            mega.fireworks.retain_mut(|fx| {
                fx.age += dt;
                fx.age < 0.52 + 1.15
            });
        }
        let s = self.settings;
        if self.players[0].hp > 0 && !self.wheel.open() && !self.rules.waiting() && !self.finished()
        {
            self.motion
                .transit
                .update_highlight(&self.players[0], &self.arena);
        } else {
            self.motion.transit.clear_input();
        }
        for (i, p) in self.players.iter().enumerate() {
            let pose = self.motion_for(i).map(Into::into).unwrap_or_default();
            self.actors[i].advance(p, pose, dt);
        }
        let motion = if self.focus > 0 && !self.drivers.is_empty() {
            self.drivers[self.focus - 1].motion()
        } else {
            &self.motion
        };
        self.view
            .update(&self.players[self.focus], motion, dt, s.fov, s.bob, s.fx);
        if self.viewer().guns.firearm().is_some() {
            let camera = self.view.camera;
            let end = camera.eye + camera.orientation * Vec3::NEG_Z * 0.94;
            let obstruction = self.arena.ray(camera.eye, end, false).map_or(0., |hit| {
                1. - crate::view::smooth(0.24, 0.94, camera.eye.distance(hit.point))
            });
            self.view.tucked += (obstruction - self.view.tucked) * (1. - (-dt * 13.).exp());
        }
    }

    /// The fixed camera and poses used to compare against the original client.
    /// Hold on ticks 31..78. The same simulation still resolves the throw.
    pub fn staged(frame: u32) -> Self {
        let mut game = Self::new(&[], false);
        for p in &mut game.players {
            p.shield = 0.;
        }
        game.motion.grounded = true;
        for i in 1..=frame {
            let fire = if (31..=78).contains(&i) {
                Trigger::Held
            } else {
                Trigger::Up
            };
            game.advance(
                &[Input {
                    fire,
                    ..Input::default()
                }],
                true,
            );
            game.update_view(DT as f32);
        }
        game
    }
}
