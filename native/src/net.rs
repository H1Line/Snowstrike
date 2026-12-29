//! Private matches. The server advances the same 60 Hz simulation as practice.
mod address;
mod client;
pub mod command;
mod playback;
mod server;
mod wire;
pub use address::{Address, DEFAULT_PORT};
pub use client::Client;
pub use server::{Leadership, Server};
pub use wire::ActionRequest;

use anyhow::Result;
use rusty_enet::{Host, HostSettings};
use std::net::{SocketAddr, UdpSocket};

type Endpoint = Host<UdpSocket>;

fn endpoint(address: SocketAddr, peers: usize) -> Result<Endpoint> {
    let socket = UdpSocket::bind(address)?;
    let mut enet = Host::new(
        socket,
        HostSettings {
            peer_limit: peers,
            channel_limit: wire::CHANNELS,
            ..Default::default()
        },
    )?;
    enet.socket().set_broadcast(false)?;
    enet.set_maximum_packet_size(270_000)?;
    enet.set_maximum_waiting_data(512 * 1024)?;
    Ok(enet)
}

/// Client-only controls. Requests are delivered reliably independently of
/// the frequent, lossy movement channel.
#[derive(Default)]
pub struct Online {
    pub leader: Option<i32>,
    pending: Vec<ActionRequest>,
}

impl Online {
    pub fn request(&mut self, action: ActionRequest) -> bool {
        if self.pending.len() >= 16 {
            return false;
        }
        self.pending.push(action);
        true
    }
}
