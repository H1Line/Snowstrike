//! Actual ENet sockets, isolated from the public network and from the user's
//! configured ports. Also run the dedicated process with its own clock.
use anyhow::Result;
use glam::Vec2;
use snowstrike::{
    DT,
    arena::timber::Action,
    movement::Movement,
    net::{ActionRequest, Client, Leadership, Server},
    player::Trigger,
    throws::Kind,
    training::{
        Input, Mode, Practice, Training,
        room::{Registration, Stage},
    },
    weapons::{Gadget, Gun, Slot},
};

struct Participant {
    net: Client,
    game: Training,
}

impl Participant {
    fn join(server: &Server, name: &str, team: u8) -> Result<Self> {
        Self::at(server.address(), name, team)
    }

    fn at(address: std::net::SocketAddr, name: &str, team: u8) -> Result<Self> {
        let info = Registration {
            nick: name.into(),
            team,
            guns: vec![Gun::Icicle, Gun::Guided],
            gadget: Some(Gadget::Turret),
            ammo: vec![Kind::Frag, Kind::Smoke],
        };
        Ok(Self {
            net: Client::connect(address, info)?,
            game: Training::new(&[], false),
        })
    }

    fn step(&mut self, input: Input) -> Result<()> {
        self.net.step(&mut self.game, input)?;
        self.net.update_view(&mut self.game, DT as f32);
        Ok(())
    }

    fn request(&mut self, action: ActionRequest) {
        assert!(self.game.online.as_mut().unwrap().request(action));
    }
}

fn server(mode: Mode, bots: usize) -> Result<Server> {
    Server::bind(
        "127.0.0.1:0".parse()?,
        Practice {
            mode,
            bots,
            ..Default::default()
        },
        787,
        Leadership::Local,
    )
}

