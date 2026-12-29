//! Outskirts orders and salvos (Maps/supply.gd). Only the match clock advances them.
#[cfg(test)]
mod tests;
use crate::{
    arena::{Arena, Surface, outskirts::Outskirts},
    player::{HEAL_CHARGES, Player},
    random::Random,
    simulation::{Event, Simulation},
};
use glam::{Vec2, Vec3, vec3};
use std::{collections::BTreeMap, f32::consts::FRAC_PI_2};

pub const START: u16 = 20;
pub const PRICE: u16 = 100;
pub const HEAL_PRICE: u16 = 20;
pub const HEAL_LIMIT: u8 = 3;
pub const DRONES: usize = 2;
pub const COOLDOWN: f64 = 30.;
pub const FUSE: f64 = 3.2;
pub const RADIUS: f32 = 8.;
pub const OFFSETS: [Vec3; 5] = [
    Vec3::ZERO,
    vec3(3., 0., 2.),
    vec3(-3., 0., -2.),
    vec3(-2., 0., 3.),
    vec3(2., 0., -3.),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Stage {
    Flight,
    Box,
    Bag,
    Ready,
    Spent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Product {
    Salvo,
    Healing,
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Package {
    pub id: u32,
    pub owner: i32,
    pub team: u8,
    pub product: Product,
    pub stage: Stage,
    pub position: Vec3,
    pub origin: Vec3,
    pub duration: f64,
    pub time: f64,
    pub charges: u8,
}

impl Package {
    pub fn near(&self, map: &Arena, p: &Player) -> bool {
        matches!(self.stage, Stage::Box | Stage::Ready)
            && p.position.distance(self.position) <= 3.4
            && map
                .ray(p.eye(), self.position + 0.65 * Vec3::Y, false)
                .is_none()
    }
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Salvo {
    pub owner: i32,
    pub team: u8,
    pub start: Vec3,
    pub aim: Vec3,
    pub time: f64,
}

impl Salvo {
    fn explode(self, map: &mut Arena, players: &mut [Player], sim: &mut Simulation) {
        // A new roof or a collapsed platform can move the impact after launch.
        let center = Outskirts::surface(map, self.aim);
        sim.events.push(Event::Salvo {
            center,
            team: self.team,
        });
        for p in players {
            if p.hp == 0 || p.team == self.team || p.shield > 0. {
                continue;
            }
            let distance = p.position.distance(center);
            if distance <= RADIUS && map.ray(center + Vec3::Y * 0.4, p.eye(), false).is_none() {
                sim.hurt(p, (115. - distance * 12.).round() as u8, self.owner, false);
            }
        }
        if let Some(level) = &map.outskirts {
            let nearby: Vec<_> = level
                .timber
                .pieces()
                .iter()
                .map(|p| p.key)
                .filter(|key| key.location().distance(center) < 6.)
                .collect();
            for key in nearby {
                sim.damage_timber(map, key, 75, self.owner);
            }
        }
    }
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub enum Request {
    Buy,
    BuyHeal(u8),
    Unpack,
    Place(f32),
    Fire(Vec2),
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub enum Delivery {
    Flying,
    Arrived,
    Received,
    Installed,
    TeamFull,
    NoSite,
    Covered,
}

impl Delivery {
    pub fn text(self) -> &'static str {
        match self {
            Self::Flying => "Дрон вылетел",
            Self::Arrived => "Груз доставлен",
            Self::Received => "Салют получен",
            Self::Installed => "Салют установлен",
            Self::TeamFull => "У команды уже две установки",
            Self::NoSite => "Нужна ровная площадка под открытым небом",
            Self::Covered => "Над установкой препятствие",
        }
    }
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Supply {
    pub orders: Vec<Package>,
    pub shots: Vec<Salvo>,
    #[serde(skip)]
    sequence: u32,
    wallet: BTreeMap<i32, u16>,
    #[serde(skip)]
    salvage: BTreeMap<i32, u8>,
    #[serde(skip)]
    assists: BTreeMap<(i32, i32), (u16, f64)>,
    #[serde(skip)]
    requests: BTreeMap<i32, [f64; 5]>,
}

impl Supply {
    pub fn balance(&self, id: i32) -> u16 {
        self.wallet.get(&id).copied().unwrap_or(START)
    }

    fn funds(&mut self, id: i32) -> &mut u16 {
        self.wallet.entry(id).or_insert(START)
    }

    pub fn destroyed(&mut self, attacker: &Player, team: u8) {
        if attacker.team == team {
            return;
        }
        let count = self.salvage.entry(attacker.id).or_default();
        if *count < 6 {
            *count += 1;
            *self.funds(attacker.id) += 5;
        }
    }

    pub(in crate::training) fn hit(
        &mut self,
        players: &[Player],
        victim: usize,
        source: i32,
        amount: u8,
        lethal: bool,
        now: f64,
    ) {
        let p = &players[victim];
        if players.iter().any(|a| a.id == source && a.team != p.team) {
            let (total, until) = self.assists.entry((p.id, source)).or_default();
            if *until < now {
                *total = 0;
            }
            *total += u16::from(amount);
            *until = now + 10.;
            if lethal {
                *self.funds(source) += 40;
            }
        }
        if lethal {
            self.assists.retain(|&(target, id), &mut (total, until)| {
                if target != p.id {
                    return true;
                }
                if id != source && total >= 25 && until >= now && players.iter().any(|a| a.id == id)
                {
                    *self.wallet.entry(id).or_insert(START) += 15;
                }
                false
            });
        }
    }

    pub fn launcher(&self, id: i32) -> Option<&Package> {
        self.orders
            .iter()
            .find(|o| o.owner == id && o.product == Product::Salvo)
    }

    pub fn active(&self, team: u8) -> usize {
        self.orders
            .iter()
            .filter(|o| o.team == team && o.stage == Stage::Ready)
            .count()
    }

    // The launcher takes priority on a tie, then healing orders in purchase order.
    pub fn packages(&self, id: i32) -> impl Iterator<Item = &Package> {
        self.launcher(id)
            .filter(|o| matches!(o.stage, Stage::Box | Stage::Flight))
            .into_iter()
            .chain(
                self.orders
                    .iter()
                    .filter(move |o| o.owner == id && o.product == Product::Healing),
            )
    }

    pub fn flights(&self, id: i32) -> impl Iterator<Item = &Package> {
        self.packages(id).filter(|o| o.stage == Stage::Flight)
    }

    pub fn closest_box(&self, p: &Player) -> Option<&Package> {
        self.packages(p.id)
            .filter(|o| o.stage == Stage::Box)
            .min_by(|a, b| {
                let d = |o: &Package| o.position.distance_squared(p.position);
                d(a).total_cmp(&d(b))
            })
    }

    pub fn heal_limit(&self, p: &Player) -> u8 {
        self.orders
            .iter()
            .filter(|o| o.owner == p.id && o.product == Product::Healing)
            .fold(HEAL_CHARGES.saturating_sub(p.heals), |space, o| {
                space.saturating_sub(o.charges)
            })
            .min(HEAL_LIMIT)
    }

    /// The base and all four corners must be on permanent, level ground under open sky.
    pub fn site(&self, map: &Arena, p: &Player, yaw: f32) -> Option<Vec3> {
        let at = p.position + Vec3::NEG_Z.rotate_y(yaw) * 2.65;
        if !at.is_finite() || at.x.abs().max(at.z.abs()) > 208. {
            return None;
        }
        let point = map.ray(at + Vec3::Y * 0.8, at - Vec3::Y * 2., false)?.point;
        if map.ray(p.eye(), point + Vec3::Y * 0.6, false).is_some() {
            return None;
        }
        for (x, z) in [
            (0., 0.),
            (0.66, 0.66),
            (-0.66, -0.66),
            (0.66, -0.66),
            (-0.66, 0.66),
        ] {
            let pos = point + vec3(x, 0., z);
            let hit = map.ray(pos + 90. * Vec3::Y, pos - 0.12 * Vec3::Y, false)?;
            if (hit.point.y - point.y).abs() > 0.1
                || hit.normal.y < 0.96
                || matches!(hit.surface, Surface::Placed(_) | Surface::Timber(_))
            {
                return None;
            }
        }
        if map
            .transit
            .pads
            .iter()
            .any(|pad| point.distance(pad.origin) < 3.)
            || self.orders.iter().any(|o| {
                matches!(o.stage, Stage::Box | Stage::Ready)
                    && o.product == Product::Salvo
                    && point.distance(o.position) < 2.2
            })
        {
            return None;
        }
        Some(point)
    }

    fn buy(&mut self, p: &Player, count: Option<u8>, now: f64, rng: &mut Random) -> bool {
        if self.flights(p.id).count() >= DRONES {
            return false;
        }
        let (product, charges, cost) = if let Some(count) = count {
            if count == 0 || count > self.heal_limit(p) {
                return false;
            }
            (Product::Healing, count, HEAL_PRICE * u16::from(count))
        } else {
            if self.launcher(p.id).is_some() || self.active(p.team) >= 2 {
                return false;
            }
            (Product::Salvo, 2, PRICE)
        };
        if self.balance(p.id) < cost {
            return false;
        }
        *self.funds(p.id) -= cost;
        let duration = f64::from(rng.range(15, 35));
        let angle = (p.position.x.atan2(p.position.z) / FRAC_PI_2).round() * FRAC_PI_2;
        self.sequence += 1;
        self.orders.push(Package {
            id: self.sequence,
            owner: p.id,
            team: p.team,
            product,
            stage: Stage::Flight,
            position: p.position,
            origin: vec3(0., 48., 235.).rotate_y(angle),
            duration,
            time: now + duration,
            charges,
        });
        true
    }

    pub(super) fn request(
        &mut self,
        map: &Arena,
        p: &mut Player,
        request: Request,
        now: f64,
        rng: &mut Random,
    ) -> (bool, Option<Delivery>) {
        use Request::*;
        let key = match request {
            Place(yaw) if !yaw.is_finite() => return (false, None),
            Fire(aim) if !aim.is_finite() => return (false, None),
            Buy => 0,
            Unpack => 1,
            Place(_) => 2,
            Fire(_) => 3,
            BuyHeal(_) => 4,
        };
        let next = &mut self.requests.entry(p.id).or_default()[key];
        if now < *next {
            return (false, None);
        }
        *next = now + 0.12;
        let launcher = self
            .orders
            .iter()
            .position(|o| o.owner == p.id && o.product == Product::Salvo);
        match request {
            Buy | BuyHeal(_) => {
                let quantity = if let BuyHeal(n) = request {
                    Some(n)
                } else {
                    None
                };
                let bought = self.buy(p, quantity, now, rng);
                (bought, bought.then_some(Delivery::Flying))
            }
            Unpack => {
                let Some(&order) = self.closest_box(p).filter(|o| o.near(map, p)) else {
                    return (false, None);
                };
                if order.product == Product::Healing {
                    let received = order.charges.min(HEAL_CHARGES.saturating_sub(p.heals));
                    p.heals += received;
                    *self.funds(p.id) += u16::from(order.charges - received) * HEAL_PRICE;
                    self.orders.retain(|o| o.id != order.id);
                    (true, None)
                } else {
                    self.orders[launcher.unwrap()].stage = Stage::Bag;
                    (true, Some(Delivery::Received))
                }
            }
            Place(yaw) => {
                let Some(i) = launcher.filter(|&i| self.orders[i].stage == Stage::Bag) else {
                    return (false, None);
                };
                if self.active(p.team) >= 2 {
                    return (false, Some(Delivery::TeamFull));
                }
                let Some(point) = self.site(map, p, yaw) else {
                    return (false, Some(Delivery::NoSite));
                };
                let order = &mut self.orders[i];
                order.position = point;
                order.stage = Stage::Ready;
                order.time = now;
                (true, Some(Delivery::Installed))
            }
            Fire(aim) => {
                let Some(i) = launcher else {
                    return (false, None);
                };
                let order = &mut self.orders[i];
                if order.stage != Stage::Ready
                    || !order.near(map, p)
                    || now < order.time
                    || order.charges == 0
                    || aim.abs().max_element() > 210.
                {
                    return (false, None);
                }
                let start = order.position + Vec3::Y * 0.1;
                if map.ray(start, start + Vec3::Y * 90., false).is_some() {
                    return (false, Some(Delivery::Covered));
                }
                self.shots.push(Salvo {
                    owner: p.id,
                    team: p.team,
                    start: order.position + Vec3::Y,
                    aim: Outskirts::surface(map, vec3(aim.x, 0., aim.y)),
                    time: now,
                });
                order.charges -= 1;
                order.time = now + COOLDOWN;
                if order.charges == 0 {
                    order.stage = Stage::Spent;
                }
                (true, None)
            }
        }
    }

    pub(super) fn step(
        &mut self,
        map: &mut Arena,
        players: &mut [Player],
        sim: &mut Simulation,
        now: f64,
    ) -> Vec<i32> {
        let mut delivered = Vec::new();
        self.orders.retain_mut(|order| {
            let Some(p) = players.iter().find(|p| p.id == order.owner) else {
                return false;
            };
            if p.hp == 0 && p.wait < 0. {
                return false;
            }
            if order.stage == Stage::Flight && now >= order.time && p.hp > 0 {
                order.position = p.position;
                order.stage = Stage::Box;
                delivered.push(order.owner);
            }
            true
        });
        for shot in self.shots.extract_if(.., |s| now >= s.time + FUSE) {
            shot.explode(map, players, sim);
        }
        delivered
    }
}
