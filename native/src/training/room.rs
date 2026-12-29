//! Private lobby, warm-up, human roster and match transitions.
//! Network addresses and peer IDs are resolved by the transport, never by a command.
use super::mega::Request;
use super::{
    AUTO_TEAM, BOT_NAMES, Driver, Input, MAX_PLAYERS, Message, Mode, Practice, SUPPLY, Training,
    ammo_order, assault::Phase, loadout,
};
use crate::{
    DT,
    arena::timber::Action,
    movement::Motion,
    net::command::Queue,
    player::Player,
    random::Random,
    throws::Kind,
    view::{View, actor::Actor},
    weapons::{Arsenal, Gadget, Gun},
};
use anyhow::{Result, ensure};
use glam::Vec3;

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Registration {
    pub nick: String,
    pub team: u8,
    pub guns: Vec<Gun>,
    pub gadget: Option<Gadget>,
    pub ammo: Vec<Kind>,
}

impl Default for Registration {
    fn default() -> Self {
        Self {
            nick: "Иней".into(),
            team: AUTO_TEAM,
            guns: Vec::new(),
            gadget: None,
            ammo: Vec::new(),
        }
    }
}

impl Registration {
    fn normalize(&mut self) {
        self.nick = self
            .nick
            .chars()
            .take(16)
            .filter(|c| !c.is_control())
            .collect::<String>()
            .trim()
            .to_owned();
        if self.nick.is_empty() {
            self.nick = "Иней".into();
        }
        self.team = self.team.min(AUTO_TEAM);
        self.guns = Arsenal::from_guns(self.guns.drain(..)).equipped().collect();
        self.ammo = ammo_order(&self.ammo);
    }

    fn equip(&self, p: &mut Player) {
        p.guns = Arsenal::from_guns(self.guns.iter().copied()).with_gadget(self.gadget);
        p.hand = Default::default();
        for &k in &self.ammo {
            p.hand.bag[k as usize] = SUPPLY[k as usize];
        }
    }
}

struct Member {
    id: i32,
    info: Registration,
    team: u8,
    can_lead: bool,
    commands: Queue,
}

