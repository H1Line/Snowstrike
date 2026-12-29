//! The hand sight and all live projectiles use the same integrator.
//! Vector components are f32 like the source meshes. Timers, scalars and roots use f64.

use crate::{
    DT,
    arena::{Arena, Surface},
    player::{HULL_RADIUS, Player},
    simulation::Lock,
    weapons::{Gadget, Gun},
};
use glam::Vec3;

pub const MAX_REWIND: usize = 18;
pub const RADIUS: f64 = 0.11;
pub const LIFETIME: f64 = 3.8;

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Kind {
    #[default]
    Snow = 0,
    Ice = 1,
    Healing = 2,
    Lemon = 3,
    Frost = 4,
    Smoke = 5,
    Bounce = 6,
    Stone = 7,
    Transfer = 8,
    Grenade = 9,
    Frag = 10,
    Shard = 11,
}

impl Kind {
    pub fn is_grenade(self) -> bool {
        matches!(self, Self::Grenade | Self::Smoke | Self::Frag)
    }

    pub fn damage(self, power: u8, hp: u8) -> u8 {
        let factor = match self {
            Self::Snow | Self::Bounce => 1.,
            Self::Ice => 1.22,
            Self::Lemon => 0.68,
            Self::Frost => 0.82,
            Self::Stone => return hp,
            _ => return 0,
        };
        (f64::from(power) * factor).round().max(1.) as u8
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Ballistics {
    pub speed: f32,
    pub gravity: f64,
}

impl Ballistics {
    pub const HAND: Self = Self {
        speed: 190.,
        gravity: 8.,
    };
    pub const GRENADE: Self = Self {
        speed: 25.,
        gravity: 16.,
    };

    pub fn velocity(self, player: &Player) -> Vec3 {
        let mut horizontal = player.velocity;
        horizontal.y = 0.;
        player.direction() * self.speed + (horizontal * 0.2).clamp_length_max(2.)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Collider {
    Terrain(Surface),
    Player { id: i32, head: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Contact {
    pub point: Vec3,
    pub normal: Vec3,
    pub collider: Collider,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guide {
    pub point: Vec3,
    /// Zero for a path that times out in the sky.
    pub normal: Vec3,
}

// First root of |offset + t * delta| = radius. Use the conjugate to avoid
// cancellation near t = 0 on fast shots.
fn entry(offset: Vec3, delta: Vec3, radius: f64) -> f64 {
    let c = f64::from(offset.length_squared()) - radius * radius;
    if c <= 0. {
        return 0.;
    }
    let a = f64::from(delta.length_squared());
    let b = f64::from(offset.dot(delta));
    if a < 1e-10 || b >= 0. || b * b < a * c {
        return f64::INFINITY;
    }
    c / (-b + (b * b - a * c).sqrt())
}

fn player_contact(start: Vec3, end: Vec3, height: f32, extra_radius: f64) -> f64 {
    let bottom = f64::from(HULL_RADIUS);
    let top = f64::from(height) - bottom;
    let radius = bottom + extra_radius;
    let delta = end - start;
    let flat = |v: Vec3| Vec3::new(v.x, 0., v.z);
    let t = entry(flat(start), flat(delta), radius);
    if t > 1. {
        return f64::INFINITY;
    }
    let y = f64::from(start.y) + t * f64::from(delta.y);
    if y >= bottom && y <= top {
        return t;
    }
    let cap = if y < bottom { bottom } else { top };
    entry(start - Vec3::Y * cap as f32, delta, radius)
}

impl Player {
    /// Name tags use a thin ray against the current hull, without the snowball radius.
    pub fn blocks_sight(&self, from: Vec3, to: Vec3) -> bool {
        player_contact(
            from - self.position,
            to - self.position,
            self.pose().height,
            0.,
        ) <= 1.
    }
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Shot {
    pub owner: i32,
    pub team: u8,
    pub kind: Kind,
}

impl Shot {
    /// Terrain uses a ray. Only characters have the additional 11 cm hit radius.
    /// A tie with a wall is won by the wall. A preview never consults pose history.
    pub fn contact(
        self,
        arena: &Arena,
        targets: &[Player],
        from: Vec3,
        to: Vec3,
        age: Option<usize>,
    ) -> Option<Contact> {
        self.trace(arena, targets, from, to, age, None)
    }

    fn trace(
        self,
        arena: &Arena,
        targets: &[Player],
        from: Vec3,
        to: Vec3,
        age: Option<usize>,
        ignore_unit: Option<u64>,
    ) -> Option<Contact> {
        let mut hit = arena
            .ray_ignoring(from, to, self.kind == Kind::Ice, ignore_unit)
            .map(|r| Contact {
                point: r.point,
                normal: r.normal,
                collider: Collider::Terrain(r.surface),
            });
        if self.kind == Kind::Shard {
            return hit;
        }
        let mut fraction = hit.map_or(1.00001, |r| {
            f64::from(from.distance(r.point)) / f64::from(from.distance(to)).max(0.00001)
        });
        let friendly = matches!(self.kind, Kind::Healing | Kind::Transfer | Kind::Bounce);
        let delta = to - from;
        for player in targets {
            if player.hp == 0 || player.id == self.owner || (!friendly && player.team == self.team)
            {
                continue;
            }
            let (prev, pose) = player.sweep(age);
            let start = from - prev;
            let relative = delta + prev - pose.feet;
            let radius = HULL_RADIUS + RADIUS as f32;
            if start.x.abs() > radius + relative.x.abs()
                || start.z.abs() > radius + relative.z.abs()
            {
                continue;
            }
            let t = player_contact(start, to - pose.feet, pose.height, RADIUS);
            if t > 1. || t >= fraction {
                continue;
            }
            let center = from + delta * t as f32;
            let mut axis = prev + (pose.feet - prev) * t as f32;
            let head_base = f64::from(axis.y) + f64::from(pose.height) - 0.44;
            axis.y = center
                .y
                .clamp(axis.y + HULL_RADIUS, axis.y + pose.height - HULL_RADIUS);
            let normal = (center - axis).normalize_or_zero();
            let head = f64::from(center.y) - f64::from(normal.y) * RADIUS >= head_base;
            hit = Some(Contact {
                point: center,
                normal,
                collider: Collider::Player {
                    id: player.id,
                    head,
                },
            });
            fraction = t;
        }
        hit
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Launcher {
    Hand,
    Gun(Gun),
    Gadget(Gadget),
    Turret(u64),
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Ball {
    pub shot: Shot,
    pub launcher: Launcher,
    pub position: Vec3,
    pub velocity: Vec3,
    pub gravity: f64,
    pub power: u8,
    pub remaining: f64,
    pub rewind: u8,
    pub rebounds: u8,
    pub(crate) lock: Option<Lock>,
}

#[derive(Debug, PartialEq)]
pub enum Flight {
    Flying,
    Impact(Contact),
    Expired,
}

impl Ball {
    pub(crate) fn from_gadget(p: &Player, gadget: Gadget) -> Self {
        let physics = gadget.ballistics();
        let pod = gadget.is_pod();
        Self {
            shot: Shot {
                owner: p.id,
                team: p.team,
                kind: Kind::Snow,
            },
            launcher: Launcher::Gadget(gadget),
            position: p.eye(),
            velocity: if pod {
                physics.velocity(p)
            } else {
                p.direction() * physics.speed
            },
            gravity: physics.gravity,
            power: if pod { 0 } else { 100 },
            remaining: LIFETIME,
            rewind: if pod {
                0
            } else {
                Self::rewind(p, MAX_REWIND as u8)
            },
            rebounds: 0,
            lock: None,
        }
    }

    fn rewind(p: &Player, limit: u8) -> u8 {
        if p.view_age > 0 {
            p.view_age.min(limit)
        } else {
            (f64::from(p.ping_ms) * 0.03).round().min(5.) as u8
        }
    }

    pub(crate) fn from_gun(p: &Player, gun: Gun, velocity: Vec3) -> Self {
        let stats = gun.stats();
        Self {
            shot: Shot {
                owner: p.id,
                team: p.team,
                kind: p.kind(),
            },
            launcher: Launcher::Gun(gun),
            position: p.eye(),
            velocity,
            gravity: stats.ballistics.gravity,
            power: stats.power,
            remaining: LIFETIME,
            rewind: if gun == Gun::Guided {
                0
            } else {
                Self::rewind(p, MAX_REWIND as u8)
            },
            rebounds: if p.kind() == Kind::Bounce { 4 } else { 0 },
            lock: None,
        }
    }

    pub fn from_hand(p: &Player) -> Self {
        let params = if p.hand.kind.is_grenade() {
            Ballistics::GRENADE
        } else {
            Ballistics::HAND
        };
        Self::with_ballistics(p, params)
    }

    pub fn with_ballistics(p: &Player, params: Ballistics) -> Self {
        let kind = p.hand.kind;
        Self {
            shot: Shot {
                owner: p.id,
                team: p.team,
                kind,
            },
            launcher: Launcher::Hand,
            position: p.eye(),
            velocity: params.velocity(p),
            gravity: params.gravity,
            power: 18
                + if kind == Kind::Healing {
                    0
                } else {
                    (p.hand.strength() * 18.).round() as u8
                },
            remaining: LIFETIME,
            rewind: Self::rewind(p, 9),
            rebounds: if kind == Kind::Bounce { 4 } else { 0 },
            lock: None,
        }
    }

    fn fly(&mut self, arena: &Arena, targets: &[Player], age: Option<usize>) -> Option<Contact> {
        self.remaining -= DT;
        if self.shot.kind == Kind::Shard && self.remaining < LIFETIME - 0.58 {
            self.velocity.x = 0.;
            self.velocity.z = 0.;
        }
        let end = self.position + self.velocity * DT as f32
            - Vec3::Y * (0.5 * self.gravity * DT * DT) as f32;
        let (targets, ignore) = match self.launcher {
            Launcher::Gadget(g) if g.is_pod() => (&[][..], None),
            Launcher::Turret(id) => (targets, Some(id)),
            _ => (targets, None),
        };
        let hit = self
            .shot
            .trace(arena, targets, self.position, end, age, ignore);
        if self.launcher == Launcher::Gun(Gun::Avalanche)
            && let Some(Contact {
                collider: Collider::Player { .. },
                point,
                ..
            }) = hit
        {
            // Count only the travelled part of the final tick, up to 4.33 m long.
            let elapsed = (LIFETIME - self.remaining - DT).max(0.);
            let speed = Gun::Avalanche.stats().ballistics.speed;
            let distance = elapsed * f64::from(speed) + f64::from(self.position.distance(point));
            self.power = Gun::Avalanche.power_at(distance);
        }
        self.position = end;
        self.velocity.y = (f64::from(self.velocity.y) - self.gravity * DT) as f32;
        hit
    }

    /// Trace a copy, including the final fractional contact, without firing.
    pub fn preview(mut self, arena: &Arena, targets: &[Player]) -> Guide {
        while self.remaining > DT {
            if let Some(hit) = self.fly(arena, targets, None) {
                return Guide {
                    point: hit.point,
                    normal: hit.normal,
                };
            }
        }
        Guide {
            point: self.position,
            normal: Vec3::ZERO,
        }
    }

    pub fn step(&mut self, arena: &Arena, targets: &[Player]) -> Flight {
        if self.remaining <= DT {
            return Flight::Expired;
        }
        // Only the first live tick catches up. Sweep each missed pose separately.
        for age in (0..=std::mem::take(&mut self.rewind)).rev() {
            if let Some(hit) = self.fly(arena, targets, Some(usize::from(age))) {
                return Flight::Impact(hit);
            }
        }
        Flight::Flying
    }
}
