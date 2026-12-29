//! GameModes/assault.gd and the DistrictReserves, Capture and Counter settings.
//! Each of Neighbourhood's four sectors has two required, reversible sites.
//! Gate access and spawn locations live in the arena, including during retreat.
use super::{Message, Training};
#[cfg(test)]
mod tests;
use crate::{DT, arena::Arena, player::Player, random::Random, simulation::Event};

pub const HOLD_SECONDS: f64 = 5.;
const CAPTURE_SECONDS: f64 = 20.;
const REVERSAL: f64 = 0.025;
const COUNTER_SECONDS: f64 = 90.;
const TRANSITION_SECONDS: f64 = 10.;
const INITIAL_LIVES: u8 = 15;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Phase {
    Preparation,
    Normal,
    Advance,
    Counter,
    Retreat,
    Finished(u8),
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Status {
    #[default]
    Idle,
    Taking,
    Contested,
    Done,
    Reversing,
}

#[derive(Clone, Copy, Default, Debug, serde::Serialize, serde::Deserialize)]
pub struct Site {
    pub progress: f64,
    pub status: Status,
    pub controlled: bool,
    pub counts: [u8; 2],
}

impl Site {
    /// Returns true on a new claim, including a recapture after a full reversal.
    fn step(&mut self, taking: usize) -> bool {
        let diff = i32::from(self.counts[taking]) - i32::from(self.counts[1 - taking]);
        let speed = 1. + (f64::from(diff.unsigned_abs().min(3)) - 1.) * 0.25;
        if diff > 0 && self.progress < 1. {
            self.status = Status::Taking;
            self.progress += DT * speed / CAPTURE_SECONDS;
            if self.progress >= 0.999999 {
                self.status = Status::Done;
                self.progress = 1.;
                let claimed = !self.controlled;
                self.controlled = true;
                return claimed;
            }
        } else if diff < 0 && self.progress > 0. {
            self.progress -= DT * speed * REVERSAL;
            self.status = Status::Reversing;
            if self.progress < 1e-6 {
                self.progress = 0.;
                self.status = Status::Idle;
                self.controlled = false;
            }
        } else if diff == 0 && self.counts[0] > 0 {
            self.status = Status::Contested;
        } else if self.controlled {
            self.status = Status::Done;
        } else {
            self.status = Status::Idle;
        }
        false
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Assault {
    pub phase: Phase,
    pub sites: [Site; 2],
    pub lives: u8,
    pub spent: u8,
    pub entry: u8,
    pub hold: f64,
    pub remaining: f64,
    pub counter_used: bool,
    #[serde(skip)]
    paid: [[bool; 2]; 4],
    #[serde(skip)]
    wave_checked: bool,
    #[serde(skip)]
    saved: Option<([Site; 2], f64)>,
}

impl Default for Assault {
    fn default() -> Self {
        Self {
            phase: Phase::Preparation,
            sites: Default::default(),
            lives: INITIAL_LIVES,
            spent: 0,
            entry: INITIAL_LIVES,
            hold: 0.,
            remaining: 0.,
            counter_used: false,
            paid: Default::default(),
            wave_checked: false,
            saved: None,
        }
    }
}

impl Assault {
    pub fn taking(&self) -> usize {
        usize::from(self.phase == Phase::Counter)
    }

    pub fn owner(&self, i: usize) -> usize {
        if self.sites[i].controlled {
            self.taking()
        } else {
            1 - self.taking()
        }
    }

    pub fn controls_sector(&self) -> bool {
        self.sites.iter().all(|s| s.controlled)
    }

    pub fn hold_paused(&self) -> bool {
        self.sites.iter().any(|s| s.status == Status::Reversing)
    }

    pub(super) fn respawn(&mut self, team: u8) -> bool {
        if team == 0 {
            if self.lives == 0 {
                return false;
            }
            self.lives -= 1;
            self.spent += 1;
        }
        true
    }

    fn transition(&mut self, map: &mut Arena, phase: Phase) {
        let district = map.district.as_ref().unwrap();
        let previous = district.active;
        let next = if phase == Phase::Advance {
            previous + 1
        } else {
            previous - 1
        };
        let exit = district.evacuating.filter(|&s| s != next);
        self.phase = phase;
        self.remaining = TRANSITION_SECONDS;
        self.sites = Default::default();
        self.spent = 0;
        self.entry = self.lives;
        self.wave_checked = false;
        self.hold = 0.;
        map.activate(next, Some(previous), exit);
    }

    fn check_counter(&mut self, players: &[Player], random: &mut Random) -> bool {
        if self.phase != Phase::Normal || self.counter_used {
            return false;
        }
        let mut attackers = 0;
        let mut out = 0;
        let mut defenders = false;
        for p in players {
            if p.team == 0 {
                attackers += 1;
                if p.hp == 0 {
                    out += 1;
                }
            } else if p.hp > 0 {
                defenders = true;
            }
        }
        if out * 2 <= attackers {
            self.wave_checked = false;
        } else if !self.wave_checked && defenders {
            // One roll per wave, even if it failed. Only a successful roll
            // consumes the one counterattack available for the whole match.
            self.wave_checked = true;
            if random.unit() < 0.35 {
                self.saved = Some((
                    std::mem::take(&mut self.sites),
                    std::mem::take(&mut self.hold),
                ));
                self.counter_used = true;
                self.phase = Phase::Counter;
                self.remaining = COUNTER_SECONDS;
                return true;
            }
        }
        false
    }

    fn step(
        &mut self,
        map: &mut Arena,
        players: &[Player],
        scores: &mut [u8; 2],
        random: &mut Random,
    ) -> Option<Message> {
        if self.lives == 0 && !players.iter().any(|p| p.team == 0 && p.hp > 0) {
            self.phase = Phase::Finished(1);
            self.remaining = 0.;
            return None;
        }
        let district = map.district.as_ref().unwrap();
        let active = district.active;
        let previous = district.previous;
        if district.evacuating.is_some()
            && !players
                .iter()
                .any(|p| p.hp > 0 && district.needs_exit(p.position, &map.blocks))
        {
            map.activate(active, previous, None);
        }
        if matches!(self.phase, Phase::Advance | Phase::Retreat) {
            self.remaining = (self.remaining - DT).max(0.);
            if self.remaining == 0. {
                self.phase = Phase::Normal;
                map.activate(active, None, previous);
            }
            return None;
        }

        let horn = active > 0 && self.check_counter(players, random);
        let district = map.district.as_ref().unwrap();
        let last = active as usize + 1 == district.sections.len();
        let taking = self.taking();
        let mut just_captured = false;
        for (i, site) in self.sites.iter_mut().enumerate() {
            let zone = district.current().zones[i];
            site.counts = [0; 2];
            for p in players {
                if p.hp > 0 && zone.contains(p.position) {
                    site.counts[p.team as usize] += 1;
                }
            }
            if site.step(taking) {
                just_captured = true;
                let paid = &mut self.paid[active as usize][i];
                if taking == 0 && !*paid {
                    *paid = true;
                    scores[0] += 1;
                    if !last {
                        self.lives += 2;
                    }
                }
            }
        }
        // A tie keeps the hold running. An enemy majority pauses it until
        // the meter reaches zero, at which point simultaneous control is lost.
        let complete = self.controls_sector();
        let paused = self.hold_paused();
        if !complete {
            self.hold = 0.;
        } else if !paused && !just_captured {
            self.hold += DT;
        }
        let secured = complete && !paused && self.hold + 1e-6 >= HOLD_SECONDS;
        if self.phase == Phase::Counter {
            self.remaining = (self.remaining - DT).max(0.);
            if secured {
                self.saved = None;
                self.transition(map, Phase::Retreat);
                return Some(Message::Text("Перелом удался. Отступление".into()));
            }
            if self.remaining == 0. {
                self.phase = Phase::Normal;
                let (saved, hold) = self.saved.take().unwrap();
                self.hold = hold;
                for (site, old) in self.sites.iter_mut().zip(saved) {
                    *site = Site {
                        counts: site.counts,
                        ..old
                    };
                }
                return Some(Message::Text("Перелом остановлен".into()));
            }
        } else if secured {
            if last {
                self.phase = Phase::Finished(0);
            } else {
                self.transition(map, Phase::Advance);
            }
        }
        horn.then_some(Message::Horn)
    }
}

impl Training {
    pub(super) fn advance_assault(&mut self) {
        let assault = self.rules.assault.as_mut().unwrap();
        let coach = &mut self.teams.as_mut().unwrap().coach;
        let access = |map: &Arena| {
            let district = map.district.as_ref().unwrap();
            (district.active, district.previous, district.evacuating)
        };
        let before = access(&self.arena);
        let notice = assault.step(
            &mut self.arena,
            &self.players,
            &mut self.scores,
            &mut coach.random,
        );
        if before != access(&self.arena) {
            coach.grid.refresh(&self.arena);
        }
        if let Some(message) = notice {
            if message == Message::Horn {
                self.sim.events.push(Event::Horn);
            }
            self.post(message);
        }
    }
}
