//! Match-local equipment on the Outskirts map.
mod loot;
pub mod supply;
use super::{Message, Training};
use crate::arena::timber::Action;
use glam::Vec3;
pub use loot::{Drop, Loot};
pub use supply::{Delivery, Product, Request, Stage, Supply};

#[derive(Debug, Clone)]
pub struct Fireworks {
    pub center: Vec3,
    pub team: u8,
    pub age: f32,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Mega {
    pub loot: Loot,
    pub supply: Supply,
    #[serde(skip)]
    pub fireworks: Vec<Fireworks>,
}

impl Training {
    pub fn build(&mut self, index: usize, action: Action, yaw: f32, pitch: f32) -> bool {
        let Some(p) = self.players.get(index) else {
            return false;
        };
        if self.lobby
            || self.paused
            || self.finished()
            || self.rules.waiting()
            || self.rules.mega.is_none()
            || p.hp == 0
            || !p.position.is_finite()
            || p.position.abs().max_element() > 1024.
            || !yaw.is_finite()
            || !pitch.is_finite()
            || yaw.abs() > 100.
            || pitch.abs() > 1.55
        {
            return false;
        }
        self.arena
            .build(&self.players, p, action, yaw, pitch, self.tick)
    }

    fn delivery(&mut self, id: i32, delivery: Delivery) {
        if let Some(mail) = &mut self.mail {
            mail.push((Some(id), Message::Delivery(delivery)));
        } else if self.players[0].id == id {
            self.post(Message::Delivery(delivery));
        }
    }

    pub fn supply_request(&mut self, index: usize, request: Request) -> bool {
        if self.lobby || self.paused || self.finished() || self.rules.waiting() {
            return false;
        }
        if let Some(link) = &mut self.online {
            return index == 0
                && self.players[0].hp > 0
                && self.rules.mega.is_some()
                && link.request(crate::net::ActionRequest::Supply(request));
        }
        let (Some(mega), Some(teams), Some(p)) = (
            &mut self.rules.mega,
            &mut self.teams,
            self.players.get_mut(index),
        ) else {
            return false;
        };
        if p.hp == 0 {
            return false;
        }
        let (accepted, notice) =
            mega.supply
                .request(&self.arena, p, request, self.time, &mut teams.coach.random);
        let owner = p.id;
        if let Some(message) = notice {
            self.delivery(owner, message);
        }
        accepted
    }

    pub(super) fn supply_tick(&mut self) {
        let Some(mega) = &mut self.rules.mega else {
            return;
        };
        let first = self.sim.events.len();
        let delivered =
            mega.supply
                .step(&mut self.arena, &mut self.players, &mut self.sim, self.time);
        for owner in delivered {
            self.delivery(owner, Delivery::Arrived);
        }
        // Salvos resolve before this tick's movement and may leave loot behind.
        for i in first..self.sim.events.len() {
            self.feedback(self.sim.events[i]);
        }
        if let Some(mega) = &mut self.rules.mega {
            mega.loot.step(&self.arena, self.tick);
        }
    }

    pub fn aimed_drop(&self) -> Option<&Drop> {
        let p = &self.players[0];
        if p.hp == 0 || self.lobby || self.finished() || self.paused || self.wheel.open() {
            return None;
        }
        self.rules.mega.as_ref()?.loot.aimed(&self.arena, p)
    }

    pub fn pickup(&mut self, index: usize, id: u32) -> bool {
        if self.lobby || self.paused || self.finished() || self.rules.waiting() {
            return false;
        }
        if let Some(link) = &mut self.online {
            return index == 0
                && self.players[0].hp > 0
                && self.rules.mega.is_some()
                && link.request(crate::net::ActionRequest::Pickup(id));
        }
        let (Some(mega), Some(p)) = (&mut self.rules.mega, self.players.get_mut(index)) else {
            return false;
        };
        p.hp > 0
            && mega.loot.take(
                &self.arena,
                p,
                id,
                self.time,
                index == 0 && self.mail.is_none(),
            )
    }
}
