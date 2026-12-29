//! Little-endian input records from Networking/session.gd. The client sends
//! only intent. Position, equipment ownership, hits and clocks stay on the host.
use crate::{
    movement::Movement,
    player::{Player, Trigger},
    throws::{Kind, MAX_REWIND},
    training::{Input, SPECIAL},
    weapons::{Arsenal, Slot},
};
use glam::Vec2;
use std::collections::VecDeque;

#[cfg(test)]
mod tests;

pub const RECORD: usize = 36;
pub const HISTORY: usize = 4;
const MAX_QUEUE: usize = 6;
const JUMP: u16 = 1;
const RUN: u16 = 2;
const DUCK: u16 = 4;
const DASH: u16 = 8;
const FIRE: u16 = 16;
const FILL: u16 = 32;
const HELP: u16 = 64;
const CANCEL: u16 = 128;
const TAP: u16 = 256;
const GRAB: u16 = 512;
const PRESS: u16 = 1024;
const HEAL: u16 = 2048;
const RELOAD: u8 = 8;
const HANDS: u8 = 7;
const BLADE: u8 = 13;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Command {
    pub seq: u32,
    pub stamp: u32,
    pub walk: Vec2,
    pub yaw: f64,
    pub pitch: f64,
    pub flags: u16,
    pub item: u8,
    pub action: u8,
}

fn item(guns: &Arsenal, slot: Slot) -> Option<u8> {
    match slot {
        Slot::Hands => Some(HANDS),
        Slot::Blade => Some(BLADE),
        Slot::Gadget => guns.gadget.map(|g| g as u8),
        _ => guns.at(slot).map(|g| g as u8),
    }
}

impl Command {
    pub fn capture(p: &Player, input: Input, seq: u32, stamp: u32) -> Self {
        let mv = input.movement;
        let mut flags = match input.fire {
            Trigger::Up => 0,
            Trigger::Held => FIRE,
            Trigger::Tap => FIRE | TAP,
            Trigger::Cancel => CANCEL,
        };
        for (on, bit) in [
            (mv.jump || mv.jump_pressed, JUMP),
            (mv.jump_pressed, PRESS),
            (mv.duck, DUCK),
            (mv.run, RUN),
            (mv.dash_pressed, DASH),
            (input.heal, HEAL),
            (input.assist || mv.board, HELP),
            (mv.grab_pressed, GRAB),
        ] {
            if on {
                flags |= bit;
            }
        }
        let action = if let Some(kind) = input
            .ammo
            .filter(|&k| k == Kind::Snow || SPECIAL.contains(&k))
        {
            let code = kind as u8;
            code + if code < 6 { 2 } else { 3 }
        } else if input.reload {
            RELOAD
        } else {
            u8::from(mv.grab)
        };
        Self {
            seq,
            stamp,
            walk: mv.wish,
            yaw: p.yaw as f64,
            pitch: p.pitch as f64,
            flags,
            action,
            item: input
                .slot
                .and_then(|s| item(&p.guns, s))
                .or_else(|| item(&p.guns, p.guns.slot))
                .unwrap_or(HANDS),
        }
    }

    pub fn valid(self, last: u32) -> bool {
        self.seq > last
            && self.seq - last < 600
            && self.stamp <= i32::MAX as u32
            && self.walk.is_finite()
            && self.walk.length_squared() < 1.01
            && self.yaw.abs() < 100.
            && self.pitch.abs() <= 1.55
            && self.flags < 4096
            && self.item <= BLADE
            && self.action <= 13
    }

    /// Convert a validated item id back to a physical slot using the current
    /// authoritative kit, including guns exchanged since this packet was sent.
    pub fn input(self, guns: &Arsenal) -> Input {
        let has = |bit| self.flags & bit != 0;
        let ammo = match self.action {
            2 => Some(Kind::Snow),
            3..=7 | 9..=13 => {
                let code = self.action - if self.action < RELOAD { 2 } else { 3 };
                SPECIAL.into_iter().find(|&k| k as u8 == code)
            }
            _ => None,
        };
        Input {
            movement: Movement {
                wish: self.walk,
                run: has(RUN),
                duck: has(DUCK),
                jump: has(JUMP),
                jump_pressed: has(JUMP) && has(PRESS),
                dash_pressed: has(DASH),
                board: has(HELP),
                grab: self.action == 1,
                grab_pressed: has(GRAB),
            },
            fire: if has(CANCEL) {
                Trigger::Cancel
            } else if !has(FIRE) {
                Trigger::Up
            } else if has(TAP) {
                Trigger::Tap
            } else {
                Trigger::Held
            },
            heal: has(HEAL),
            assist: has(HELP),
            ammo,
            slot: Slot::ORDER
                .into_iter()
                .find(|&s| item(guns, s) == Some(self.item)),
            reload: self.action == RELOAD || has(FILL),
            ..Default::default()
        }
    }

