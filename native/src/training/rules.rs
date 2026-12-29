//! Offline rules from GameModes/rules.gd. Run after all impacts for this tick.
use super::{
    Input, Message, Training, Wheel,
    assault::{Assault, Phase},
};
use crate::{
    DT,
    arena::{Map, Surface},
    movement::Motion,
    player::Player,
};
use glam::Vec3;

/// IDs are shared with the mode menu and the original command line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Mode {
    #[default]
    Deathmatch = 0,
    Capture = 1,
    Freeze = 2,
    Assault = 3,
    League = 4,
    Mega = 5,
}

impl Mode {
    pub const ALL: [Self; 6] = [
        Self::Deathmatch,
        Self::Capture,
        Self::Freeze,
        Self::Assault,
        Self::League,
        Self::Mega,
    ];

    pub fn max_bots(self) -> usize {
        if self == Self::Mega {
            super::MAX_PLAYERS - 1
        } else {
            super::MAX_BOTS
        }
    }

    pub fn required_by(map: Map) -> Option<Self> {
        match map {
            Map::District => Some(Self::Assault),
            Map::Outskirts => Some(Self::Mega),
            _ => None,
        }
    }

    /// Matches the map reset when switching away from a dedicated mode.
    pub fn map_for(self, selection: Map) -> Map {
        match self {
            Self::Assault => Map::District,
            Self::Mega => Map::Outskirts,
            _ if Self::required_by(selection).is_some() => Map::Courtyard,
            _ => selection,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Deathmatch => "Снежное превосходство",
            Self::Capture => "Захват снеговика",
            Self::Freeze => "Заморозка",
            Self::Assault => "Наступление и оборона",
            Self::League => "Лига 5×5",
            Self::Mega => "Мегабитва",
        }
    }

    pub(super) fn duration(self) -> f64 {
        match self {
            Self::Assault | Self::Mega => 0.,
            Self::League => 90.,
            _ => 900.,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Rules {
    pub mode: Mode,
    /// Carrier player IDs, indexed by the team that owns the snowman.
    pub flags: [Option<i32>; 2],
    pub bases: [Vec3; 2],
    pub zone: f64,
    pub round: u32,
    pub intermission: f64,
    pub preparation: f64,
    pub assault: Option<Assault>,
    pub mega: Option<Box<super::mega::Mega>>,
    contested: bool,
    survivors: Option<[u8; 2]>,
}

impl Rules {
    pub const RADIUS: f32 = 3.6;
    pub const RESPAWNS: u16 = 3;

    pub fn new(mode: Mode) -> Self {
        Self::on_map(mode, Map::Park)
    }

    pub(super) fn on_map(mode: Mode, map: Map) -> Self {
        Self {
            mode,
            flags: [None; 2],
            bases: map.bases(),
            zone: 0.,
            round: 1,
            intermission: 0.,
            preparation: if mode == Mode::Assault { 5. } else { 0. },
            assault: (mode == Mode::Assault).then(Assault::default),
            mega: (mode == Mode::Mega).then(Box::default),
            contested: false,
            survivors: None,
        }
    }

    pub fn waiting(&self) -> bool {
        self.intermission > 0. || self.preparation > 0.
    }

    pub fn carrier<'a>(&self, team: usize, players: &'a [Player]) -> Option<&'a Player> {
        let id = self.flags[team]?;
        players.iter().find(|p| p.id == id)
    }

    pub(super) fn eliminated(&mut self, p: &mut Player, scores: &mut [u8; 2]) {
        p.wait = match self.mode {
            Mode::Deathmatch => {
                scores[1 - p.team as usize] += 1;
                3.
            }
            Mode::Assault => 3.,
            Mode::Mega if p.deaths <= Self::RESPAWNS => 3.,
            Mode::Mega => -1.,
            Mode::Capture => {
                let flag = &mut self.flags[1 - p.team as usize];
                if *flag == Some(p.id) {
                    *flag = None;
                }
                3.
            }
            Mode::Freeze | Mode::League => -1.,
        };
    }
}

impl Training {
    fn result(&self) -> Option<[u8; 2]> {
        let best = self.scores[0].max(self.scores[1]);
        let done = match self.rules.mode {
            Mode::Deathmatch => self.time <= 0. || best >= 25,
            Mode::Capture => self.time <= 0. || best >= 3,
            Mode::Freeze | Mode::Mega => return self.rules.survivors,
            Mode::Assault => {
                return match self.rules.assault.as_ref()?.phase {
                    Phase::Finished(0) => Some([1, 0]),
                    Phase::Finished(_) => Some([0, 1]),
                    _ => None,
                };
            }
            Mode::League => best >= 3,
        };
        done.then_some(self.scores)
    }

    pub fn finished(&self) -> bool {
        self.result().is_some()
    }

    pub fn winner(&self) -> Option<usize> {
        let [red, blue] = self.result()?;
        (red != blue).then_some(usize::from(blue > red))
    }

