//! An ENet participant. Each accepted frame replaces the world atomically.
//! Commands newer than the acknowledgment are replayed for the local player.
use super::{
    Endpoint,
    command::{Command, Pending},
    endpoint,
    playback::Playback,
    wire::*,
};
use crate::{
    arena::outskirts::Outskirts,
    player::Trigger,
    random::Random,
    simulation::Event,
    throws::Flight,
    training::{
        Input, Message, Training,
        replication::Snapshot,
        room::{Registration, Stage},
    },
    weapons::Slot,
};
use anyhow::{Result, bail, ensure};
use glam::Vec3;
use rusty_enet::{EventNoRef, Packet, PeerID};
use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    time::{Duration, Instant},
};

pub struct Client {
    enet: Endpoint,
    info: Registration,
    received: Instant,
    local: Option<i32>,
    stage: Stage,
    serial: u32,
    since: u32,
    ticks: u32,
    seq: u32,
    pending: Pending,
    frames: Assembler,
    playback: Playback,
    smooth: Vec3,
    confirmed_balls: usize,
    notices: Vec<Notice>,
}

impl Client {
    pub fn connect(address: SocketAddr, info: Registration) -> Result<Self> {
        let any = match address.ip() {
            IpAddr::V4(_) => IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            IpAddr::V6(_) => IpAddr::V6(Ipv6Addr::UNSPECIFIED),
        };
        let mut enet = endpoint(SocketAddr::new(any, 0), 1)?;
        let peer = enet.connect(address, CHANNELS, VERSION)?;
        peer.set_timeout(16, 3000, 10000);
        peer.set_ping_interval(250);
        enet.flush();
        Ok(Self {
            enet,
            info,
            received: Instant::now(),
            local: None,
            stage: Stage::Lobby,
            ticks: 0,
            seq: 0,
            serial: 0,
            since: 0,
            pending: Pending::default(),
            frames: Assembler::default(),
            playback: Playback::default(),
            smooth: Vec3::ZERO,
            confirmed_balls: 0,
            notices: Vec::new(),
        })
    }

    pub fn id(&self) -> Option<i32> {
        self.local
    }

    pub fn last_tick(&self) -> Option<u32> {
        self.playback.last
    }

    pub fn stage(&self) -> Option<Stage> {
        self.local.map(|_| self.stage)
    }

    fn send(&mut self, message: ClientMessage) -> Result<()> {
        self.enet
            .peer_mut(PeerID(0))
            .send(CONTROL, &Packet::reliable(encode(&message)?))?;
        Ok(())
    }

    fn install(&mut self, g: &mut Training, id: i32, frame: Snapshot) -> Result<()> {
        ensure!(self.local.is_none_or(|p| p == id), "Изменился номер игрока");
        let stamp = frame.tick;
        if self.playback.last.is_some_and(|last| stamp <= last) {
            return Ok(());
        }
        let phase =
            self.local.is_none() || self.stage != frame.stage || self.serial != frame.serial;
        let reset = phase || g.rules.round != frame.round();
        let old = g.players[0].position + self.smooth;
        let hp = g.players[0].hp;
        let warp = g.players[0].warp_count;
        let (serial, stage, leader) = (frame.serial, frame.stage, frame.leader);
        let ack = frame.install(g, id, reset)?;
        self.received = Instant::now();
        self.frames.discard_through(stamp);
        self.stage = stage;
        self.serial = serial;
        self.local = Some(id);
        if reset {
            self.since = stamp;
        }
        let link = g.online.get_or_insert_with(Default::default);
        link.leader = leader;
        self.playback
            .record(&g.players[1..], stamp, self.ticks, reset);
        self.confirmed_balls = g.sim.balls.len();
        self.pending.acknowledge(ack);
        let fresh = reset || (hp == 0 && g.players[0].hp > 0) || warp != g.players[0].warp_count;
        if fresh {
            link.pending.clear();
            self.pending.commands.clear();
        } else if self.stage != Stage::End {
            for &cmd in &self.pending.commands {
                predict(g, cmd, self.confirmed_balls);
            }
        }
        let delta = old - g.players[0].position;
        self.smooth = if fresh || delta.length_squared() > 9. {
            Vec3::ZERO
        } else {
            delta
        };
        Ok(())
    }