    pub fn encode(self) -> [u8; RECORD] {
        let mut data = [0; RECORD];
        data[..4].copy_from_slice(&self.seq.to_le_bytes());
        data[4..8].copy_from_slice(&self.stamp.to_le_bytes());
        data[8..12].copy_from_slice(&self.walk.x.to_le_bytes());
        data[12..16].copy_from_slice(&self.walk.y.to_le_bytes());
        data[16..24].copy_from_slice(&self.yaw.to_le_bytes());
        data[24..32].copy_from_slice(&self.pitch.to_le_bytes());
        data[32..34].copy_from_slice(&self.flags.to_le_bytes());
        data[34] = self.item;
        data[35] = self.action;
        data
    }

    fn decode(data: &[u8; RECORD]) -> Self {
        Self {
            seq: u32::from_le_bytes(data[..4].try_into().unwrap()),
            stamp: u32::from_le_bytes(data[4..8].try_into().unwrap()),
            walk: Vec2::new(
                f32::from_le_bytes(data[8..12].try_into().unwrap()),
                f32::from_le_bytes(data[12..16].try_into().unwrap()),
            ),
            yaw: f64::from_le_bytes(data[16..24].try_into().unwrap()),
            pitch: f64::from_le_bytes(data[24..32].try_into().unwrap()),
            flags: u16::from_le_bytes(data[32..34].try_into().unwrap()),
            item: data[34],
            action: data[35],
        }
    }
}

/// Keep pending predictions for reconciliation. Only the newest four go on the wire.
#[derive(Default)]
pub struct Pending {
    pub(super) commands: VecDeque<Command>,
}

impl Pending {
    pub fn push(&mut self, c: Command) {
        if self.commands.len() >= 100 {
            self.commands.pop_front();
        }
        self.commands.push_back(c);
    }

    pub fn acknowledge(&mut self, ack: u32) {
        while self.commands.front().is_some_and(|c| c.seq <= ack) {
            self.commands.pop_front();
        }
    }

    pub fn packet(&self) -> Vec<u8> {
        self.commands
            .iter()
            .skip(self.commands.len().saturating_sub(HISTORY))
            .flat_map(|&c| c.encode())
            .collect()
    }
}

/// Per-peer server queue from MatchManager/match.gd. Preserve a throw's release
/// angle and one-shot actions while coalescing bursts of continuous movement.
#[derive(Default)]
pub struct Queue {
    queue: VecDeque<Command>,
    current: Command,
    idle: u8,
}

impl Queue {
    pub fn ack(&self) -> u32 {
        self.current.seq
    }

    pub fn reset(&mut self, p: &Player) {
        self.queue.clear();
        self.current = Command::capture(p, Input::default(), self.ack(), 0);
        self.idle = 0;
    }

    pub fn accept(&mut self, data: &[u8]) {
        let (records, tail) = data.as_chunks::<RECORD>();
        if !tail.is_empty() || records.len() > HISTORY {
            return;
        }
        for record in records {
            let c = Command::decode(record);
            if !c.valid(self.queue.back().unwrap_or(&self.current).seq) {
                continue;
            }
            if let Some(old) = self.queue.back() {
                let prior = self.queue.iter().rev().nth(1).unwrap_or(&self.current);
                let release = prior.flags & FIRE != 0 && old.flags & FIRE == 0;
                let action = old.flags & (TAP | GRAB | PRESS | HEAL) != 0
                    || old.action != c.action
                    || old.item != c.item;
                if !release && !action && old.flags == c.flags {
                    self.queue.pop_back();
                }
            }
            if self.queue.len() >= MAX_QUEUE {
                self.queue.pop_front();
            }
            self.queue.push_back(c);
        }
    }

    /// Consume at most one command per tick. The peer cannot choose its rewind
    /// window or keep an old aim stamp while packets are missing.
    pub fn next_input(&mut self, p: &mut Player, tick: u32) -> Input {
        if let Some(command) = self.queue.pop_front() {
            self.current = command;
            self.idle = 0;
        } else {
            self.idle = self.idle.saturating_add(1);
            let cmd = &mut self.current;
            cmd.flags &= !(PRESS | HEAL | DASH | GRAB);
            if cmd.flags & TAP != 0 {
                cmd.flags &= !(TAP | FIRE);
            }
            if cmd.action != 1 {
                cmd.action = 0;
            }
            if self.idle > 12 {
                cmd.flags = CANCEL;
                cmd.action = 0;
                cmd.walk = Vec2::ZERO;
            }
        }
        let cmd = self.current;
        let rtt_ticks = p.ping_ms.saturating_mul(60).div_ceil(1000);
        p.view_age = if self.idle > 0 {
            0
        } else {
            tick.saturating_sub(cmd.stamp)
                .min(rtt_ticks + 8)
                .min(MAX_REWIND as u32) as u8
        };
        if p.hp > 0 {
            p.yaw = cmd.yaw as f32;
            p.pitch = cmd.pitch as f32;
        }
        cmd.input(&p.guns)
    }
}
