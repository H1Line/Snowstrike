use super::*;
use crate::interface::{Button, Page, Side, equipment::Kit};
use glam::vec2;
use snowstrike::{
    DT,
    throws::Kind,
    training::Mode,
    weapons::{Gadget, Gun},
};
use std::net::UdpSocket;
use winit::keyboard::KeyCode::*;

struct Player {
    link: Session,
    controls: Controls,
    game: Training,
}

impl Player {
    fn new(name: &str, side: Side, launch: Launch) -> Result<Self> {
        let mut game = Training::new(&[], false);
        let mut controls = Controls::default();
        let ui = &mut controls.ui;
        ui.show_practice(&mut game);
        ui.identity.nick = name.to_owned();
        ui.identity.side = side;
        ui.kit = Kit::new(&[Gun::Guided], &[Kind::Smoke], Some(Gadget::Turret));
        ui.connect(&mut game, launch);
        let launch = ui.network.launch.take().unwrap();
        let link = Session::open_on(launch, ui, Ipv4Addr::LOCALHOST)?;
        assert!(game.paused);
        Ok(Self {
            link,
            controls,
            game,
        })
    }

    fn tap(&mut self, button: Button) {
        self.controls.button(&mut self.game, button, true);
        self.controls.button(&mut self.game, button, false);
    }

    fn step(&mut self) -> Result<()> {
        self.link.step(&mut self.game, &mut self.controls)?;
        self.link.update_view(&mut self.game, DT as f32);
        Ok(())
    }
}

fn until(mut run: impl FnMut() -> Result<bool>) -> Result<()> {
    let start = Instant::now();
    while !run()? {
        ensure!(
            start.elapsed() < Duration::from_secs(8),
            "Переход не завершился"
        );
        thread::sleep(Duration::from_secs_f64(DT));
    }
    Ok(())
}

#[test]
fn host_and_guest_use_the_interactive_controls_and_release_the_port() -> Result<()> {
    let launch = Launch::Host {
        port: Some(0),
        setup: Practice {
            mode: Mode::Capture,
            bots: 2,
            ..Default::default()
        },
    };
    let mut host = Player::new("Февраль", Side::Azure, launch)?;
    until(|| {
        host.step()?;
        Ok(host.game.lobby)
    })?;
    assert!(host.game.is_leader() && !host.game.paused);
    let address = host.controls.ui.network.addresses[0];
    let join = Launch::Join(Address::parse("localhost", address.port())?);
    let mut guest = Player::new("Снег", Side::Coral, join)?;
    until(|| {
        host.step()?;
        guest.step()?;
        Ok(guest.game.lobby && host.game.players.len() == 2)
    })?;
    assert!(!guest.game.is_leader() && !guest.game.paused);
    assert_eq!(guest.game.players[0].nick, "Снег");
    assert_eq!(guest.game.players[0].team, 0);
    assert_eq!(host.game.players[0].team, 1);
    assert_eq!(guest.game.kinds, [Kind::Snow, Kind::Smoke]);
    assert_eq!(guest.game.players[1].guns.gadget, Some(Gadget::Turret));
    for who in [&mut host, &mut guest] {
        who.tap(Button::Key(Escape));
        assert_eq!(who.controls.ui.page, Page::Online);
    }
    host.tap(Button::Key(ArrowRight));
    guest.tap(Button::Key(ArrowDown));
    guest.tap(Button::Key(Enter));
    assert_eq!(guest.controls.ui.page, Page::Settings);
    let tick = guest.game.tick;
    until(|| {
        host.step()?;
        guest.step()?;
        Ok(guest.game.tick >= tick + 8)
    })?;
    assert!(host.game.lobby && guest.game.paused);
    host.controls.ui.hover(&mut host.game, vec2(410., 449.));
    host.tap(Button::LeftMouse);
    until(|| {
        host.step()?;
        guest.step()?;
        Ok(!guest.game.lobby && !host.game.lobby)
    })?;
    for who in [&host, &guest] {
        assert!(!who.game.paused);
        assert_eq!(who.game.rules.mode, Mode::Capture);
        assert_eq!(who.game.players.len(), 4);
        assert_eq!(who.game.players[0].hand.wind, 0);
    }
    guest.tap(Button::Key(Escape));
    let before = guest.game.rules.preparation;
    until(|| {
        host.step()?;
        guest.step()?;
        Ok(guest.game.rules.preparation < before)
    })?;
    assert!(guest.game.paused);
    host.tap(Button::Key(Escape));
    host.controls.ui.hover(&mut host.game, vec2(420., 355.));
    host.tap(Button::LeftMouse);
    assert!(!host.controls.ui.in_session(&host.game));
    drop(host);
    let _free = UdpSocket::bind(address)?;
    until(|| {
        if let Err(e) = guest.step() {
            guest.controls.disconnected(&mut guest.game, e.to_string());
            return Ok(true);
        }
        Ok(false)
    })?;
    assert!(!guest.controls.ui.in_session(&guest.game));
    assert!(guest.game.paused && guest.game.online.is_none());
    assert!(!guest.controls.ui.network.error.is_empty());
    Ok(())
}

#[test]
fn busy_port_and_timeout_are_reported_without_starting_practice() -> Result<()> {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
    let address = socket.local_addr()?;
    let launch = Launch::Host {
        port: Some(address.port()),
        setup: Practice::default(),
    };
    let error = Player::new("Иней", Side::Auto, launch).err().unwrap();
    assert!(error.to_string().contains(&address.port().to_string()));
    let mut p = Player::new(
        "Иней",
        Side::Auto,
        Launch::Join(Address::parse("127.0.0.1", address.port())?),
    )?;
    p.link.started -= Duration::from_secs(11);
    assert!(p.step().unwrap_err().to_string().contains("Нет ответа"));
    assert!(p.game.paused && p.game.online.is_none());
    Ok(())
}