impl Member {
    fn spawn(&mut self, g: &mut Training) {
        let mut p = Player::new(self.id, self.team, Vec3::ZERO, 0.);
        p.nick.clone_from(&self.info.nick);
        self.info.equip(&mut p);
        if g.players.is_empty() {
            g.kinds.clone_from(&self.info.ammo);
        } else {
            g.drivers.push(Driver::Human(Motion::default()));
        }
        let i = g.players.len();
        g.players.push(p);
        g.actors.push(Actor::default());
        g.spawn(i);
        self.commands.reset(&g.players[i]);
        if i == 0 {
            g.view = View::new(&g.players[0]);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Stage {
    Lobby,
    Play,
    End,
}

pub struct Room {
    game: Option<Training>,
    setup: Practice,
    members: Vec<Member>,
    seed: u64,
    draws: Random,
    pub leader: Option<i32>,
    pub serial: u32,
    pub tick: u32,
}

fn totals(players: &[Player]) -> [usize; 2] {
    let coral = players.iter().filter(|p| p.team == 0).count();
    [coral, players.len() - coral]
}

impl Room {
    pub fn new(mut setup: Practice, seed: u64) -> Self {
        setup.map = setup.mode.map_for(setup.map);
        setup.bots = setup.bots.min(setup.mode.max_bots());
        Self {
            game: None,
            setup,
            members: Vec::new(),
            seed,
            draws: Random::new(seed),
            leader: None,
            serial: 0,
            tick: 0,
        }
    }

    pub fn game(&self) -> Option<&Training> {
        self.game.as_ref()
    }

    pub(crate) fn mail(&mut self) -> Vec<(Option<i32>, Message)> {
        self.game
            .as_mut()
            .and_then(|g| g.mail.as_mut())
            .map(std::mem::take)
            .unwrap_or_default()
    }

    pub fn stage(&self) -> Stage {
        match &self.game {
            None => Stage::Lobby,
            Some(g) if g.lobby => Stage::Lobby,
            Some(g) if g.finished() => Stage::End,
            _ => Stage::Play,
        }
    }

    pub fn capacity(&self) -> usize {
        self.setup.mode.max_bots() + 1
    }

    pub fn registration(&self, id: i32) -> Option<&Registration> {
        self.members.iter().find(|m| m.id == id).map(|m| &m.info)
    }

    pub fn ack(&self, id: i32) -> Option<u32> {
        self.members
            .iter()
            .find(|m| m.id == id)
            .map(|m| m.commands.ack())
    }

    fn choose_leader(&mut self) {
        self.leader = self.members.iter().find(|m| m.can_lead).map(|m| m.id);
    }

    fn balanced(&mut self, counts: [usize; 2], draw: bool) -> u8 {
        if draw && counts[0] == counts[1] {
            self.draws.range(0, 1) as u8
        } else {
            u8::from(counts[0] > counts[1])
        }
    }

    pub fn join(&mut self, id: i32, mut info: Registration, can_lead: bool) -> Result<()> {
        ensure!(
            id > 0 && self.registration(id).is_none(),
            "Игрок уже в матче"
        );
        ensure!(
            self.setup.mode != Mode::Mega || self.stage() == Stage::Lobby,
            "Мегабитва уже началась"
        );
        ensure!(self.members.len() < self.capacity(), "Матч заполнен");
        info.normalize();
        let draw = self.setup.mode == Mode::Assault;
        if let Some(g) = &self.game
            && g.players.len() >= self.capacity()
        {
            // An arriving player can take a bot's place, never another human's.
            let mut candidates = g.players.iter().filter(|p| p.id < 0);
            let candidate = if draw {
                let blue = self.members.iter().filter(|m| m.team == 1).count();
                let side = if blue * 2 == self.members.len() {
                    self.draws.range(0, 1) as u8
                } else {
                    u8::from(blue * 2 < self.members.len())
                };
                candidates.find(|p| p.team == side)
            } else {
                candidates.next()
            };
            let bot = candidate
                .ok_or_else(|| anyhow::anyhow!("Матч заполнен"))?
                .id;
            self.leave(bot);
        }
        let counts = self.game.as_ref().map_or([0, 0], |g| totals(&g.players));
        let team = if info.team == AUTO_TEAM || counts[info.team as usize] >= self.capacity() / 2 {
            self.balanced(counts, draw && self.stage() == Stage::Play)
        } else {
            info.team
        };
        let mut member = Member {
            id,
            info,
            team,
            can_lead,
            commands: Queue::default(),
        };
        if let Some(g) = &mut self.game {
            member.spawn(g);
            let p = g.players.last_mut().unwrap();
            if !g.lobby {
                if p.team == 0 && g.rules.assault.as_ref().is_some_and(|a| a.lives == 0) {
                    p.hp = 0;
                    p.wait = 0.001;
                } else if g.rules.mode == Mode::League && g.rules.preparation <= 0. {
                    p.hp = 0;
                    p.wait = -1.;
                }
            }
        }
        let notice = Message::Text(format!("{} входит в игру", member.info.nick));
        self.members.push(member);
        if self.leader.is_none() {
            self.choose_leader();
        }
        if self.game.is_none() {
            self.rebuild(true);
        }
        self.game.as_mut().unwrap().post(notice);
        Ok(())
    }

    pub fn leave(&mut self, id: i32) -> bool {
        let Some(g) = &mut self.game else {
            return false;
        };
        let Some(index) = g.players.iter().position(|p| p.id == id) else {
            return false;
        };
        self.members.retain(|m| m.id != id);
        if self.members.is_empty() {
            self.game = None;
            self.leader = None;
            return true;
        }
        for flag in &mut g.rules.flags {
            if *flag == Some(id) {
                *flag = None;
            }
        }
        let removed = g.players.remove(index);
        g.actors.remove(index);
        if index == 0 {
            // A late arrival may follow AI players in join order. Promote a
            // human without resetting their velocity, ammo or command stream.
            let next = g.players.iter().position(|p| p.id > 0).unwrap();
            let p = g.players.remove(next);
            g.motion = g.drivers.remove(next).motion().clone();
            g.kinds.clone_from(
                &self
                    .members
                    .iter()
                    .find(|m| m.id == p.id)
                    .unwrap()
                    .info
                    .ammo,
            );
            g.view = View::new(&p);
            g.players.insert(0, p);
            let actor = g.actors.remove(next);
            g.actors.insert(0, actor);
        } else {
            g.drivers.remove(index - 1);
        }
        g.focus = 0;
        g.select_ally(0);
        // Index-based local HUD entries no longer refer to the same roster.
        g.feed.clear();
        g.eliminations.clear();
        g.post(Message::Text(format!("{} покидает игру", removed.nick)));
        if self.leader == Some(id) {
            self.choose_leader();
        }
        true
    }

    fn assign_sides(&mut self) {
        let cap = self.capacity() / 2;
        let mut counts = [0usize; 2];
        let mut auto = Vec::new();
        for (i, m) in self.members.iter_mut().enumerate() {
            let team = m.info.team as usize;
            if team < 2 && counts[team] < cap {
                counts[team] += 1;
                m.team = team as u8;
            } else {
                auto.push(i);
            }
        }
        while !auto.is_empty() {
            let i = auto.swap_remove(self.draws.range(0, auto.len() as u32 - 1) as usize);
            let side = self.balanced(counts, true);
            self.members[i].team = side;
            counts[side as usize] += 1;
        }
    }

    fn rebuild(&mut self, lobby: bool) {
        if !lobby && matches!(self.setup.mode, Mode::Assault | Mode::Mega) {
            self.assign_sides();
        }
        let mut g = Training::practice(
            &[],
            Practice {
                team: 0,
                bots: 0,
                ..self.setup
            },
            self.seed.wrapping_add(u64::from(self.serial)),
        );
        g.players.clear();
        g.actors.clear();
        g.tick = self.tick;
        g.lobby = lobby;
        g.mail = Some(Vec::new());
        g.settings.fx = false;
        if lobby {
            g.rules.preparation = 0.;
            if let Some(assault) = &mut g.rules.assault {
                assault.phase = Phase::Normal;
            }
        } else if self.setup.mode != Mode::Assault {
            g.rules.preparation = 3.5;
        }
        for member in &mut self.members {
            member.spawn(&mut g);
        }
        if !lobby {
            let n = self.setup.bots.min(self.capacity() - g.players.len());
            for (i, nick) in BOT_NAMES.iter().take(n).enumerate() {
                let side = self.balanced(totals(&g.players), false);
                let mut bot = Player::new(-1 - i as i32, side, Vec3::ZERO, 0.);
                bot.nick = nick.to_string();
                bot.guns = loadout(i);
                g.players.push(bot);
                g.actors.push(Actor::default());
                g.drivers.push(Driver::Bot(Box::default()));
                g.spawn(g.players.len() - 1);
            }
        }
        self.game = Some(g);
    }

    pub fn start(&mut self, id: i32, serial: u32) -> bool {
        if self.leader != Some(id) || self.serial != serial || self.stage() != Stage::Lobby {
            return false;
        }
        self.serial += 1;
        self.rebuild(false);
        true
    }

    pub fn warmup(&mut self, id: i32, serial: u32) -> bool {
        if self.leader != Some(id) || self.serial != serial || self.stage() != Stage::Play {
            return false;
        }
        self.rebuild(true);
        true
    }

    pub fn submit(&mut self, id: i32, packet: &[u8]) {
        if self.stage() != Stage::End
            && let Some(m) = self.members.iter_mut().find(|m| m.id == id)
        {
            m.commands.accept(packet);
        }
    }

    pub fn latency(&mut self, id: i32, ms: u32) {
        if let Some(g) = &mut self.game
            && let Some(p) = g.players.iter_mut().find(|p| p.id == id)
        {
            p.ping_ms = if p.ping_ms == 0 {
                ms
            } else {
                (p.ping_ms as f64 * 0.65 + ms as f64 * 0.35).round() as u32
            };
        }
    }

    fn participant(&mut self, id: i32, serial: u32) -> Option<(&mut Training, usize)> {
        if serial != self.serial || id <= 0 {
            return None;
        }
        let g = self.game.as_mut()?;
        let i = g.players.iter().position(|p| p.id == id && p.hp > 0)?;
        Some((g, i))
    }

    pub fn build(&mut self, id: i32, serial: u32, action: Action, yaw: f32, pitch: f32) -> bool {
        self.participant(id, serial)
            .is_some_and(|(g, i)| g.build(i, action, yaw, pitch))
    }

    pub fn supply(&mut self, id: i32, serial: u32, request: Request) -> bool {
        self.participant(id, serial)
            .is_some_and(|(g, i)| g.supply_request(i, request))
    }

    pub fn pickup(&mut self, id: i32, serial: u32, item: u32) -> bool {
        self.participant(id, serial)
            .is_some_and(|(g, i)| g.pickup(i, item))
    }

    pub fn deflect(&mut self, id: i32, serial: u32, ball: u64, key: usize) -> bool {
        self.participant(id, serial)
            .is_some_and(|(g, _)| !g.finished() && g.sim.deflect(id, ball, key))
    }

    pub fn step(&mut self) {
        self.tick += 1;
        let Some(g) = &mut self.game else {
            return;
        };
        if g.finished() {
            g.sim.events.clear();
            g.end_left -= DT;
            if g.end_left <= 0. {
                self.rebuild(true);
            }
            return;
        }
        let mut inputs = [Input::default(); MAX_PLAYERS];
        let mut waiting = [false; MAX_PLAYERS];
        let round = g.rules.round;
        for (i, p) in g.players.iter_mut().enumerate() {
            if let Some(m) = self.members.iter_mut().find(|m| m.id == p.id) {
                inputs[i] = m.commands.next_input(p, self.tick);
                waiting[i] = p.hp == 0;
            }
        }
        g.advance(&inputs[..g.players.len()], false);
        for (i, p) in g.players.iter_mut().enumerate() {
            if p.hp > 0
                && (waiting[i] || round != g.rules.round)
                && let Some(m) = self.members.iter_mut().find(|m| m.id == p.id)
            {
                if g.lobby {
                    m.info.equip(p);
                }
                m.commands.reset(p);
            }
        }
    }
}
