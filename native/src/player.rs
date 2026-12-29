use std::collections::VecDeque;

use glam::Vec3;

use crate::DT;
use crate::throws::{Ball, Kind, MAX_REWIND};
use crate::weapons::Arsenal;

pub const WIND_MIN: u8 = 6;
pub const WIND_MAX: u8 = 48;
pub const HULL_RADIUS: f32 = 0.34;
pub const RECOVERY_TICKS: u16 = 180;
pub const HEAL_TICKS: u16 = 300;
pub const HEAL_CHARGES: u8 = 10;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    #[default]
    Up,
    Held,
    /// Pressed and released between physics ticks (the TAP command).
    Tap,
    Cancel,
}

#[derive(Default, Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Hand {
    pub wind: u8,
    pub cooldown: f64,
    pub kind: Kind,
    pub bag: [u8; 11],
    pub shots: u32,
}

impl Hand {
    pub fn strength(&self) -> f64 {
        f64::from(self.wind.saturating_sub(WIND_MIN)) / f64::from(WIND_MAX - WIND_MIN)
    }

    pub fn draw_amount(&self) -> f32 {
        (f64::from(self.wind.min(WIND_MIN)) / f64::from(WIND_MIN) * 0.76 + self.strength() * 0.24)
            as f32
    }

    pub fn available(&self, kind: Kind) -> bool {
        kind == Kind::Snow || self.bag.get(kind as usize).is_some_and(|&n| n > 0)
    }

