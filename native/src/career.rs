//! Offline progress and inventory rules from Inventory/career.gd. A match
//! contributes once, on transition to the results screen. No wallet data
//! belongs to a private room's gameplay snapshots.
use crate::{random::Random, throws::Kind, training::SPECIAL, weapons::Gun};
use serde::{Deserialize, Serialize};

pub struct Job {
    pub title: &'static str,
    pub target: u16,
    pub fahrenheit: u64,
    pub ice: u64,
    pub recipe: Option<Kind>,
}

pub const JOBS: [Job; 6] = [
    Job {
        title: "Завершить матч",
        target: 1,
        fahrenheit: 15,
        ice: 1,
        recipe: None,
    },
    Job {
        title: "Выиграть матч",
        target: 1,
        fahrenheit: 15,
        ice: 2,
        recipe: None,
    },
    Job {
        title: "Устранить 15 соперников",
        target: 15,
        fahrenheit: 15,
        ice: 2,
        recipe: Some(Kind::Lemon),
    },
    Job {
        title: "Завершить 7 матчей",
        target: 7,
        fahrenheit: 60,
        ice: 4,
        recipe: Some(Kind::Frost),
    },
    Job {
        title: "Выиграть 4 матча",
        target: 4,
        fahrenheit: 60,
        ice: 5,
        recipe: None,
    },
    Job {
        title: "Устранить 50 соперников",
        target: 50,
        fahrenheit: 60,
        ice: 5,
        recipe: Some(Kind::Smoke),
    },
];

pub fn price(gun: Gun) -> u64 {
    [30, 60, 90, 105, 120, 135, 150, 0, 180, 0][gun as usize]
}

pub fn cost(kind: Kind) -> Option<u64> {
    SPECIAL
        .contains(&kind)
        .then(|| [0, 3, 0, 6, 9, 8, 6, 12, 10, 5, 10][kind as usize])
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Career {
    pub fahrenheit: u64,
    pub ice: u64,
    pub cases: u64,
    pub weapons: Vec<Gun>,
    pub recipes: Vec<Kind>,
    pub crafted: Vec<Kind>,
    pub progress: [u16; 6],
    day: i64,
    week: i64,
}

impl Default for Career {
    fn default() -> Self {
        Self {
            fahrenheit: 0,
            ice: 0,
            cases: 0,
            weapons: vec![Gun::Guided],
            recipes: vec![Kind::Ice],
            crafted: Vec::new(),
            progress: [0; 6],
            day: -1,
            week: -1,
        }
    }
}

impl Career {
    pub fn normalize(&mut self) {
        self.weapons.push(Gun::Guided);
        self.weapons.sort_by_key(|w| *w as u8);
        self.weapons.dedup();
        self.recipes.push(Kind::Ice);
        for list in [&mut self.recipes, &mut self.crafted] {
            list.retain(|kind| SPECIAL.contains(kind));
            list.sort_by_key(|k| *k as u8);
            list.dedup();
        }
        for (n, job) in self.progress.iter_mut().zip(JOBS) {
            *n = (*n).min(job.target);
        }
    }

    /// The caller supplies the local calendar day relative to 1970-01-01,
    /// a Thursday. Week boundaries fall on Monday, independent of DST.
    pub fn refresh(&mut self, today: i64) -> bool {
        if self.day == today {
            return false;
        }
        self.day = today;
        self.progress[..3].fill(0);
        let week = (today + 3).div_euclid(7);
        if self.week != week {
            self.week = week;
            self.progress[3..].fill(0);
        }
        true
    }

    pub fn finish(&mut self, today: i64, kills: u16, won: bool) -> u64 {
        self.refresh(today);
        self.cases = self.cases.saturating_add(1);
        let before = self.fahrenheit;
        let gains = [1, u16::from(won), kills];
        for (i, job) in JOBS.iter().enumerate() {
            let count = &mut self.progress[i];
            if *count >= job.target {
                continue;
            }
            *count = count.saturating_add(gains[i % 3]).min(job.target);
            if *count == job.target {
                self.fahrenheit = self.fahrenheit.saturating_add(job.fahrenheit);
                self.ice = self.ice.saturating_add(job.ice);
                if let Some(kind) = job.recipe
                    && !self.recipes.contains(&kind)
                {
                    self.recipes.push(kind);
                }
            }
        }
        self.fahrenheit - before
    }

    pub fn buy(&mut self, gun: Gun) -> bool {
        if self.weapons.contains(&gun) || self.fahrenheit < price(gun) {
            return false;
        }
        self.fahrenheit -= price(gun);
        self.weapons.push(gun);
        true
    }

    pub fn craft(&mut self, kind: Kind) -> bool {
        let Some(cost) = cost(kind) else { return false };
        if !self.recipes.contains(&kind) || self.crafted.contains(&kind) || self.ice < cost {
            return false;
        }
        self.ice -= cost;
        self.crafted.push(kind);
        true
    }

    pub fn pool(&self) -> Pool {
        let weapons: Vec<_> = Gun::ALL
            .into_iter()
            .filter(|w| !self.weapons.contains(w))
            .collect();
        let recipes: Vec<_> = SPECIAL
            .into_iter()
            .filter(|k| !self.recipes.contains(k) && !self.crafted.contains(k))
            .collect();
        let w = if weapons.is_empty() { 0 } else { 3 };
        let r = if recipes.is_empty() { 0 } else { 7 };
        Pool {
            weapons,
            recipes,
            odds: [w, r, 25, 75 - w - r],
        }
    }

    pub fn open_case(&mut self, seed: u64) -> Option<Prize> {
        if self.cases == 0 {
            return None;
        }
        let prize = self.pool().draw(&mut Random::new(seed));
        match prize {
            Prize::Weapon(gun) => self.weapons.push(gun),
            Prize::Recipe(kind) => self.recipes.push(kind),
            Prize::Fahrenheit(n) => self.fahrenheit = self.fahrenheit.checked_add(n)?,
            Prize::Ice(n) => self.ice = self.ice.checked_add(n)?,
        }
        self.cases -= 1;
        Some(prize)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Prize {
    Weapon(Gun),
    Recipe(Kind),
    Fahrenheit(u64),
    Ice(u64),
}

pub struct Pool {
    weapons: Vec<Gun>,
    recipes: Vec<Kind>,
    pub odds: [u32; 4],
}

impl Pool {
    fn draw(&self, rng: &mut Random) -> Prize {
        let roll = rng.range(0, 99);
        let [w, r, f, _] = self.odds;
        if roll < w {
            Prize::Weapon(self.weapons[rng.range(0, self.weapons.len() as u32 - 1) as usize])
        } else if roll < w + r {
            Prize::Recipe(self.recipes[rng.range(0, self.recipes.len() as u32 - 1) as usize])
        } else if roll < w + r + f {
            Prize::Fahrenheit(rng.range(5, 15).into())
        } else {
            Prize::Ice(rng.range(3, 6).into())
        }
    }

    /// Cosmetic rolls use an independent stream so skipping the animation
    /// cannot affect the award or subsequent cases.
    pub fn strip<const N: usize>(
        &self,
        seed: u64,
        winner: usize,
        prize: Prize,
    ) -> ([Prize; N], f32) {
        let mut rng = Random::new(seed);
        let strip = std::array::from_fn(|i| {
            if i == winner {
                prize
            } else {
                self.draw(&mut rng)
            }
        });
        (strip, rng.signed(0.29))
    }
}
