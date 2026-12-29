//! Match-local equipment on the Outskirts map.
mod loot;
use super::Training;
pub use loot::{Drop, Loot};

#[derive(Debug, Default)]
pub struct Mega {
    pub loot: Loot,
}

impl Training {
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