    pub fn select(&mut self, kind: Kind) {
        if self.kind != kind && self.available(kind) {
            self.wind = 0;
            self.kind = kind;
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub feet: Vec3,
    pub height: f32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Player {
    pub id: i32,
    pub nick: String,
    pub team: u8,
    pub kills: u16,
    pub deaths: u16,
    pub wait: f64,
    pub outside_ticks: u32,
    pub rescue: f64,
    pub position: Vec3,
    pub velocity: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub duck: bool,
    pub hp: u8,
    pub shield: f64,
    pub cold: f64,
    pub lemon: f64,
    pub lemon_owner: i32,
    lemon_pulse: f64,
    pub heals: u8,
    pub heal_ticks: u16,
    pub recovery_left: u16,
    recovery_fraction: f64,
    pub hand: Hand,
    pub guns: Arsenal,
    pub ping_ms: u32,
    pub(crate) warp_count: u32,
    pub view_age: u8,
    #[serde(skip)]
    history: VecDeque<Pose>,
}

impl Player {
    pub fn new(id: i32, team: u8, position: Vec3, yaw: f32) -> Self {
        Self {
            id,
            nick: String::new(),
            team,
            kills: 0,
            deaths: 0,
            wait: 0.,
            outside_ticks: 0,
            rescue: 0.,
            position,
            yaw,
            pitch: 0.,
            velocity: Vec3::ZERO,
            duck: false,
            hp: 100,
            shield: 1.45,
            cold: 0.,
            lemon: 0.,
            lemon_owner: 0,
            lemon_pulse: 0.,
            heals: HEAL_CHARGES,
            heal_ticks: 0,
            recovery_left: 0,
            recovery_fraction: 0.,
            hand: Hand::default(),
            guns: Arsenal::default(),
            ping_ms: 0,
            warp_count: 0,
            view_age: 0,
            history: VecDeque::with_capacity(MAX_REWIND + 2),
        }
    }

    pub fn respawn(&mut self, position: Vec3, yaw: f32) {
        let mut next = Self::new(self.id, self.team, position, yaw);
        next.nick = std::mem::take(&mut self.nick);
        next.kills = self.kills;
        next.deaths = self.deaths;
        next.hand.kind = self.hand.kind;
        next.hand.bag = self.hand.bag;
        next.hand.shots = self.hand.shots;
        next.guns = self.guns.clone();
        next.guns.respawn();
        next.ping_ms = self.ping_ms;
        next.warp_count = self.warp_count;
        *self = next;
    }

    pub fn pose(&self) -> Pose {
        Pose {
            feet: self.position,
            height: if self.duck { 1.12 } else { 1.8 },
        }
    }

    pub fn eye(&self) -> Vec3 {
        self.position + Vec3::Y * if self.duck { 0.98 } else { 1.57 }
    }

    pub fn direction(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        Vec3::new(-sy * cp, sp, -cy * cp)
    }

    pub fn record_pose(&mut self) {
        if self
            .history
            .back()
            .is_some_and(|p| p.feet.distance_squared(self.position) > 1.)
        {
            self.history.clear();
        }
        if self.history.len() == MAX_REWIND + 2 {
            self.history.pop_front();
        }
        self.history.push_back(self.pose());
    }

    // None is a sight preview, always against the current, stationary capsule.
    pub(crate) fn sweep(&self, age: Option<usize>) -> (Vec3, Pose) {
        if let Some(age) = age
            && !self.history.is_empty()
        {
            let i = (self.history.len() - 1).saturating_sub(age);
            return (self.history[i.saturating_sub(1)].feet, self.history[i]);
        }
        (self.position, self.pose())
    }

    pub(crate) fn warp(&mut self, position: Vec3) {
        self.warp_count = self.warp_count.wrapping_add(1);
        self.position = position;
        self.velocity = Vec3::ZERO;
        self.history.clear();
    }

    pub fn take_damage(&mut self, amount: u8) {
        self.hp = self.hp.saturating_sub(amount);
        if self.hp == 0 {
            self.hand.wind = 0;
            self.recovery_left = 0;
            self.recovery_fraction = 0.;
        }
    }

    pub(crate) fn valid_recovery(&self) -> bool {
        (-0.00001..=1.).contains(&self.recovery_fraction) && self.lemon_pulse.is_finite()
    }

    pub fn begin_recovery(&mut self) -> bool {
        if self.hp == 0 || self.hp >= 100 || self.recovery_left > 0 {
            return false;
        }
        self.recovery_left = RECOVERY_TICKS;
        self.recovery_fraction = 0.;
        true
    }

    // Player.equip runs before movement and the throw, including on the release tick.
    pub fn equip(&mut self, heal: bool, selected: Option<Kind>) {
        self.equip_slot(heal, None, false, selected);
    }

    pub(crate) fn tick_recovery(&mut self, heal: bool) {
        self.heal_ticks = self.heal_ticks.saturating_sub(1);
        if self.recovery_left > 0 {
            if self.recovery_left == 1 || self.hp >= 100 {
                self.hp = 100;
                self.recovery_left = 0;
                self.recovery_fraction = 0.;
            } else {
                let t = f64::from(RECOVERY_TICKS - self.recovery_left);
                let weight = (2. * t + 1.) / (f64::from(RECOVERY_TICKS).powi(2) - t * t);
                self.recovery_fraction +=
                    (100. - f64::from(self.hp) - self.recovery_fraction) * weight;
                let gain = (self.recovery_fraction + 0.000001).floor();
                self.hp += gain as u8;
                self.recovery_fraction -= gain;
                self.recovery_left -= 1;
            }
        }
        if heal && self.heal_ticks == 0 && self.heals > 0 && self.begin_recovery() {
            self.heals -= 1;
            self.heal_ticks = HEAL_TICKS;
        }
    }

    /// Returns the owner of the 3 HP pulse on the original one-second cadence.
    pub fn step_effects(&mut self) -> Option<i32> {
        self.shield = (self.shield - DT).max(0.);
        self.cold = (self.cold - DT).max(0.);
        self.lemon_pulse += self.lemon.min(DT);
        self.lemon = (self.lemon - DT).max(0.);
        let pulse = self.lemon_pulse >= 0.99999;
        if pulse {
            self.lemon_pulse -= 1.;
        }
        if self.lemon == 0. {
            self.lemon_pulse = 0.;
        }
        pulse.then_some(self.lemon_owner)
    }

    pub fn throwable_available(&self) -> bool {
        self.guns.throwable()
            && if self.guns.active_gadget().is_some() {
                self.guns.charges > 0
            } else {
                self.hand.available(self.hand.kind)
            }
    }

    pub fn throw_tick(&mut self, input: Trigger) -> Option<Ball> {
        if input == Trigger::Cancel
            || self.hp == 0
            || self.hand.cooldown > 0.
            || !self.throwable_available()
        {
            self.hand.wind = 0;
            return None;
        }
        if input == Trigger::Held {
            self.hand.wind = (self.hand.wind + 1).min(WIND_MAX);
            return None;
        }
        if self.hand.wind == 0 && input != Trigger::Tap {
            return None;
        }

        let pod = self.guns.active_gadget();
        let ball = self.thrown_projectile();
        self.shield = 0.;
        let hand = &mut self.hand;
        if pod.is_none() && hand.kind != Kind::Snow {
            hand.bag[hand.kind as usize] -= 1;
        }
        hand.cooldown = if let Some(pod) = pod {
            pod.delay()
        } else if hand.kind.is_grenade() {
            0.85
        } else {
            0.27 + f64::from(WIND_MIN.saturating_sub(hand.wind)) * DT
        };
        hand.shots += 1;
        hand.wind = 0;
        Some(ball)
    }

    pub(crate) fn thrown_projectile(&self) -> Ball {
        match self.guns.active_gadget() {
            Some(pod) => Ball::from_gadget(self, pod),
            None => Ball::from_hand(self),
        }
    }
}
