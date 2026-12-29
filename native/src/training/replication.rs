//! A validated, authoritative world frame. Static map assets, navigation,
//! bot plans, hit history and server-only rewards stay off the wire.
use super::{
    Driver, Mode, Rules, Training, ammo_order,
    assault::Phase,
    room::{Room, Stage},
};
use crate::{
    arena::{Arena, Map, outskirts::Storm},
    movement::Motion,
    player::{HEAL_CHARGES, HEAL_TICKS, Player, RECOVERY_TICKS, WIND_MAX},
    simulation::{Cloud, Unit},
    throws::{Ball, Kind},
    view::{View, actor::Actor},
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[cfg(test)]
mod tests;

#[derive(Debug, Serialize, Deserialize)]
struct Participant {
    player: Player,
    motion: Motion,
    ack: u32,
    kinds: Vec<Kind>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Sector {
    active: u8,
    previous: Option<u8>,
    evacuating: Option<u8>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Outskirts {
    side: u8,
    storm: Storm,
    timber: Vec<u8>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Snapshot {
    pub tick: u32,
    pub serial: u32,
    pub stage: Stage,
    pub leader: Option<i32>,
    pub map: Map,
    players: Vec<Participant>,
    scores: [u8; 2],
    time: f64,
    remaining: f64,
    rules: Rules,
    sector: Option<Sector>,
    outskirts: Option<Outskirts>,
    units: Vec<Unit>,
    balls: Vec<Ball>,
    clouds: Vec<Cloud>,
}

fn valid_player(p: &Player) -> bool {
    (p.id > 0 || (-19..0).contains(&p.id))
        && p.valid_recovery()
        && p.hand.shots < u32::MAX - 1024
        && p.nick.chars().count() <= 16
        && !p.nick.chars().any(char::is_control)
        && p.position.is_finite()
        && p.position.abs().max_element() <= 2048.
        && p.velocity.is_finite()
        && p.velocity.abs().max_element() <= 1024.
        && p.yaw.is_finite()
        && p.pitch.is_finite()
        && p.team < 2
        && p.hp <= 100
        && p.heals <= HEAL_CHARGES
        && p.heal_ticks <= HEAL_TICKS
        && p.recovery_left <= RECOVERY_TICKS
        && p.hand.wind <= WIND_MAX
        && p.hand.kind != Kind::Shard
        && [p.hand.cooldown, p.cold, p.lemon, p.wait, p.shield, p.rescue]
            .iter()
            .all(|v| v.is_finite())
        && p.guns.valid()
}

impl Snapshot {
    pub fn capture(room: &Room) -> Option<Self> {
        let g = room.game()?;
        let players = g
            .players
            .iter()
            .enumerate()
            .map(|(i, p)| Participant {
                player: p.clone(),
                motion: g.motion_for(i).unwrap().clone(),
                ack: room.ack(p.id).unwrap_or_default(),
                kinds: room
                    .registration(p.id)
                    .map(|info| info.ammo.clone())
                    .unwrap_or_default(),
            })
            .collect();
        Some(Self {
            tick: room.tick,
            serial: room.serial,
            stage: room.stage(),
            leader: room.leader,
            map: g.arena.map,
            players,
            scores: g.scores,
            time: g.time,
            remaining: g.end_left,
            rules: g.rules.clone(),
            sector: g.arena.district.as_ref().map(|d| Sector {
                active: d.active,
                previous: d.previous,
                evacuating: d.evacuating,
            }),
            outskirts: g.arena.outskirts.as_ref().map(|level| Outskirts {
                side: level.side,
                storm: level.storm,
                timber: level.timber.snapshot().to_vec(),
            }),
            units: g.arena.units.clone(),
            balls: g.sim.balls.clone(),
            clouds: g.sim.clouds.clone(),
        })
    }

    fn validate(&self, map: &Arena, local: i32) -> Result<usize> {
        let r = &self.rules;
        ensure!(
            self.map == r.mode.map_for(self.map) && self.map == map.map,
            "Карты не совпадают"
        );
        ensure!(
            self.time.is_finite()
                && self.remaining.is_finite()
                && r.zone.is_finite()
                && r.preparation.is_finite()
                && r.intermission.is_finite()
                && r.bases == self.map.bases(),
            "Неверное состояние режима"
        );
        ensure!(
            (1..=r.mode.max_bots() + 1).contains(&self.players.len()),
            "Неверное число игроков"
        );
        let mut ids = HashSet::new();
        let mut counts = [0; 2];
        for state in &self.players {
            let p = &state.player;
            ensure!(
                ids.insert(p.id) && valid_player(p) && state.motion.valid_on(map),
                "Неверное состояние игрока"
            );
            ensure!(
                p.id < 0 || ammo_order(&state.kinds) == state.kinds,
                "Неверный набор снежков"
            );
            counts[p.team as usize] += 1;
        }
        ensure!(
            counts.into_iter().max().unwrap() <= r.mode.max_bots().div_ceil(2),
            "Команда переполнена"
        );
        ensure!(
            self.leader.is_none_or(|id| id > 0 && ids.contains(&id))
                && r.flags.iter().flatten().all(|id| ids.contains(id)),
            "Участник отсутствует"
        );
        ensure!(
            r.assault.is_some() == (r.mode == Mode::Assault)
                && self.sector.is_some() == r.assault.is_some()
                && r.mega.is_some() == (r.mode == Mode::Mega)
                && self.outskirts.is_some() == r.mega.is_some(),
            "Неверный режим карты"
        );
        if let (Some(sector), Some(a)) = (&self.sector, &r.assault) {
            ensure!(
                sector.active < 4
                    && sector.previous.is_none_or(|s| s < 4)
                    && sector.evacuating.is_none_or(|s| s < 4)
                    && a.remaining.is_finite()
                    && a.hold.is_finite()
                    && a.sites.iter().all(|s| (0.0..=1.0).contains(&s.progress))
                    && !matches!(a.phase,Phase::Finished(t) if t>1),
                "Неверное состояние сектора"
            );
        }
        if let (Some(level), Some(mega)) = (&self.outskirts, &r.mega) {
            ensure!(
                level.side < 4
                    && level.storm.phase <= 4
                    && (20.0..=210.0).contains(&level.storm.radius),
                "Неверная граница метели"
            );
            ensure!(
                mega.loot
                    .items
                    .iter()
                    .all(|item| item.rounds <= item.gun.stats().capacity
                        && item.position.is_finite())
                    && mega.supply.orders.iter().all(|o| o.team < 2
                        && o.charges <= 3
                        && o.time.is_finite()
                        && o.duration.is_finite()
                        && o.position.is_finite()
                        && o.origin.is_finite())
                    && mega.supply.shots.iter().all(|s| s.team < 2
                        && s.time.is_finite()
                        && s.start.is_finite()
                        && s.aim.is_finite()),
                "Неверное состояние доставки"
            );
        }
        let mut units = HashSet::new();
        ensure!(
            self.units.len() <= (r.mode.max_bots() + 1) * 3
                && self.units.iter().all(|u| units.insert(u.id)
                    && u.gadget.is_pod()
                    && u.team < 2
                    && u.position.is_finite()
                    && u.yaw.is_finite()
                    && u.life.is_finite()),
            "Неверное состояние гаджета"
        );
        ensure!(
            self.balls.iter().all(|b| b.shot.team < 2
                && b.position.is_finite()
                && b.velocity.is_finite()
                && b.remaining.is_finite()
                && b.gravity.is_finite()
                && b.valid_lock())
                && self
                    .clouds
                    .iter()
                    .all(|c| c.center.is_finite() && c.remaining.is_finite()),
            "Неверная траектория"
        );
        self.players
            .iter()
            .position(|s| local > 0 && s.player.id == local)
            .context("Игрока нет в составе матча")
    }

    /// Keep the local player first for the camera, equipment and controls.
    /// No part of the old frame changes until all references have been checked.
    pub fn install(mut self, g: &mut Training, local: i32, reset: bool) -> Result<u32> {
        let mut new_map = (g.arena.map != self.map).then(|| Arena::new(self.map));
        let map = new_map.as_mut().unwrap_or(&mut g.arena);
        let index = self.validate(map, local)?;
        if let Some(level) = self.outskirts {
            let dest = map.outskirts.as_mut().unwrap();
            dest.timber.read_snapshot(&level.timber)?;
            dest.side = level.side;
            dest.storm = level.storm;
        }
        if let Some(s) = self.sector {
            map.activate(s.active, s.previous, s.evacuating);
        }
        map.read_units(self.units);
        let focus = g.viewer().id;
        self.players[..=index].rotate_right(1);
        let roster_changed = reset
            || self.players.len() != g.players.len()
            || self
                .players
                .iter()
                .zip(&g.players)
                .any(|(s, p)| s.player.id != p.id);
        let mut actor_list = Vec::new();
        if roster_changed {
            let mut actors = std::mem::take(&mut g.actors);
            for s in &self.players {
                let old = g.players.iter().position(|p| s.player.id == p.id);
                actor_list.push(if !reset && let Some(i) = old {
                    std::mem::take(&mut actors[i])
                } else {
                    Actor::default()
                });
            }
            g.eliminations.clear();
            g.feed.clear();
        }
        let ack = self.players[0].ack;
        g.kinds = std::mem::take(&mut self.players[0].kinds);
        g.drivers.clear();
        g.players.clear();
        for (i, s) in self.players.into_iter().enumerate() {
            if i == 0 {
                g.motion = s.motion;
            } else {
                g.drivers.push(Driver::Human(s.motion));
            }
            g.players.push(s.player);
        }
        if let Some(map) = new_map {
            g.arena = map;
        }
        if roster_changed {
            g.actors = actor_list;
        }
        if reset {
            g.view = View::new(&g.players[0]);
            g.ceremony = None;
            g.wheel = Default::default();
            g.guide = None;
            g.bursts.clear();
            g.hit_left = 0.;
            g.hurt_left = 0.;
            g.sim.events.clear();
        } else if let (Some(old), Some(new)) = (&mut g.rules.mega, &mut self.rules.mega) {
            new.fireworks = std::mem::take(&mut old.fireworks);
        }
        g.teams = None;
        g.travel = 0.;
        g.tick = self.tick;
        g.lobby = self.stage == Stage::Lobby;
        g.scores = self.scores;
        g.time = self.time;
        g.end_left = self.remaining;
        g.rules = self.rules;
        g.sim.balls = self.balls;
        g.sim.clouds = self.clouds;
        g.focus = g
            .players
            .iter()
            .position(|p| p.id == focus)
            .unwrap_or_default();
        g.select_ally(0);
        Ok(ack)
    }

    pub fn round(&self) -> u32 {
        self.rules.round
    }
}
