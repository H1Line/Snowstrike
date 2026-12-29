//! Match-local equipment on the Outskirts map.
mod loot;
pub mod supply;
use super::{Message, Training};
use glam::Vec3;
pub use loot::{Drop, Loot};
pub use supply::{Delivery, Product, Request, Stage, Supply};

#[derive(Debug)]
pub struct Fireworks {
    pub center: Vec3,
    pub team: u8,
    pub age: f32,
}

#[derive(Debug, Default)]
pub struct Mega {
    pub loot: Loot,
    pub supply: Supply,
    pub fireworks: Vec<Fireworks>,
}

impl Training {
    pub fn supply_request(&mut self, index: usize, request: Request) -> bool {
        if self.paused || self.finished() || self.rules.waiting() {
            return false;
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
        if index == 0
            && let Some(message) = notice
        {
            self.post(Message::Delivery(message));
        }
        accepted
    }

    pub(super) fn supply_tick(&mut self) {
        let Some(mega) = &mut self.rules.mega else {
            return;
        };
        let first = self.sim.events.len();
        let delivered = mega
            .supply
            .step(&self.arena, &mut self.players, &mut self.sim, self.time);
        for _ in 0..delivered {
            self.post(Message::Delivery(Delivery::Arrived));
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
        if p.hp == 0 || self.finished() || self.paused || self.wheel.open() {
            return None;
        }
        self.rules.mega.as_ref()?.loot.aimed(&self.arena, p)
    }

    pub fn pickup(&mut self, index: usize, id: u32) -> bool {
        if self.paused || self.finished() || self.rules.waiting() {
            return false;
        }
        let (Some(mega), Some(p)) = (&mut self.rules.mega, self.players.get_mut(index)) else {
            return false;
        };
        p.hp > 0 && mega.loot.take(&self.arena, p, id, self.time, index == 0)
    }
}
