//! Magazine weapons used by the training bots. IDs and stats match Inventory/*.tres.
use crate::{
    DT,
    player::{Player, Trigger},
    random::Random,
    throws::{Ball, Ballistics},
};
use glam::{Quat, Vec3, vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Gun {
    Frost = 0,
    Blizzard = 1,
    Flurry = 2,
    Avalanche = 3,
    Icicle = 4,
    Snowstorm = 5,
    Lobber = 6,
    Polar = 8,
}

#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub delay: f64,
    pub power: u8,
    pub ballistics: Ballistics,
    pub pellets: u8,
    pub scatter: f32,
    pub capacity: u8,
}

impl Gun {
    pub fn title(self) -> &'static str {
        match self {
            Self::Frost => "Frost",
            Self::Blizzard => "Blizzard",
            Self::Flurry => "Flurry",
            Self::Avalanche => "Avalanche",
            Self::Icicle => "Icicle",
            Self::Snowstorm => "Snowstorm",
            Self::Lobber => "Snow Lobber",
            Self::Polar => "Polar",
        }
    }

    pub const ALL: [Gun; 8] = [
        Self::Frost,
        Self::Blizzard,
        Self::Flurry,
        Self::Avalanche,
        Self::Icicle,
        Self::Snowstorm,
        Self::Lobber,
        Self::Polar,
    ];

    pub fn stats(self) -> Stats {
        let (delay, power, speed, gravity, pellets, scatter, capacity) = match self {
            Self::Frost => (0.23, 16, 270., 8., 1, 0., 20),
            Self::Blizzard => (0.13, 11, 360., 8., 1, 0.012, 28),
            Self::Flurry => (0.08, 8, 240., 9., 1, 0.044, 42),
            Self::Avalanche => (0.59, 8, 260., 10., 7, 0.075, 9),
            Self::Icicle => (0.58, 37, 480., 3., 1, 0., 8),
            Self::Snowstorm => (0.11, 9, 310., 9., 1, 0.026, 55),
            Self::Lobber => (0.72, 44, 180., 16., 1, 0., 7),
            Self::Polar => (1.05, 58, 650., 1.8, 1, 0., 4),
        };
        Stats {
            delay,
            power,
            ballistics: Ballistics { speed, gravity },
            pellets,
            scatter,
            capacity,
        }
    }

    pub fn power_at(self, distance: f64) -> u8 {
        let power = f64::from(self.stats().power);
        if self != Self::Avalanche {
            return power as u8;
        }
        let t = ((distance - 4.) / 5.).clamp(0., 1.);
        (11. + (power - 11.) * t * t * (3. - 2. * t)).round() as u8
    }
}

#[derive(Debug, Clone, Default)]
pub struct Arsenal {
    pub primary: Option<Gun>,
    pub backup: Option<Gun>,
    pub current: Option<Gun>,
    pub refill: f64,
    stock: [u8; 9],
}

impl Arsenal {
    pub fn new(primary: Gun, backup: Gun) -> Self {
        let mut stock = [0; 9];
        for gun in [primary, backup] {
            stock[gun as usize] = gun.stats().capacity;
        }
        Self {
            primary: Some(primary),
            backup: Some(backup),
            stock,
            ..Default::default()
        }
    }

    pub fn stock(&self, gun: Gun) -> u8 {
        self.stock[gun as usize]
    }
}

impl Player {
    /// Equip after ticking the common cooldown, before movement and firing.
    pub(crate) fn equip_gun(&mut self, next: Option<Gun>, reload: bool) {
        let guns = &mut self.guns;
        if guns.current != next && (next == guns.primary || next == guns.backup) {
            guns.current = next;
            guns.refill = 0.;
            self.hand.wind = 0;
            self.hand.cooldown = self.hand.cooldown.max(0.23);
        }
        let Some(gun) = guns.current else { return };
        let capacity = gun.stats().capacity;
        let stock = &mut guns.stock[gun as usize];
        if guns.refill > 0. {
            guns.refill = (guns.refill - DT).max(0.);
            if guns.refill == 0. {
                *stock = capacity;
            }
        } else if *stock == 0 || (reload && *stock < capacity) {
            guns.refill = 0.72 + f64::from(capacity) * 0.019;
        }
    }

    pub(crate) fn fire(&mut self, trigger: Trigger, random: &mut Random, balls: &mut Vec<Ball>) {
        let Some(gun) = self.guns.current else {
            balls.extend(self.throw_tick(trigger));
            return;
        };
        if self.hp == 0
            || !matches!(trigger, Trigger::Held | Trigger::Tap)
            || self.hand.cooldown > 0.
            || self.guns.refill > 0.
            || self.guns.stock(gun) == 0
        {
            return;
        }
        let stats = gun.stats();
        self.guns.stock[gun as usize] -= 1;
        self.hand.cooldown = stats.delay;
        self.shield = 0.;
        self.hand.shots += 1;
        let basis = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.pitch);
        for n in 0..stats.pellets {
            let mut dir = Vec3::NEG_Z;
            if stats.pellets > 1 {
                if n > 0 {
                    let angle =
                        std::f32::consts::TAU * f32::from(n - 1) / f32::from(stats.pellets - 1);
                    dir += Vec3::X.rotate_z(angle) * stats.scatter;
                }
            } else if stats.scatter > 0. {
                dir += vec3(random.signed(1.), random.signed(1.), 0.) * stats.scatter;
            }
            let velocity = basis * dir.normalize() * stats.ballistics.speed;
            balls.push(Ball::from_gun(self, gun, velocity));
        }
    }
}