    pub(super) fn advance_round(&mut self) {
        if self.rules.intermission > 0. {
            self.rules.intermission = (self.rules.intermission - DT).max(0.);
            if self.rules.intermission == 0. {
                self.rules.round += 1;
                self.rules.zone = 0.;
                self.rules.preparation = 5.;
                self.time = self.rules.mode.duration();
                self.sim.balls.clear();
                self.sim.clouds.clear();
                self.arena.units.clear();
                self.arena
                    .blocks
                    .retain(|b| !matches!(b.surface, Some(Surface::Placed(_))));
                for i in 0..self.players.len() {
                    self.spawn(i);
                }
                self.select_ally(0);
            }
        } else {
            self.rules.preparation -= DT;
            if self.rules.preparation < 1e-6 {
                self.rules.preparation = 0.;
                if let Some(assault) = &mut self.rules.assault {
                    assault.phase = Phase::Normal;
                }
            }
        }
    }

    fn capture(&mut self, i: usize) {
        let p = &self.players[i];
        let team = p.team as usize;
        let other = 1 - team;
        if self.rules.flags[other].is_none() && p.position.distance(self.rules.bases[other]) < 2.2 {
            self.rules.flags[other] = Some(p.id);
            self.post(Message::Text(format!("{} забрал снеговика", p.nick)));
        } else if self.rules.flags[other] == Some(p.id)
            && self.rules.flags[team].is_none()
            && p.position.distance(self.rules.bases[team]) < 2.2
        {
            self.rules.flags[other] = None;
            self.scores[team] += 1;
            self.post(Message::Text(format!("{} принёс очко", p.nick)));
        }
    }

    fn thaw(&mut self, i: usize, inputs: &[Input]) {
        let frozen = &self.players[i];
        // Bots hold the help key continuously. Multiple helpers never stack.
        let helped = self.players.iter().enumerate().any(|(index, mate)| {
            mate.team == frozen.team
                && mate.hp > 0
                && (mate.id < 0 || inputs.get(index).is_some_and(|input| input.assist))
                && mate.position.distance(frozen.position) < 2.6
        });
        let p = &mut self.players[i];
        p.rescue = if helped { p.rescue + DT } else { 0. };
        if p.rescue >= 1.5 {
            p.respawn(p.position, p.yaw);
            if i == 0 {
                self.motion = Motion::default();
            } else if let Some(driver) = self.drivers.get_mut(i - 1) {
                // In-place thaw only resets locomotion, not the bot's current plan.
                *driver.motion_mut() = Motion::default();
            }
            self.post(Message::Text(format!(
                "{} снова в игре",
                self.players[i].nick
            )));
        }
    }

    pub(super) fn advance_rules(&mut self, inputs: &[Input]) {
        if self.rules.mode == Mode::Assault {
            self.advance_assault();
            return;
        }
        let mega = self.rules.mode == Mode::Mega;
        if mega {
            self.time += DT;
        } else {
            self.time = (self.time - DT).max(0.);
        }
        if self.rules.mode == Mode::Deathmatch {
            return;
        }
        let mut live = [0u8; 2];
        let mut present = [false; 2];
        let mut near = [false; 2];
        for i in 0..self.players.len() {
            let p = &self.players[i];
            let t = p.team as usize;
            present[t] = true;
            if p.hp == 0 {
                if mega && p.wait > 0. {
                    live[t] += 1;
                }
                if self.rules.mode == Mode::Freeze {
                    self.thaw(i, inputs);
                }
                // A thawed teammate contributes to the count on the next step.
                continue;
            }
            live[t] += 1;
            near[t] |= p.position.length() < Rules::RADIUS;
            if self.rules.mode == Mode::Capture {
                self.capture(i);
            }
        }
        let both_teams = present == [true; 2];
        if mega {
            self.scores = live;
            self.rules.contested |= both_teams;
            if self.rules.contested && live.contains(&0) {
                self.rules.survivors = Some(live);
            }
            return;
        }
        let eliminated = both_teams && live.contains(&0);
        if self.rules.mode == Mode::Freeze && (eliminated || self.time <= 0.) {
            self.rules.survivors = Some(live);
        }
        if self.rules.mode != Mode::League {
            return;
        }
        // Control accumulates at a constant rate, even with multiple allies inside.
        self.rules.zone += (i32::from(near[0]) - i32::from(near[1])) as f64 * DT / 12.;
        let captured = self.rules.zone.abs() >= 1.;
        if self.time > 0. && !eliminated && !(captured && both_teams) {
            return;
        }
        let mut result = self.rules.zone;
        if !captured {
            result = result + f64::from(live[0]) - f64::from(live[1]);
        }
        if result != 0. {
            self.scores[usize::from(result < 0.)] += 1;
        }
        self.rules.intermission = 3.;
        self.wheel = Wheel::default();
        self.guide = None;
        self.view.cancel_aim();
        self.post(Message::Text("Раунд завершён".into()));
    }
}
