//! ENet transport for a single authoritative room. A connection gets its
//! identity from the server and can only submit input for that identity.
use super::{
    Endpoint, endpoint,
    wire::{self, *},
};
use crate::{
    HZ,
    simulation::Event,
    training::{
        Practice,
        replication::Snapshot,
        room::{Room, Stage},
    },
};
use anyhow::{Context, Result};
use rusty_enet::{EventNoRef, Packet, PeerID};
use std::{
    net::{IpAddr, SocketAddr},
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::{Duration, Instant},
};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leadership {
    #[default]
    Local,
    FirstClient,
    Host(IpAddr),
}

impl Leadership {
    fn eligible(self, ip: IpAddr, bind: IpAddr) -> bool {
        let ip = ip.to_canonical();
        match self {
            Self::FirstClient => true,
            Self::Local => ip.is_loopback() || ip == bind.to_canonical(),
            Self::Host(host) => ip == host.to_canonical(),
        }
    }
}

#[derive(Default, Clone, Copy)]
enum Seat {
    #[default]
    Empty,
    Connecting(u32),
    InGame(i32),
}

pub struct Server {
    enet: Endpoint,
    address: SocketAddr,
    seats: Vec<Seat>,
    leadership: Leadership,
    next_id: i32,
    room: Room,
    changed: bool,
}

impl Server {
    /// Keep a requested port exact. Automatic hosting tries the ten ports
    /// used by the original client before asking the OS for a free port.
    pub fn listen(
        ip: IpAddr,
        port: Option<u16>,
        setup: Practice,
        seed: u64,
        leadership: Leadership,
    ) -> Result<Self> {
        let bind = |port| Self::bind(SocketAddr::new(ip, port), setup, seed, leadership);
        if let Some(port) = port {
            return bind(port).with_context(|| format!("Не удалось открыть UDP {port}"));
        }
        for port in super::DEFAULT_PORT..super::DEFAULT_PORT + 10 {
            match bind(port) {
                Err(e)
                    if e.downcast_ref::<std::io::Error>()
                        .is_some_and(|e| e.kind() == std::io::ErrorKind::AddrInUse) =>
                {
                    continue;
                }
                result => return result,
            }
        }
        bind(0)
    }

