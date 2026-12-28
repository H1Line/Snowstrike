//! Offline throwing lane. The moving target follows the lateral speed used in Tests/throws.gd.
//! This is an isolated slice of the practice arena, without a network or account service.
use crate::{
    DT,
    arena::Arena,
    movement::{Motion, Movement},
    player::{Player, Trigger, WIND_MIN},
    simulation::{Event, Simulation},
    throws::{Ball, Guide, Kind},
    view::{ArcGuide, View},
};
use glam::{Vec2, Vec3, vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const LANE_ORIGIN: Vec3 = vec3(-8., 0.055, 0.);
pub const LANE_TARGET: Vec3 = vec3(6., 0.055, 0.);
const SUPPLY: [u8; 11] = [0, 16, 0, 16, 12, 3, 12, 2, 4, 4, 2];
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

#[derive(Default, Debug, Clone, Copy)]
pub struct Input {
    pub movement: Movement,
    pub fire: Trigger,
    pub heal: bool,
    pub ammo: Option<Kind>,
    pub icicle: Option<bool>,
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
    pub players: [Player; 2],
    pub motion: Motion,
    pub sim: Simulation,
    pub view: View,
    pub settings: Settings,
    pub kinds: Vec<Kind>,
    pub icicle: bool,
    pub wheel: Wheel,
    pub paused: bool,
    pub tick: u32,
    pub time: f64,
    pub end_left: f64,
    pub score: u8,
    pub hit_left: f32,
    pub out_age: f32,
    pub bursts: Vec<Burst>,
    pub guide: Option<Guide>,
    guide_tick: u32,
    guide_kind: Kind,
    respawn: f64,
    travel: f32,
}

pub struct Burst {
    pub origin: Vec3,
    pub age: f32,
    pub scale: f32,
    pub kind: Option<Kind>,
    pub big: bool,
}

impl Burst {
    fn new(eye: Vec3, origin: Vec3, kind: Option<Kind>) -> Self {
        Self {
            origin,
            age: 0.,
            scale: (eye.distance(origin) / 1.8).clamp(0.22, 1.),
            big: kind.is_none_or(Kind::is_grenade),
            kind,
        }
    }
}

impl Training {
    pub fn new(specials: &[Kind], moving: bool) -> Self {
        let mut p = Player::new(1, 0, LANE_ORIGIN, -FRAC_PI_2);
        let mut kinds = vec![Kind::Snow];
        for &k in specials {
            if SPECIAL.contains(&k) && !kinds.contains(&k) && kinds.len() < 6 {
                p.hand.bag[k as usize] = SUPPLY[k as usize];
                kinds.push(k);
            }
        }
        let target = Player::new(2, 1, LANE_TARGET, FRAC_PI_2);
        let view = View::new(&p);
        Self {
            arena: Arena::training(),
            players: [p, target],
            motion: Motion::default(),
            sim: Simulation::default(),
            view,
            settings: Settings::default(),
            kinds,
            icicle: false,
            wheel: Wheel::default(),
            paused: false,
            tick: 0,
            time: 900.,
            end_left: 9.,
            score: 0,
            hit_left: 0.,
            out_age: f32::INFINITY,
            bursts: Vec::new(),
            guide: None,
            guide_tick: 0,
            guide_kind: Kind::Snow,
            respawn: 0.,
            travel: if moving { 5. } else { 0. },
        }
    }

    pub fn restart(&mut self) {
        let settings = self.settings;
        *self = Self::new(&self.kinds, self.travel != 0.);
        self.settings = settings;
    }

    pub fn pause(&mut self, paused: bool) {
        self.paused = paused;
        self.wheel = Wheel::default();
        self.guide = None;
        self.players[0].hand.wind = 0;
    }

    pub fn finished(&self) -> bool {
        self.time <= 0. || self.score >= 25
    }

    pub fn arc(&self) -> Option<ArcGuide> {
        ArcGuide::project(self.view.camera, self.guide?, self.players[0].hand.wind)
    }

    fn trace(&mut self) {
        let p = &self.players[0];
        if p.hand.wind < WIND_MIN || self.icicle || self.paused || p.hp == 0 {
            self.guide = None;
        } else if self.guide.is_none()
            || self.guide_kind != p.hand.kind
            || self.tick - self.guide_tick >= 2
        {
            self.guide_tick = self.tick;
            self.guide_kind = p.hand.kind;
            self.guide = Some(Ball::from_hand(p).preview(&self.arena, &self.players));
        }
    }

    fn target_tick(&mut self) {
        let target = &mut self.players[1];
        if target.hp == 0 {
            self.respawn -= DT;
            if self.respawn <= 0. {
                target.respawn(LANE_TARGET, FRAC_PI_2);
            }
            return;
        }
        target.equip(false, None);
        let speed = self.travel * if target.cold > 0. { 0.55 } else { 1. };
        if target.position.z * speed.signum() >= 5. {
            self.travel = -self.travel;
        }
        target.velocity.z = speed.copysign(self.travel);
        target.position.z =
            (f64::from(target.position.z) + f64::from(target.velocity.z) * DT) as f32;
    }

    fn advance(&mut self, input: Input, staged: bool) {
        if self.paused {
            return;
        }
        if self.finished() {
            self.end_left -= DT;
            if self.end_left <= 0. {
                self.restart();
            }
            return;
        }
        self.tick += 1;
        if !staged {
            self.time = (self.time - DT).max(0.);
            self.target_tick();
        }
        if self.wheel.down {
            self.wheel.held += DT;
        }
        let p = &mut self.players[0];
        if !self.wheel.open() && input.look != Vec2::ZERO {
            let change = input.look * self.settings.sensitivity * 0.00085;
            p.yaw = (p.yaw - change.x + PI).rem_euclid(TAU) - PI;
            p.pitch = (p.pitch - change.y).clamp(-1.52, 1.52);
        }
        p.equip(input.heal, input.ammo);
        if let Some(icicle) = input.icicle
            && icicle != self.icicle
        {
            p.hand.wind = 0;
            p.hand.cooldown = p.hand.cooldown.max(0.23);
            self.icicle = icicle;
            self.wheel = Wheel::default();
        }
        if !staged {
            self.motion.tick(p, &self.arena, input.movement);
        }

        self.sim.begin_tick(&mut self.players);
        let fire = if self.wheel.open() {
            Trigger::Cancel
        } else {
            input.fire
        };
        if self.icicle {
            if matches!(fire, Trigger::Held | Trigger::Tap) {
                self.sim.strike(&self.arena, &mut self.players, 0);
            }
        } else if let Some(ball) = self.players[0].throw_tick(fire) {
            self.sim.balls.push(ball);
        }
        self.sim.fly(&self.arena, &mut self.players);
        for event in &self.sim.events {
            match event {
                Event::Hurt {
                    owner: 1,
                    target: 2,
                    ..
                } => self.hit_left = 0.16,
                Event::Impact { contact, kind, .. } if self.settings.fx => {
                    self.bursts
                        .push(Burst::new(self.view.camera.eye, contact.point, Some(*kind)));
                }
                Event::Warp(1) => self.motion = Motion::default(),
                _ => {}
            }
        }
        if self.players[1].hp == 0 && self.respawn <= 0. {
            self.score += 1;
            self.respawn = 3.;
            self.out_age = 0.;
            if self.settings.fx {
                self.bursts.push(Burst::new(
                    self.view.camera.eye,
                    self.players[1].position,
                    None,
                ));
            }
        }
        self.trace();
    }

    pub fn step(&mut self, input: Input) {
        self.advance(input, false);
    }

    pub fn update_view(&mut self, dt: f32) {
        if self.paused {
            return;
        }
        self.hit_left = (self.hit_left - dt).max(0.);
        self.out_age += dt;
        self.bursts.retain_mut(|burst| {
            burst.age += dt;
            burst.age < (if burst.big { 0.68 } else { 0.33 }) * burst.scale.sqrt()
        });
        let s = self.settings;
        self.view
            .update(&self.players[0], &self.motion, dt, s.fov, s.bob, s.fx);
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
                Input {
                    fire,
                    ..Input::default()
                },
                true,
            );
            game.update_view(DT as f32);
        }
        game
    }
}