#[test]
fn dedicated_executable_hosts_two_local_clients_and_keeps_running_under_pause() -> Result<()> {
    use std::{
        io::{BufRead, BufReader},
        process::{Child, Command, Stdio},
        time::{Duration, Instant},
    };
    struct ServerProcess(Child);
    impl Drop for ServerProcess {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let mut process = ServerProcess(
        Command::new(env!("CARGO_BIN_EXE_snowstrike-server"))
            .args([
                "--bind",
                "127.0.0.1",
                "--port",
                "0",
                "--mode",
                "3",
                "--bots",
                "2",
            ])
            .stdout(Stdio::piped())
            .spawn()?,
    );
    let mut ready = String::new();
    let mut output = BufReader::new(process.0.stdout.take().unwrap());
    output.read_line(&mut ready)?;
    let endpoint = ready
        .split_whitespace()
        .last()
        .expect("UDP endpoint")
        .parse()?;
    let mut a = Participant::at(endpoint, "Иней", 0)?;
    let mut b = Participant::at(endpoint, "Снег", 1)?;
    let start = Instant::now();
    let mut sent = false;
    while start.elapsed() < Duration::from_secs(8) {
        a.step(Input::default())?;
        b.step(Input::default())?;
        if !sent && a.net.id().is_some() && b.net.id().is_some() && a.game.players.len() == 2 {
            let leader = a.game.online.as_ref().unwrap().leader;
            if leader == a.net.id() {
                a.request(ActionRequest::Start)
            } else {
                b.request(ActionRequest::Start)
            }
            b.game.pause(true);
            sent = true;
        }
        if a.net.stage() == Some(Stage::Play)
            && b.net.stage() == Some(Stage::Play)
            && b.game.rules.preparation < 4.7
        {
            break;
        }
        std::thread::sleep(Duration::from_secs_f64(DT));
    }
    assert!(sent);
    assert!(b.game.paused);
    for participant in [&a, &b] {
        assert_eq!(participant.net.stage(), Some(Stage::Play));
        assert_eq!(participant.game.rules.mode, Mode::Assault);
        assert_eq!(participant.game.players.len(), 4);
        assert!(participant.game.rules.preparation < 4.8);
    }
    assert!(process.0.try_wait()?.is_none());
    Ok(())
}

fn advance(server: &mut Server, party: &mut [&mut Participant], count: usize) -> Result<()> {
    for _ in 0..count {
        server.step()?;
        for participant in party.iter_mut() {
            participant.step(Input::default())?;
        }
    }
    Ok(())
}

#[test]
fn two_peers_acknowledge_prediction_and_transfer_control_when_the_host_leaves() -> Result<()> {
    let mut s = server(Mode::Deathmatch, 2)?;
    let mut a = Participant::join(&s, "Январь", 0)?;
    advance(&mut s, &mut [&mut a], 6)?;
    let mut b = Participant::join(&s, "Февраль", 1)?;
    advance(&mut s, &mut [&mut a, &mut b], 6)?;
    assert_eq!(a.net.stage(), Some(Stage::Lobby));
    let leader = a.net.id().unwrap();
    let guest = b.net.id().unwrap();
    assert_ne!(leader, guest);
    for (p, id, other) in [(&a, leader, guest), (&b, guest, leader)] {
        assert_eq!(p.game.players.len(), 2);
        assert_eq!(p.game.players[0].id, id);
        assert_eq!(p.game.players[1].id, other);
        assert_eq!(p.game.online.as_ref().unwrap().leader, Some(leader));
        assert_eq!(p.game.kinds, [Kind::Snow, Kind::Frag, Kind::Smoke]);
        assert_eq!(p.game.players[0].guns.gadget, Some(Gadget::Turret));
    }
    b.request(ActionRequest::Start);
    b.request(ActionRequest::Kick(leader));
    advance(&mut s, &mut [&mut a, &mut b], 6)?;
    assert_eq!(s.room().stage(), Stage::Lobby);
    a.request(ActionRequest::Start);
    advance(&mut s, &mut [&mut a, &mut b], 220)?;
    assert_eq!(s.room().stage(), Stage::Play);
    assert_eq!(a.game.players.len(), 4);
    assert_eq!(a.game.rules.preparation, 0.);
    let old = b.game.players[0].position;
    for _ in 0..18 {
        s.step()?;
        a.step(Input::default())?;
        b.step(Input {
            movement: Movement {
                wish: Vec2::NEG_Y,
                ..Default::default()
            },
            slot: Some(Slot::Hands),
            fire: Trigger::Held,
            ..Default::default()
        })?;
    }
    let host = &s.room().game().unwrap().players[1];
    let predicted = &b.game.players[0];
    assert!(s.room().ack(guest).unwrap() >= 17);
    assert!(host.position.distance(old) > 0.6);
    assert!(predicted.position.distance(host.position) < 0.3);
    assert!(predicted.hand.wind.abs_diff(host.hand.wind) <= 2);
    assert!(predicted.hand.wind >= 16);
    assert_eq!(a.game.players[0].hand.wind, 0);
    advance(&mut s, &mut [&mut a, &mut b], 5)?;
    assert_eq!(b.game.players[0].hand.shots, 1);
    assert_eq!(a.game.players[1].hand.shots, 1);
    b.game.pause(true);
    let time = b.game.time;
    advance(&mut s, &mut [&mut a, &mut b], 6)?;
    assert!(b.game.time < time);
    b.game.pause(false);
    drop(a);
    advance(&mut s, &mut [&mut b], 6)?;
    assert_eq!(s.room().leader, Some(guest));
    assert_eq!(b.game.online.as_ref().unwrap().leader, Some(guest));
    b.request(ActionRequest::Warmup);
    advance(&mut s, &mut [&mut b], 6)?;
    assert_eq!(b.net.stage(), Some(Stage::Lobby));
    assert_eq!(b.game.players.len(), 1);
    drop(b);
    advance(&mut s, &mut [], 4)?;
    assert!(s.room().game().is_none());
    Ok(())
}

#[test]
fn mega_construction_replicates_and_late_join_is_refused_without_disturbing_match() -> Result<()> {
    let mut s = server(Mode::Mega, 0)?;
    let mut a = Participant::join(&s, "Тайга", 0)?;
    let mut b = Participant::join(&s, "Веста", 1)?;
    advance(&mut s, &mut [&mut a, &mut b], 8)?;
    a.request(ActionRequest::Start);
    advance(&mut s, &mut [&mut a, &mut b], 220)?;
    assert_eq!(b.net.stage(), Some(Stage::Play));
    b.step(Input {
        build: Some(Action::Wall),
        ..Default::default()
    })?;
    advance(&mut s, &mut [&mut a, &mut b], 8)?;
    // The host alone stores support links and ownership for collapse and rewards.
    let timber = |g: &Training| {
        g.arena
            .outskirts
            .as_ref()
            .unwrap()
            .timber
            .snapshot()
            .to_vec()
    };
    let host = timber(s.room().game().unwrap());
    assert_eq!(host.len(), 6);
    for p in [&a, &b] {
        assert_eq!(timber(&p.game), host);
    }
    let mut late = Participant::join(&s, "Вьюга", 0)?;
    let error = advance(&mut s, &mut [&mut a, &mut b, &mut late], 8).unwrap_err();
    assert!(error.to_string().contains("Мегабитва"), "{error}");
    advance(&mut s, &mut [&mut a, &mut b], 6)?;
    assert_eq!(a.game.players.len(), 2);
    assert_eq!(a.net.stage(), Some(Stage::Play));
    Ok(())
}

#[test]
fn late_join_replaces_a_bot_and_only_the_leader_can_kick_a_guest() -> Result<()> {
    let mut s = server(Mode::Capture, 9)?;
    let mut host = Participant::join(&s, "Клён", 0)?;
    advance(&mut s, &mut [&mut host], 6)?;
    host.request(ActionRequest::Start);
    advance(&mut s, &mut [&mut host], 6)?;
    assert_eq!(host.game.players.len(), 10);
    let mut other = Participant::join(&s, "Май", 1)?;
    advance(&mut s, &mut [&mut host, &mut other], 6)?;
    assert_eq!(other.net.stage(), Some(Stage::Play));
    assert_eq!(other.game.players.iter().filter(|p| p.id < 0).count(), 8);
    host.request(ActionRequest::Kick(other.net.id().unwrap()));
    let reason = advance(&mut s, &mut [&mut host, &mut other], 6).unwrap_err();
    assert!(reason.to_string().contains("исключил"), "{reason}");
    advance(&mut s, &mut [&mut host], 6)?;
    assert_eq!(host.game.players.len(), 9);
    Ok(())
}