    pub fn bind(
        address: SocketAddr,
        setup: Practice,
        seed: u64,
        leadership: Leadership,
    ) -> Result<Self> {
        let room = Room::new(setup, seed);
        // Keep a small number of handshake slots free to tell late joiners
        // why a match cannot accept another player.
        let seats = vec![Seat::Empty; room.capacity() + 4];
        let enet = endpoint(address, seats.len())?;
        let address = enet.socket().local_addr()?;
        Ok(Self {
            enet,
            address,
            seats,
            leadership,
            next_id: 2,
            room,
            changed: false,
        })
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// Dedicated and in-game hosts both run independently of render cadence.
    /// Closing the owner channel terminates the worker and releases the port.
    pub fn run(mut self, stop: Receiver<()>) -> Result<()> {
        let period = Duration::from_secs_f64(crate::DT);
        let mut next = Instant::now();
        loop {
            match stop.recv_timeout(next.saturating_duration_since(Instant::now())) {
                Err(RecvTimeoutError::Timeout) => (),
                _ => return Ok(()),
            }
            self.step()?;
            next += period;
            // Do not simulate hours of catch-up after a machine resumes.
            if next.elapsed() > period * 8 {
                next = Instant::now();
            }
        }
    }

    pub fn room(&self) -> &Room {
        &self.room
    }

    fn remove(&mut self, peer: PeerID) {
        if let Seat::InGame(id) = std::mem::take(&mut self.seats[peer.0]) {
            self.changed |= self.room.leave(id);
        }
    }

    fn refuse(&mut self, peer: PeerID, reason: &str) -> Result<()> {
        self.remove(peer);
        let remote = self.enet.peer_mut(peer);
        let info = encode(&Notice::Refused(reason.into()))?;
        if remote.connected() && remote.send(CONTROL, &Packet::reliable(info)).is_ok() {
            remote.disconnect_later(0);
        } else {
            remote.disconnect_now(0);
        }
        Ok(())
    }

    fn connect(&mut self, peer: PeerID, data: u32) -> Result<()> {
        let remote = self.enet.peer_mut(peer);
        remote.set_timeout(16, 3000, 10000);
        remote.set_ping_interval(250);
        if data != VERSION || remote.channel_count() != CHANNELS {
            return self.refuse(peer, "Версии игры не совпадают");
        }
        self.seats[peer.0] = Seat::Connecting(self.room.tick);
        Ok(())
    }

    fn receive(&mut self, peer: PeerID, channel: u8, data: &[u8]) -> Result<()> {
        let seat = self.seats[peer.0];
        if channel == INPUT {
            if let Seat::InGame(id) = seat {
                self.room.submit(id, data);
            }
            return Ok(());
        }
        if channel != CONTROL || data.len() > 1024 {
            return Ok(());
        }
        match (seat, wire::decode(data)) {
            (Seat::Connecting(_), Ok(ClientMessage::Join(info))) => {
                let Some(addr) = self.enet.peer(peer).address() else {
                    return Ok(());
                };
                let leader = self.leadership.eligible(addr.ip(), self.address.ip());
                let id = self.next_id;
                match self.room.join(id, info, leader) {
                    Ok(()) => {
                        self.seats[peer.0] = Seat::InGame(id);
                        self.next_id = id.checked_add(1).unwrap_or(2);
                        self.changed = true;
                    }
                    Err(reason) => self.refuse(peer, &reason.to_string())?,
                }
            }
            (Seat::InGame(id), Ok(ClientMessage::Request { serial, action })) => {
                self.action(id, serial, action)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn action(&mut self, id: i32, serial: u32, action: ActionRequest) -> Result<()> {
        use ActionRequest::*;
        match action {
            Start => self.changed |= self.room.start(id, serial),
            Warmup => self.changed |= self.room.warmup(id, serial),
            Kick(other) => {
                if self.room.leader == Some(id)
                    && serial == self.room.serial
                    && self.room.stage() != Stage::End
                    && id != other
                    && let Some(n) = self
                        .seats
                        .iter()
                        .position(|s| matches!(s,Seat::InGame(p) if *p == other))
                {
                    self.refuse(PeerID(n), "Ведущий исключил вас из матча")?;
                }
            }
            Build(action, yaw, pitch) => {
                self.room.build(id, serial, action, yaw, pitch);
            }
            Pickup(item) => {
                self.room.pickup(id, serial, item);
            }
            Supply(order) => {
                self.room.supply(id, serial, order);
            }
            Deflect(ball, key) => {
                self.room.deflect(id, serial, ball, key);
            }
        }
        Ok(())
    }

    fn poll(&mut self) -> Result<()> {
        // Bound time spent handling bursts so the clock still advances.
        for _ in 0..512 {
            let Some(event) = self.enet.service()? else {
                break;
            };
            match event.no_ref() {
                EventNoRef::Connect { peer, data } => self.connect(peer, data)?,
                EventNoRef::Receive {
                    peer,
                    channel_id,
                    packet,
                } => self.receive(peer, channel_id, packet.data())?,
                EventNoRef::Disconnect { peer, .. } => self.remove(peer),
            }
        }
        for i in 0..self.seats.len() {
            let key = PeerID(i);
            match self.seats[i] {
                Seat::Connecting(at) if self.room.tick - at >= 8 * HZ => {
                    self.refuse(key, "Время подключения истекло")?;
                }
                Seat::InGame(id) if self.room.tick.is_multiple_of(12) => {
                    let rtt = self.enet.peer(key).round_trip_time().as_millis();
                    self.room.latency(id, rtt.min(10000) as u32);
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn send(&mut self, channel: u8, packet: &Packet, only: Option<i32>) {
        for (i, seat) in self.seats.iter().enumerate() {
            if let Seat::InGame(id) = *seat
                && only.is_none_or(|target| target == id)
            {
                // A disconnect while flushing must not end the room.
                let _ = self.enet.peer_mut(PeerID(i)).send(channel, packet);
            }
        }
    }

    fn state(&mut self) -> Result<()> {
        let Some(frame) = Snapshot::capture(&self.room) else {
            return Ok(());
        };
        let raw = encode(&frame)?;
        if self.changed {
            let body = transition(&raw)?;
            for (i, seat) in self.seats.iter().enumerate() {
                if let Seat::InGame(id) = *seat {
                    let mut data = id.to_le_bytes().to_vec();
                    data.extend_from_slice(&body);
                    let _ = self
                        .enet
                        .peer_mut(PeerID(i))
                        .send(TRANSITION, &Packet::reliable(data));
                }
            }
        } else {
            for part in fragments(frame.tick, &raw)? {
                self.send(STATE, &Packet::always_unreliable_unsequenced(part), None);
            }
        }
        Ok(())
    }

    fn notices(&mut self) -> Result<()> {
        let tick = self.room.tick;
        let events = self
            .room
            .game()
            .map(|g| g.sim.events.clone())
            .unwrap_or_default();
        for event in events {
            if matches!(event, Event::TimberDestroyed { .. }) {
                continue;
            }
            let bytes = encode(&Notice::Feedback { tick, event })?;
            if matches!(event, Event::Impact { .. }) {
                self.send(FX, &Packet::always_unreliable_unsequenced(bytes), None);
            } else {
                self.send(CONTROL, &Packet::reliable(bytes), None);
            }
        }
        for (only, message) in self.room.mail() {
            let bytes = encode(&Notice::Feed { tick, message })?;
            self.send(CONTROL, &Packet::reliable(bytes), only);
        }
        Ok(())
    }

    fn phase(&self) -> (Stage, Option<(u32, bool, u8)>) {
        (
            self.room.stage(),
            self.room.game().map(|g| {
                (
                    g.rules.round,
                    g.rules.waiting(),
                    g.arena.district.as_ref().map_or(0, |d| d.active),
                )
            }),
        )
    }

    /// Advance exactly one physics step. Ordinary snapshots run at 30 Hz.
    pub fn step(&mut self) -> Result<()> {
        self.poll()?;
        let before = self.phase();
        self.room.step();
        self.changed |= self.phase() != before;
        if self.changed || self.room.tick.is_multiple_of(2) {
            self.state()?;
        }
        self.changed = false;
        self.notices()?;
        self.enet.flush();
        Ok(())
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        for p in self.enet.connected_peers_mut() {
            p.disconnect_now(0);
        }
    }
}
