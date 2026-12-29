//! Quick slots and magazine weapons. Item IDs match Inventory/*.tres.
use crate::{
    DT,
    player::{Player, Trigger},
    random::Random,
    throws::{Ball, Ballistics, Kind},
};
use glam::{Quat, Vec3, vec3};

/// Physical keys stay put when the other gun slot is empty.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Slot {
    #[default]
    Hands = 1,
    Primary,
    Secondary,
    Blade,
    Gadget,
}

impl Slot {
    pub const ORDER: [Self; 5] = [
        Self::Hands,
        Self::Primary,
        Self::Secondary,
        Self::Blade,
        Self::Gadget,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Gadget {
    Rocket = 10,
    Turret,
    Fort,
}

impl Gadget {
    pub const ALL: [Self; 3] = [Self::Rocket, Self::Turret, Self::Fort];

    pub fn title(self) -> &'static str {
        match self {
            Self::Rocket => "Ракетница",
            Self::Turret => "Турель",
            Self::Fort => "Снежная крепость",
        }
    }

    pub fn charges(self) -> u8 {
        if self == Self::Turret { 2 } else { 3 }
    }

    pub fn is_pod(self) -> bool {
        self != Self::Rocket
    }

    pub fn delay(self) -> f64 {
        if self.is_pod() { 0.95 } else { 0.78 }
    }

    pub fn ballistics(self) -> Ballistics {
        if self.is_pod() {
            Ballistics {
                speed: 15.,
                gravity: 19.,
            }
        } else {
            Ballistics {
                speed: 225.,
                gravity: 0.,
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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
    Guided = 9,
}

/// Aimed items use the same two-handed pose. Only regular guns have magazines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Firearm {
    Gun(Gun),
    Rocket,
}

impl From<Gun> for Firearm {
    fn from(gun: Gun) -> Self {
        Self::Gun(gun)
    }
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
            Self::Guided => "Самонаводчик",
        }
    }

    pub const ALL: [Gun; 9] = [
        Self::Frost,
        Self::Blizzard,
        Self::Flurry,
        Self::Avalanche,
        Self::Icicle,
        Self::Snowstorm,
        Self::Lobber,
        Self::Polar,
        Self::Guided,
    ];

    pub fn slot(self) -> Slot {
        match self {
            Self::Frost | Self::Flurry | Self::Guided => Slot::Secondary,
            _ => Slot::Primary,
        }
    }

    pub fn accepts(self, kind: Kind) -> bool {
        matches!(
            kind,
            Kind::Snow | Kind::Ice | Kind::Lemon | Kind::Frost | Kind::Bounce
        ) || (self == Self::Guided && kind == Kind::Stone)
    }

    pub fn reload_time(self) -> f64 {
        0.72 + f64::from(self.stats().capacity) * 0.019
    }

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
            Self::Guided => (0.56, 22, 24., 0., 1, 0., 6),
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

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Arsenal {
    pub primary: Option<Gun>,
    pub backup: Option<Gun>,
    pub gadget: Option<Gadget>,
    pub charges: u8,
    rocket_held: bool,
    pub slot: Slot,
    pub refill: f64,
    stock: [u8; 10],
    // The hand, regular magazines and guided pistol remember separate choices.
    kind: Kind,
    pending: Kind,
    regular: Kind,
    guided: Kind,
}

impl Arsenal {
    pub(crate) fn valid(&self) -> bool {
        self.primary.is_none_or(|g| g.slot() == Slot::Primary)
            && self.backup.is_none_or(|g| g.slot() == Slot::Secondary)
            && self.has(self.slot)
            && self.charges <= self.gadget.map_or(0, Gadget::charges)
            && self.refill.is_finite()
            && self.equipped().all(|g| self.stock(g) <= g.stats().capacity)
            && [self.kind, self.pending, self.regular, self.guided]
                .iter()
                .all(|&k| Gun::Guided.accepts(k))
    }

    pub fn new(primary: Gun, backup: Gun) -> Self {
        Self::from_guns([primary, backup])
    }

    pub fn from_guns(guns: impl IntoIterator<Item = Gun>) -> Self {
        let mut result = Self::default();
        for gun in guns {
            let slot = if gun.slot() == Slot::Primary {
                &mut result.primary
            } else {
                &mut result.backup
            };
            if slot.is_none() {
                *slot = Some(gun);
                result.stock[gun as usize] = gun.stats().capacity;
            }
        }
        result
    }

    pub fn equipped(&self) -> impl Iterator<Item = Gun> {
        [self.primary, self.backup].into_iter().flatten()
    }

    pub fn with_gadget(mut self, gadget: Option<Gadget>) -> Self {
        self.gadget = gadget;
        self.charges = gadget.map_or(0, Gadget::charges);
        self
    }

    pub fn active_gadget(&self) -> Option<Gadget> {
        self.gadget.filter(|_| self.slot == Slot::Gadget)
    }

    pub fn throwable(&self) -> bool {
        self.slot == Slot::Hands || self.active_gadget().is_some_and(Gadget::is_pod)
    }

    pub fn firearm(&self) -> Option<Firearm> {
        if self.active_gadget() == Some(Gadget::Rocket) {
            Some(Firearm::Rocket)
        } else {
            self.current().map(Firearm::Gun)
        }
    }

    pub(crate) fn respawn(&mut self) {
        self.rocket_held = false;
        self.refill = 0.;
    }

    pub fn at(&self, slot: Slot) -> Option<Gun> {
        match slot {
            Slot::Primary => self.primary,
            Slot::Secondary => self.backup,
            Slot::Hands | Slot::Blade | Slot::Gadget => None,
        }
    }

    pub fn has(&self, slot: Slot) -> bool {
        match slot {
            Slot::Hands | Slot::Blade => true,
            Slot::Gadget => self.gadget.is_some(),
            _ => self.at(slot).is_some(),
        }
    }

    pub fn current(&self) -> Option<Gun> {
        self.at(self.slot)
    }

    pub fn stock(&self, gun: Gun) -> u8 {
        self.stock[gun as usize]
    }

    fn remember(&mut self, kind: Kind) {
        if Gun::Frost.accepts(kind) {
            self.regular = kind;
            self.guided = kind;
        } else if kind == Kind::Stone {
            self.guided = kind;
        }
    }
}

impl Player {
    pub fn kind(&self) -> Kind {
        match self.guns.slot {
            Slot::Hands => self.hand.kind,
            Slot::Blade | Slot::Gadget => Kind::Snow,
            _ => self.guns.kind,
        }
    }

    pub fn rounds(&self, gun: Gun) -> u8 {
        let stock = self.guns.stock(gun);
        if self.guns.kind == Kind::Snow {
            stock
        } else {
            stock.min(self.hand.bag[self.guns.kind as usize])
        }
    }

    fn switch_to(&mut self, slot: Slot) {
        let guns = &mut self.guns;
        if slot == guns.slot || !guns.has(slot) {
            return;
        }
        guns.slot = slot;
        self.ready_slot();
    }

    pub(crate) fn receive_gun(&mut self, gun: Gun, rounds: u8) {
        if gun.slot() == Slot::Primary {
            self.guns.primary = Some(gun);
        } else {
            self.guns.backup = Some(gun);
        }
        self.guns.stock[gun as usize] = rounds;
        // A swap can change the active gun without changing the slot number.
        if self.guns.slot == gun.slot() {
            self.ready_slot();
        }
    }

    fn ready_slot(&mut self) {
        let guns = &mut self.guns;
        guns.refill = 0.;
        guns.rocket_held = false;
        self.hand.wind = 0;
        self.hand.cooldown = self.hand.cooldown.max(0.23);
        guns.kind = if guns.current() == Some(Gun::Guided) && self.hand.available(guns.guided) {
            guns.guided
        } else if self.hand.available(guns.regular) {
            guns.regular
        } else {
            Kind::Snow
        };
        guns.pending = guns.kind;
    }

    /// One authoritative equipment update, before movement and firing.
    pub fn equip_slot(
        &mut self,
        heal: bool,
        slot: Option<Slot>,
        reload: bool,
        selected: Option<Kind>,
    ) {
        if self.hp == 0 {
            return;
        }
        self.tick_recovery(heal);
        self.hand.cooldown = (self.hand.cooldown - DT).max(0.);
        if let Some(slot) = slot {
            self.switch_to(slot);
        }
        let selected = selected.filter(|&k| self.hand.available(k));
        if self.guns.slot == Slot::Hands {
            if let Some(kind) = selected {
                self.hand.select(kind);
                self.guns.remember(kind);
            } else if !self.hand.available(self.hand.kind) {
                // Running out of grenades leaves the last magazine choice intact.
                self.hand.select(Kind::Snow);
            }
            return;
        }
        let Some(gun) = self.guns.current() else {
            return;
        };
        let selected = selected.filter(|&k| gun.accepts(k));
        let guns = &mut self.guns;
        if guns.refill > 0. {
            if let Some(kind) = selected {
                guns.pending = kind;
            }
            guns.refill = (guns.refill - DT).max(0.);
            if guns.refill == 0. {
                guns.kind = guns.pending;
                guns.remember(guns.kind);
                guns.stock[gun as usize] = gun.stats().capacity;
            }
            return;
        }
        let stock = guns.stock(gun);
        let exhausted = !self.hand.available(guns.kind);
        if !reload && selected.is_none() && stock > 0 && !exhausted {
            return;
        }
        let requested = selected.unwrap_or(if exhausted { Kind::Snow } else { guns.kind });
        let mut full = gun.stats().capacity;
        if requested != Kind::Snow {
            full = full.min(self.hand.bag[requested as usize]);
        }
        if requested != guns.kind || stock < full {
            guns.pending = requested;
            guns.refill = gun.reload_time();
        }
    }

    pub(crate) fn fire(&mut self, trigger: Trigger, random: &mut Random, balls: &mut Vec<Ball>) {
        if let Some(gadget) = self.guns.active_gadget() {
            if gadget.is_pod() {
                balls.extend(self.throw_tick(trigger));
                return;
            }
            // A rocket uses the rising edge, including a complete click between ticks.
            let held = std::mem::replace(&mut self.guns.rocket_held, trigger == Trigger::Held);
            if self.hp > 0
                && self.hand.cooldown <= 0.
                && self.guns.charges > 0
                && (trigger == Trigger::Tap || (trigger == Trigger::Held && !held))
            {
                self.guns.charges -= 1;
                self.hand.shots += 1;
                self.hand.cooldown = gadget.delay();
                self.shield = 0.;
                balls.push(Ball::from_gadget(self, gadget));
            }
            return;
        }
        let Some(gun) = self.guns.current() else {
            if self.guns.slot == Slot::Hands {
                balls.extend(self.throw_tick(trigger));
            }
            return;
        };
        if self.hp == 0
            || !matches!(trigger, Trigger::Held | Trigger::Tap)
            || self.hand.cooldown > 0.
            || self.guns.refill > 0.
            || !gun.accepts(self.kind())
            || self.rounds(gun) == 0
        {
            return;
        }
        let stats = gun.stats();
        self.guns.stock[gun as usize] -= 1;
        let kind = self.kind();
        if kind != Kind::Snow {
            self.hand.bag[kind as usize] -= 1;
        }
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
