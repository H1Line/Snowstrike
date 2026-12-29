//! An interactive connection and, for a local host, the owned server thread.
//! The dedicated server uses the same fixed-step loop without winit or audio.
use crate::interface::{Controls, Overlay};
#[cfg(test)]
mod tests;
use anyhow::{Context, Result, bail, ensure};
use snowstrike::{
    net::{Address, Client, Leadership, Server},
    training::{AUTO_TEAM, Practice, Training, room::Registration},
};
use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs},
    sync::mpsc::{self, Receiver, Sender, TryRecvError},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launch {
    Host { port: Option<u16>, setup: Practice },
    Join(Address),
}

struct LocalServer {
    stop: Sender<()>,
    thread: Option<JoinHandle<Result<()>>>,
}

impl LocalServer {
    fn start(ip: Ipv4Addr, port: Option<u16>, setup: Practice) -> Result<(Self, SocketAddr)> {
        let (ready, result) = mpsc::sync_channel(1);
        let (stop, receiver) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("snowstrike-server".into())
            .spawn(move || {
                let server = match Server::listen(
                    ip.into(),
                    port,
                    setup,
                    crate::match_seed(),
                    Leadership::Host(Ipv4Addr::LOCALHOST.into()),
                ) {
                    Ok(server) => server,
                    Err(error) => {
                        let _ = ready.send(Err(error));
                        return Ok(());
                    }
                };
                if ready.send(Ok(server.address())).is_err() {
                    return Ok(());
                }
                server.run(receiver)
            })?;
        let owner = Self {
            stop,
            thread: Some(thread),
        };
        let address = result
            .recv_timeout(Duration::from_secs(3))
            .context("Не удалось запустить сервер")??;
        Ok((owner, address))
    }
}

impl Drop for LocalServer {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub struct Session {
    client: Option<Client>,
    host: Option<LocalServer>,
    lookup: Option<Receiver<Result<SocketAddr>>>,
    info: Registration,
    started: Instant,
}

fn addresses(port: u16) -> Vec<SocketAddr> {
    let mut list: Vec<_> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|a| match a.ip() {
            IpAddr::V4(ip) if ip.is_private() => Some(SocketAddr::new(ip.into(), port)),
            _ => None,
        })
        .collect();
    list.sort_unstable();
    list.dedup();
    if list.is_empty() {
        list.push(SocketAddr::from((Ipv4Addr::LOCALHOST, port)));
    }
    list
}

impl Session {
    pub fn open(launch: Launch, ui: &mut Overlay) -> Result<Self> {
        Self::open_on(launch, ui, Ipv4Addr::UNSPECIFIED)
    }

    fn open_on(launch: Launch, ui: &mut Overlay, bind: Ipv4Addr) -> Result<Self> {
        let info = Registration {
            nick: ui.identity.nick.clone(),
            team: ui.identity.side.team().unwrap_or(AUTO_TEAM),
            guns: ui.kit.guns.clone(),
            ammo: ui.kit.ammo.clone(),
            gadget: ui.kit.gadget,
        };
        let mut session = Self {
            client: None,
            host: None,
            lookup: None,
            info,
            started: Instant::now(),
        };
        let address = match launch {
            Launch::Host { port, setup } => {
                let (server, bound) = LocalServer::start(bind, port, setup)?;
                session.host = Some(server);
                ui.network.addresses = if bind.is_unspecified() {
                    addresses(bound.port())
                } else {
                    vec![bound]
                };
                ui.network.destination = format!("127.0.0.1:{}", bound.port());
                SocketAddr::from((Ipv4Addr::LOCALHOST, bound.port()))
            }
            Launch::Join(target) => {
                ui.network.destination = target.to_string();
                if let Ok(ip) = target.host.parse() {
                    SocketAddr::new(ip, target.port)
                } else {
                    let (tx, rx) = mpsc::sync_channel(1);
                    thread::Builder::new()
                        .name("snowstrike-dns".into())
                        .spawn(move || {
                            let socket = target
                                .to_socket_addrs()
                                .ok()
                                .and_then(|list| {
                                    list.filter(|a| {
                                        !a.ip().is_unspecified() && !a.ip().is_multicast()
                                    })
                                    .min_by_key(|a| a.is_ipv6())
                                })
                                .context("Не удалось найти сервер");
                            let _ = tx.send(socket);
                        })?;
                    session.lookup = Some(rx);
                    ui.network.looking_up = true;
                    return Ok(session);
                }
            }
        };
        session.client = Some(Client::connect(address, session.info.clone())?);
        Ok(session)
    }

    pub fn step(&mut self, game: &mut Training, controls: &mut Controls) -> Result<()> {
        if let Some(host) = &mut self.host
            && host.thread.as_ref().is_some_and(JoinHandle::is_finished)
        {
            host.thread
                .take()
                .unwrap()
                .join()
                .map_err(|_| anyhow::anyhow!("Ошибка потока сервера"))??;
            bail!("Сервер остановлен");
        }
        if game.online.is_none() {
            let elapsed = self.started.elapsed();
            ensure!(
                elapsed < Duration::from_secs(10),
                "Нет ответа. Проверьте адрес и UDP-порт хоста"
            );
            controls.ui.network.seconds = 10 - elapsed.as_secs();
        }
        if let Some(lookup) = &self.lookup {
            let address = match lookup.try_recv() {
                Ok(address) => address?,
                Err(TryRecvError::Empty) => return Ok(()),
                Err(TryRecvError::Disconnected) => bail!("Не удалось найти сервер"),
            };
            self.lookup = None;
            controls.ui.network.looking_up = false;
            self.client = Some(Client::connect(address, self.info.clone())?);
        }
        let client = self.client.as_mut().context("Нет соединения")?;
        let stage = client.stage();
        client.step(game, controls.sample(game))?;
        if stage != client.stage() {
            controls.change_stage(game);
        }
        Ok(())
    }

    pub fn update_view(&mut self, g: &mut Training, dt: f32) {
        if let Some(client) = &mut self.client {
            client.update_view(g, dt);
        }
    }
}
