//! Dropped primary and secondary guns, following Maps/loot.gd.
use crate::{
    arena::Arena,
    player::Player,
    weapons::{Arsenal, Gun, Slot},
};
use glam::Vec3;
use std::collections::BTreeMap;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Drop {
    pub id: u32,
    pub gun: Gun,
    pub rounds: u8,
    pub position: Vec3,
    #[serde(skip)]
    velocity: Option<Vec3>,
}

impl Drop {
    fn visible(&self, map: &Arena, player: &Player) -> bool {
        let eye = player.eye();
        eye.distance_squared(self.position) <= 16. && map.ray(eye, self.position, false).is_none()
    }
}

#[derive(Default, Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Loot {
    pub items: Vec<Drop>,
    #[serde(skip)]
    sequence: u32,
    #[serde(skip)]
    next_pickup: BTreeMap<i32, f64>,
    #[serde(skip)]
    pub(in crate::training) original: Option<Arsenal>,
}

impl Loot {
    fn toss(&mut self, p: &Player, gun: Gun, velocity: Vec3) {
        self.sequence += 1;
        self.items.push(Drop {
            id: self.sequence,
            gun,
            rounds: p.guns.stock(gun),
            position: p.position + Vec3::Y * 0.86,
            velocity: Some(velocity),
        });
    }

    pub(in crate::training) fn spill(&mut self, p: &Player) {
        let side = Vec3::X.rotate_y(p.yaw);
        for gun in p.guns.equipped() {
            let speed = if gun.slot() == Slot::Primary {
                3.55
            } else {
                -3.55
            };
            self.toss(p, gun, Vec3::Y * 3.2 + side * speed);
        }
    }

    pub(in crate::training) fn step(&mut self, map: &Arena, tick: u32) {
        const HEIGHT: f32 = 0.42;
        for item in &mut self.items {
            // Periodically check support even at rest. A player can remove the floor.
            if item.velocity.is_none() && !(tick + item.id).is_multiple_of(15) {
                continue;
            }
            let mut velocity = item.velocity.unwrap_or_default();
            velocity.y -= 22. / 60.;
            let mut next = item.position + velocity / 60.;
            if let Some(hit) = map.ray(item.position, next, false) {
                next = hit.point + hit.normal * 0.035;
                velocity = Vec3::ZERO;
            }
            if velocity.y <= 0.
                && let Some(hit) = map.ray(
                    next + Vec3::Y * 0.08,
                    next - Vec3::Y * (HEIGHT + 0.01),
                    false,
                )
            {
                item.position = hit.point + Vec3::Y * HEIGHT;
                item.velocity = None;
                continue;
            }
            item.position = next;
            item.velocity = Some(velocity);
        }
    }

    pub fn aimed(&self, map: &Arena, p: &Player) -> Option<&Drop> {
        let mut best = 0.72;
        let mut choice = None;
        let direction = p.direction();
        for item in &self.items {
            if p.guns.at(item.gun.slot()) == Some(item.gun) {
                continue;
            }
            let delta = item.position - p.eye();
            let score = direction.dot(delta.normalize_or_zero()) - 0.008 * delta.length();
            if score > best && item.visible(map, p) {
                choice = Some(item);
                best = score;
            }
        }
        choice
    }

    pub(super) fn take(
        &mut self,
        map: &Arena,
        p: &mut Player,
        id: u32,
        time: f64,
        local: bool,
    ) -> bool {
        let ready = self.next_pickup.entry(p.id).or_default();
        if time < *ready {
            return false;
        }
        *ready = time + 0.12;
        let Some(index) = self.items.iter().position(|item| item.id == id) else {
            return false;
        };
        let item = &self.items[index];
        let old = p.guns.at(item.gun.slot());
        if old == Some(item.gun) || !item.visible(map, p) {
            return false;
        }
        let item = self.items.remove(index);
        if local {
            self.original.get_or_insert_with(|| p.guns.clone());
        }
        if let Some(previous) = old {
            self.toss(
                p,
                previous,
                Vec3::Y * 2. + Vec3::NEG_Z.rotate_y(p.yaw) * 2.8,
            );
        }
        p.receive_gun(item.gun, item.rounds);
        true
    }
}