    fn receive(&mut self, g: &mut Training, channel: u8, data: &[u8]) -> Result<()> {
        match channel {
            TRANSITION => {
                let (id, raw) = read_transition(data)?;
                self.install(g, id, decode(&raw)?)?;
            }
            STATE => {
                if let Some(id) = self.local
                    && let Some((stamp, raw)) = self.frames.receive(data, self.playback.last)?
                {
                    let frame: Snapshot = decode(&raw)?;
                    ensure!(frame.tick == stamp, "Не совпадают номера состояния");
                    self.install(g, id, frame)?;
                }
            }
            CONTROL | FX => {
                ensure!(data.len() <= 2048, "Слишком длинное сообщение");
                let notice = decode(data)?;
                if let Notice::Refused(reason) = notice {
                    bail!(
                        "{}",
                        reason
                            .chars()
                            .filter(|c| !c.is_control())
                            .take(120)
                            .collect::<String>()
                    );
                }
                if self.notices.len() < 512 {
                    self.notices.push(notice);
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn deliver(&mut self, g: &mut Training) {
        let Some(last) = self.playback.last else {
            return;
        };
        // Signals travel on separate channels. Wait for the corresponding
        // frame so names, life counters and hit indicators agree.
        for notice in self.notices.extract_if(.., |n| match n {
            Notice::Feedback { tick, .. } | Notice::Feed { tick, .. } => *tick <= last,
            Notice::Refused(_) => true,
        }) {
            match notice {
                Notice::Feedback { tick, event } if tick >= self.since => match event {
                    Event::Impact { contact, .. } if !contact.point.is_finite() => continue,
                    Event::Salvo { center, team } if team > 1 || !center.is_finite() => continue,
                    _ => g.show_event(event),
                },
                Notice::Feed { tick, message } if tick >= self.since => match &message {
                    Message::Text(s) if s.len() <= 512 && !s.chars().any(char::is_control) => {
                        g.post(message)
                    }
                    Message::Storm { .. } | Message::Delivery(_) | Message::Horn => g.post(message),
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn poll(&mut self, g: &mut Training) -> Result<()> {
        for _ in 0..1024 {
            let Some(event) = self.enet.service()? else {
                break;
            };
            match event.no_ref() {
                EventNoRef::Connect { .. } => self.send(ClientMessage::Join(self.info.clone()))?,
                EventNoRef::Receive {
                    channel_id, packet, ..
                } => self.receive(g, channel_id, packet.data())?,
                EventNoRef::Disconnect { .. } => bail!("Соединение с сервером потеряно"),
            }
        }
        self.deliver(g);
        ensure!(
            self.received.elapsed() < Duration::from_secs(10),
            "Сервер не отвечает"
        );
        Ok(())
    }

    /// Keep servicing the room under the pause menu without holding any input.
    pub fn step(&mut self, g: &mut Training, mut input: Input) -> Result<()> {
        g.sim.events.clear();
        self.ticks += 1;
        self.poll(g)?;
        if let Some(link) = &mut g.online
            && self.local.is_some()
        {
            for action in link.pending.drain(..) {
                self.send(ClientMessage::Request {
                    serial: self.serial,
                    action,
                })?;
            }
        }
        if self.local.is_some() && self.stage != Stage::End {
            if g.paused || g.players[0].hp == 0 {
                input = Input {
                    fire: Trigger::Cancel,
                    ..Default::default()
                };
            }
            g.local_view(input.look);
            if g.wheel.open() {
                input.fire = Trigger::Cancel;
                input.movement.grab_pressed = false;
                g.motion.transit.clear_input();
            }
            if let Some(action) = input.build {
                let p = &g.players[0];
                self.send(ClientMessage::Request {
                    serial: self.serial,
                    action: ActionRequest::Build(action, p.yaw, p.pitch),
                })?;
            }
            self.seq += 1;
            let stamp = self.playback.tick.round().max(0.) as u32;
            let cmd = Command::capture(&g.players[0], input, self.seq, stamp);
            self.pending.push(cmd);
            self.enet
                .peer_mut(PeerID(0))
                .send(INPUT, &Packet::always_unreliable(self.pending.packet()))?;
            predict(g, cmd, self.confirmed_balls);
            g.trace();
        }
        self.enet.flush();
        Ok(())
    }

    pub fn update_view(&mut self, g: &mut Training, dt: f32) {
        if self.local.is_none() {
            return;
        }
        self.playback.advance(&mut g.players[1..], dt);
        let rate = (28. - g.players[0].ping_ms as f32 * 0.09).clamp(10., 28.);
        self.smooth *= (-dt * rate).exp();
        g.update_view(dt);
        if g.focus() == 0 && !g.finished() {
            g.view.camera.eye += self.smooth;
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.enet.peer_mut(PeerID(0)).disconnect_now(0);
    }
}

fn predict(g: &mut Training, cmd: Command, confirmed: usize) {
    let p = &mut g.players[0];
    if p.hp == 0 || g.rules.waiting() {
        return;
    }
    let input = cmd.input(&p.guns);
    p.yaw = cmd.yaw as f32;
    p.pitch = cmd.pitch as f32;
    let previous = p.guns.slot;
    p.equip_slot(input.heal, input.slot, input.reload, input.ammo);
    if p.guns.slot != previous {
        g.wheel = Default::default();
    }
    if g.wheel.open() || p.guns.firearm().is_none() {
        g.view.cancel_aim();
    }
    let prior = p.position;
    g.motion.tick(p, &g.arena, input.movement);
    if let Some(d) = &g.arena.district {
        d.restrict(p, &mut g.motion, prior);
    } else if g.arena.outskirts.is_some() {
        p.position = Outskirts::restrict(p.position);
    }
    // Local projectiles are visual. Only the server can apply damage, change
    // cover or award loot. Replaying a command must reproduce its spread.
    p.view_age = 0;
    if p.guns.slot == Slot::Blade
        && matches!(input.fire, Trigger::Held | Trigger::Tap)
        && p.hand.cooldown <= 0.
    {
        p.shield = 0.;
        p.hand.cooldown = 0.55;
        p.hand.shots += 1;
    } else {
        p.fire(
            input.fire,
            &mut Random::new(u64::from(cmd.seq)),
            &mut g.sim.balls,
        );
    }
    g.sim
        .balls
        .extract_if(confirmed.., |ball| {
            ball.step(&g.arena, &g.players) != Flight::Flying
        })
        .for_each(drop);
}
