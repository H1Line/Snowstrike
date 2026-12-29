mod audio;
mod interface;
mod preferences;
mod render;
mod session;

use std::{
    path::PathBuf,
    sync::Arc,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, bail, ensure};
use glam::vec2;
use snowstrike::{
    DT,
    arena::Map,
    bots::Difficulty,
    net::{Address, DEFAULT_PORT},
    throws::Kind,
    training::{AUTO_TEAM, Input, Mode, Practice, SPECIAL, Settings, Training},
    weapons::{Arsenal, Gadget, Gun},
};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{DeviceEvent, DeviceId, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::PhysicalKey,
    window::{CursorGrabMode, Fullscreen, Window, WindowId},
};

use interface::{Button, Controls, Identity, Overlay, virtual_position};
use preferences::Preferences;
use render::Renderer;
use session::{Launch, Session};

const USAGE: &str = "Snowstrike
  Без параметров            Открыть меню тренировки
  --windowed                Открыть в окне 1280 × 720
  --volatile                Не загружать и не сохранять настройки
  --host                    Создать сетевой матч на этом компьютере
  --join АДРЕС              Присоединиться к матчу, например 127.0.0.1:28998
  --port N                  UDP-порт для --host или --join, по умолчанию 28998
  --bots N                  Тренировка, 0–9 ботов, в Мегабитве 0–19 (по умолчанию 3)
  --map N                   0 — Courtyard, 1 — Frost Station, 2 — Snow Fortress, 3 — парк,
                            4 — Микрорайон, 5 — Окраина
  --mode N                  0 — превосходство, 1 — захват, 2 — заморозка, 3 — наступление,
                            4 — лига, 5 — Мегабитва
                            Наступление выбирает Микрорайон, Мегабитва — Окраину
  --difficulty N            0 — лёгкий, 1 — средний, 2 — эксперт
  --lane                    Неподвижная мишень
  --moving                  Движущаяся мишень
  --guns 8,9                Основное (1, 3–6, 8) и вторичное (0, 2, 9) оружие
  --gadget N                10 — ракетница, 11 — турель, 12 — снежная крепость
  --ammo 1,3,4,6,7          До пяти особых типов (1, 3–10)
  --shot FILE [--frame N]   Сохранить в PNG кадр броска или тренировки с --bots
                            (по умолчанию кадр 30)";

#[derive(Default)]
struct Options {
    launch: Option<Launch>,
    shot: Option<PathBuf>,
    frame: Option<u32>,
    windowed: bool,
    volatile: bool,
    bots: Option<usize>,
    mode: Option<Mode>,
    map: Option<Map>,
    difficulty: Option<Difficulty>,
    lane: bool,
    moving: bool,
    guns: Vec<Gun>,
    gadget: Option<Gadget>,
    ammo: Vec<Kind>,
}

impl Options {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut result = Self::default();
        let mut host = false;
        let mut join = None;
        let mut port = None;
        while let Some(arg) = args.next() {
            let mut value = || {
                args.next()
                    .with_context(|| format!("Для {arg} нужно значение"))
            };
            match arg.as_str() {
                "--host" => host = true,
                "--join" => join = Some(value()?),
                "--port" => port = Some(value()?.parse::<u16>().context("UDP-порт")?),
                "--windowed" => result.windowed = true,
                "--volatile" => result.volatile = true,
                "--bots" => {
                    result.bots = Some(value()?.parse::<usize>().context("Количество ботов")?);
                }
                "--map" => {
                    let id = value()?.parse::<usize>().context("Номер карты")?;
                    result.map = Some(
                        *Map::ALL
                            .get(id)
                            .with_context(|| format!("Карта {id} недоступна в тренировке"))?,
                    );
                }
                "--mode" => {
                    let id = value()?.parse::<u8>().context("Номер режима")?;
                    result.mode = Some(
                        Mode::ALL
                            .into_iter()
                            .find(|&mode| mode as u8 == id)
                            .with_context(|| format!("Режим {id} недоступен в тренировке"))?,
                    );
                }
                "--difficulty" => {
                    result.difficulty = Some(match value()?.as_str() {
                        "0" => Difficulty::Easy,
                        "1" => Difficulty::Medium,
                        "2" => Difficulty::Expert,
                        _ => bail!("Уровень сложности должен быть 0, 1 или 2"),
                    });
                }
                "--lane" => result.lane = true,
                "--moving" => result.moving = true,
                "--shot" => result.shot = Some(value()?.into()),
                "--frame" => result.frame = Some(value()?.parse().context("Номер кадра")?),
                "--guns" => {
                    for id in value()?.split(',') {
                        let n = id.parse::<u8>().context("Номер оружия")?;
                        let gun = Gun::ALL
                            .into_iter()
                            .find(|&g| g as u8 == n)
                            .with_context(|| format!("Нет снегомёта {n}"))?;
                        ensure!(
                            !result.guns.iter().any(|g| g.slot() == gun.slot()),
                            "В каждом слоте может быть только один снегомёт"
                        );
                        result.guns.push(gun);
                    }
                }
                "--gadget" => {
                    ensure!(result.gadget.is_none(), "Выберите один гаджет");
                    let id = value()?.parse::<u8>().context("Номер гаджета")?;
                    result.gadget = Some(
                        Gadget::ALL
                            .into_iter()
                            .find(|&g| g as u8 == id)
                            .with_context(|| format!("Нет гаджета {id}"))?,
                    );
                }
                "--ammo" => {
                    for id in value()?.split(',') {
                        let n = id.parse::<u8>().context("Номер боеприпаса")?;
                        let kind = SPECIAL
                            .iter()
                            .copied()
                            .find(|&k| k as u8 == n)
                            .with_context(|| format!("Нет особого боеприпаса {n}"))?;
                        ensure!(!result.ammo.contains(&kind), "Тип {n} уже выбран");
                        ensure!(result.ammo.len() < 5, "Не более пяти особых типов");
                        result.ammo.push(kind);
                    }
                }
                _ => bail!("Неизвестный параметр {arg}\n{USAGE}"),
            }
        }
        ensure!(
            result.frame.is_none() || result.shot.is_some(),
            "--frame требует --shot"
        );
        if let (Some(map), Some(mode)) = (result.map, result.mode) {
            ensure!(
                mode.map_for(map) == map,
                "Карта «{}» недоступна в режиме «{}»",
                map.title(),
                mode.title()
            );
        } else if let Some(map) = result.map {
            result.mode = Mode::required_by(map);
        }
        let max = result.mode.unwrap_or_default().max_bots();
        ensure!(
            result.bots.is_none_or(|n| n <= max),
            "В этом режиме можно выбрать от 0 до {max} ботов"
        );
        ensure!(!result.lane || !result.moving, "Выберите один режим мишени");
        ensure!(
            !(result.lane || result.moving)
                || (result.bots.is_none()
                    && result.difficulty.is_none()
                    && result.mode.is_none()
                    && result.map.is_none()),
            "Параметры матча недоступны в режиме мишени"
        );
        ensure!(
            result.shot.is_none()
                || result.bots.is_some()
                || (!result.moving
                    && result.ammo.is_empty()
                    && result.guns.is_empty()
                    && result.gadget.is_none()
                    && result.mode.is_none()
                    && result.map.is_none()
                    && result.difficulty.is_none()),
            "Для контрольного броска нужны неподвижная мишень и исходное снаряжение"
        );
        ensure!(
            result.frame.is_none_or(|n| n <= 54000),
            "Кадр за пределами матча"
        );
        ensure!(
            port.is_none() || host || join.is_some(),
            "Укажите --host или --join вместе с --port"
        );
        ensure!(port != Some(0), "Порт должен быть от 1 до 65535");
        if host || join.is_some() {
            ensure!(
                !result.lane && !result.moving && result.shot.is_none(),
                "Сетевой матч нельзя совместить с мишенью или контрольным кадром"
            );
            result.launch = Some(if let Some(raw) = join {
                ensure!(
                    !host
                        && result.map.is_none()
                        && result.mode.is_none()
                        && result.bots.is_none()
                        && result.difficulty.is_none(),
                    "Параметры сетевого матча задаёт ведущий"
                );
                Launch::Join(Address::parse(&raw, port.unwrap_or(DEFAULT_PORT))?)
            } else {
                let mode = result.mode.unwrap_or(if result.map.is_some() {
                    Mode::Deathmatch
                } else {
                    Mode::Assault
                });
                Launch::Host {
                    port,
                    setup: Practice {
                        mode,
                        map: mode.map_for(result.map.unwrap_or(Map::Courtyard)),
                        bots: result.bots.unwrap_or_default(),
                        difficulty: result.difficulty.unwrap_or_default(),
                        team: AUTO_TEAM,
                    },
                }
            });
        }
        Ok(result)
    }

    fn start(&self, seed: u64, identity: &Identity) -> Training {
        let mut game = if self.lane || self.moving || self.launch.is_some() {
            Training::new(&self.ammo, self.moving)
        } else {
            let mut setup = Practice::default();
            setup.bots = if self.show_setup() {
                0
            } else {
                self.bots.unwrap_or(setup.bots)
            };
            setup.difficulty = self.difficulty.unwrap_or(setup.difficulty);
            setup.team = identity.side.team().unwrap_or(AUTO_TEAM);
            setup.mode = self.mode.unwrap_or(setup.mode);
            setup.map = self.map.unwrap_or(setup.map);
            let mut practice = Training::practice(&self.ammo, setup, seed);
            practice.players[0].nick.clone_from(&identity.nick);
            practice
        };
        game.players[0].guns =
            Arsenal::from_guns(self.guns.iter().copied()).with_gadget(self.gadget);
        game
    }

    fn show_setup(&self) -> bool {
        self.launch.is_none()
            && !self.lane
            && !self.moving
            && self.shot.is_none()
            && self.bots.is_none()
            && self.mode.is_none()
            && self.map.is_none()
            && self.difficulty.is_none()
    }

    fn capture(&self, frame: u32) -> Training {
        if self.bots.is_none() {
            return Training::staged(frame);
        }
        let mut game = self.start(19898, &Identity::default());
        for _ in 0..frame {
            game.step(Input::default());
            game.update_view(DT as f32);
        }
        game
    }
}

fn match_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
}

fn main() -> Result<()> {
    if std::env::args()
        .skip(1)
        .any(|a| matches!(a.as_str(), "-h" | "--help"))
    {
        println!("{USAGE}");
        return Ok(());
    }
    let mut opts = Options::parse(std::env::args().skip(1))?;
    if let Some(path) = &opts.shot {
        let frame = opts.frame.unwrap_or(30);
        let game = opts.capture(frame);
        let mut renderer = pollster::block_on(Renderer::new(None))?;
        renderer.draw(&game, &Overlay::default())?;
        renderer
            .save_png(path)
            .context("Не удалось сохранить кадр")?;
        if let Some(count) = opts.bots {
            println!(
                "Кадр {frame} · ботов {count} · счёт {}–{}",
                game.scores[0], game.scores[1]
            );
        } else {
            println!(
                "Кадр {frame} · замах {} · ОЗ цели {}",
                game.players[0].hand.wind, game.players[1].hp
            );
        }
        return Ok(());
    }
    let mut settings = Settings::default();
    let mut controls = Controls::default();
    let preferences = Preferences::open(
        &mut settings,
        &mut controls.ui,
        opts.volatile,
        opts.windowed,
    );
    if opts.guns.is_empty() {
        opts.guns.clone_from(&controls.ui.kit.guns);
    }
    if opts.ammo.is_empty() {
        opts.ammo.clone_from(&controls.ui.kit.ammo);
    }
    opts.gadget = opts.gadget.or(controls.ui.kit.gadget);
    let mut game = opts.start(match_seed(), &controls.ui.identity);
    game.settings = settings;
    if let Some(launch) = opts.launch.take() {
        controls.ui.show_practice(&mut game);
        controls.ui.connect(&mut game, launch);
    } else if opts.show_setup() {
        controls.ui.show_practice(&mut game);
    }
    let mut app = Client {
        session: None,
        game,
        controls,
        preferences,
        screen: None,
        error: None,
        last: Instant::now(),
        accumulated: 0.,
    };
    EventLoop::new()?.run_app(&mut app)?;
    if let Some(error) = app.error {
        return Err(error);
    }
    Ok(())
}

struct Screen {
    window: Arc<Window>,
    renderer: Renderer,
    audio: Option<audio::Audio>,
    fullscreen: bool,
    focused: bool,
    captured: bool,
}

fn fullscreen(enabled: bool) -> Option<Fullscreen> {
    enabled.then_some(Fullscreen::Borderless(None))
}

impl Screen {
    fn new(event_loop: &ActiveEventLoop, game: &Training) -> Result<Self> {
        let full = game.settings.fullscreen;
        let attributes = Window::default_attributes()
            .with_title("Snowstrike")
            .with_inner_size(PhysicalSize::new(1280, 720))
            .with_fullscreen(fullscreen(full));
        let window = Arc::new(event_loop.create_window(attributes)?);
        let renderer = pollster::block_on(Renderer::new(Some(window.clone())))?;
        let audio = audio::Audio::open(game.settings.volume)
            .map_err(|error| {
                eprintln!("Звук недоступен · {error:#}");
            })
            .ok();
        let mut screen = Self {
            window,
            renderer,
            audio,
            fullscreen: full,
            // X11 and Windows may send an initial unfocused notification
            // before the new window is activated. Only pause on a real loss.
            focused: false,
            captured: false,
        };
        screen.sync(game, false)?;
        Ok(screen)
    }

    fn sync(&mut self, game: &Training, overlay_open: bool) -> Result<()> {
        if self.fullscreen != game.settings.fullscreen {
            self.fullscreen = game.settings.fullscreen;
            self.window.set_fullscreen(fullscreen(self.fullscreen));
        }
        let capture = self.focused && !game.paused && !game.finished() && !overlay_open;
        if self.captured != capture {
            if capture {
                self.window
                    .set_cursor_grab(CursorGrabMode::Locked)
                    .or_else(|_| self.window.set_cursor_grab(CursorGrabMode::Confined))
                    .context("Не удалось захватить указатель мыши")?;
            } else {
                self.window.set_cursor_grab(CursorGrabMode::None)?;
            }
            self.window.set_cursor_visible(!capture);
            self.captured = capture;
        }
        Ok(())
    }
}

struct Client {
    session: Option<Session>,
    game: Training,
    controls: Controls,
    preferences: Preferences,
    screen: Option<Screen>,
    error: Option<anyhow::Error>,
    last: Instant,
    accumulated: f64,
}

impl Client {
    fn fail(&mut self, event_loop: &ActiveEventLoop, error: anyhow::Error) {
        self.error = Some(error);
        event_loop.exit();
    }

    fn event(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) -> Result<()> {
        let Some(screen) = &mut self.screen else {
            return Ok(());
        };
        let controls = &mut self.controls;
        let game = &mut self.game;
        let paused = game.paused;
        let redraw = matches!(event, WindowEvent::RedrawRequested);
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => screen.renderer.resize(size.width, size.height),
            WindowEvent::Focused(focused) => {
                if screen.focused && !focused {
                    controls.unfocus(game);
                }
                screen.focused = focused;
            }
            WindowEvent::CursorMoved { position, .. } if !screen.captured => {
                let size = screen.window.inner_size();
                let cursor = virtual_position(
                    size.width,
                    size.height,
                    vec2(position.x as f32, position.y as f32),
                );
                controls.ui.hover(game, cursor);
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } if screen.focused => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    if event.state.is_pressed()
                        && controls.ui.editing
                        && let Some(s) = event.text
                    {
                        controls.ui.type_text(&s);
                    }
                    if !event.repeat {
                        controls.button(game, Button::Key(key), event.state.is_pressed());
                    }
                }
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if screen.focused => {
                controls.button(game, Button::LeftMouse, state.is_pressed());
            }
            WindowEvent::MouseInput {
                button: MouseButton::Right,
                state,
                ..
            } if screen.focused => {
                controls.right_mouse(game, state.is_pressed());
            }
            WindowEvent::MouseInput {
                button: MouseButton::Middle,
                state,
                ..
            } if screen.focused && state.is_pressed() => {
                controls.middle_mouse(game);
            }
            WindowEvent::MouseWheel { delta, .. } if screen.focused => {
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32,
                };
                controls.scroll(game, dy);
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let elapsed = (now - self.last).as_secs_f64().min(DT * 8.);
                self.last = now;
                let size = screen.window.inner_size();
                if let Some(launch) = controls.ui.network.launch.take() {
                    match Session::open(launch, &mut controls.ui) {
                        Ok(session) => self.session = Some(session),
                        Err(error) => controls.disconnected(game, error.to_string()),
                    }
                }
                let visible = size.width != 0 && size.height != 0;
                if !visible && self.session.is_none() {
                    return Ok(());
                }
                if !game.paused || self.session.is_some() {
                    self.accumulated += elapsed;
                    while self.accumulated >= DT {
                        if let Some(session) = &mut self.session {
                            if let Err(error) = session.step(game, controls) {
                                controls.disconnected(game, error.to_string());
                                self.session = None;
                                self.accumulated = 0.;
                                break;
                            }
                        } else {
                            game.step(controls.sample(game));
                        }
                        if let Some(audio) = &mut screen.audio
                            && (self.session.is_none() || game.online.is_some())
                        {
                            audio.tick(game);
                        }
                        self.accumulated -= DT;
                    }
                    if let Some(session) = &mut self.session {
                        session.update_view(game, elapsed as f32);
                    } else {
                        game.update_view(elapsed as f32);
                    }
                    controls.ui.delivery.update(game);
                }
                if visible {
                    screen.renderer.draw(game, &controls.ui)?;
                }
                if visible && (!game.paused || self.session.is_some()) {
                    screen.window.request_redraw();
                }
            }
            _ => return Ok(()),
        }
        if !redraw {
            if self.session.is_some() && !controls.ui.in_session(game) {
                self.session = None;
            }
            let click = std::mem::take(&mut controls.ui.clicked);
            if let Some(audio) = &screen.audio {
                audio.settings(game.settings.volume, click);
            }
            self.preferences.sync(&game.settings, &controls.ui);
        }
        if controls.ui.exit {
            event_loop.exit();
            return Ok(());
        }
        if paused != game.paused {
            self.last = Instant::now();
            self.accumulated = 0.;
        }
        screen.sync(game, controls.ui.delivery.open())?;
        if !redraw && (game.paused || paused) {
            screen.window.request_redraw();
        }
        Ok(())
    }
}

impl ApplicationHandler for Client {
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // An occluded window may receive no redraw events on Windows. The
        // client's ENet socket must still be serviced while minimised.
        if self.session.is_some() {
            if self.last.elapsed().as_secs_f64() >= DT
                && let Err(error) = self.event(event_loop, WindowEvent::RedrawRequested)
            {
                self.fail(event_loop, error);
                return;
            }
            event_loop.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(
                self.last + std::time::Duration::from_secs_f64(DT),
            ));
        } else {
            event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.screen.is_some() {
            return;
        }
        match Screen::new(event_loop, &self.game) {
            Ok(screen) => {
                self.last = Instant::now();
                screen.window.request_redraw();
                self.screen = Some(screen);
            }
            Err(error) => self.fail(event_loop, error),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if let Err(error) = self.event(event_loop, event) {
            self.fail(event_loop, error);
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta: (x, y) } = event
            && let Some(screen) = &self.screen
            && screen.captured
        {
            let size = screen.window.inner_size();
            let scale = interface::viewport(size.width, size.height).1.x / snowstrike::view::VIEW.x;
            if scale > 0. {
                self.controls
                    .motion(&mut self.game, vec2(x as f32, y as f32) / scale);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(flags: &str) -> Result<Options> {
        Options::parse(flags.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn network_launch_selects_a_room_or_endpoint_and_rejects_conflicting_options() {
        let launch = parse("--host --bots 19 --mode 5 --port 29001 --difficulty 2").unwrap();
        assert!(!launch.show_setup());
        assert_eq!(
            launch.launch,
            Some(Launch::Host {
                port: Some(29001),
                setup: Practice {
                    map: Map::Outskirts,
                    mode: Mode::Mega,
                    bots: 19,
                    difficulty: Difficulty::Expert,
                    team: AUTO_TEAM
                }
            })
        );
        assert!(matches!(
            parse("--host").unwrap().launch,
            Some(Launch::Host {
                port: None,
                setup: Practice {
                    map: Map::District,
                    mode: Mode::Assault,
                    bots: 0,
                    ..
                }
            })
        ));
        let join = parse("--join [::1]:32000 --port 31999").unwrap();
        assert!(!join.show_setup());
        assert_eq!(
            join.launch,
            Some(Launch::Join(Address::parse("::1", 32000).unwrap()))
        );
        for args in [
            "--port 1",
            "--host --port 0",
            "--host --shot net.png",
            "--host --join localhost",
            "--join localhost --map 3",
            "--host --lane",
            "--join localhost --difficulty 0",
            "--join 127.0.0.1 --bots 0",
            "--join 0.0.0.0",
            "--join localhost --mode 3",
            "--join 127.0.0.1:65536",
        ] {
            assert!(parse(args).is_err(), "{args}");
        }
    }

    #[test]
    fn direct_match_and_capture_flags_skip_the_setup_menu() {
        for flags in ["", "--volatile --windowed", "--ammo 3,8"] {
            assert!(parse(flags).unwrap().show_setup());
        }
        for flags in [
            "--moving",
            "--lane",
            "--shot menu.png",
            "--bots 0",
            "--difficulty 2",
        ] {
            assert!(!parse(flags).unwrap().show_setup());
        }
    }

    #[test]
    fn capture_keeps_the_original_throw_unless_bots_are_explicit() {
        let lane = parse("--shot hit.png --frame 83").unwrap().capture(83);
        assert_eq!(lane.players[1].hp, 64);
        let empty = parse("--bots 0 --shot solo.png").unwrap().capture(30);
        assert_eq!(empty.players.len(), 1);
        assert_eq!(empty.tick, 30);
        let opts = parse("--bots 9 --difficulty 2 --shot team.png").unwrap();
        assert_eq!(opts.difficulty, Some(Difficulty::Expert));
        assert_eq!(opts.capture(15).players.len(), 10);
    }

    #[test]
    fn only_supported_maps_can_be_started_or_captured() {
        for map in Map::ALL {
            let options = parse(&format!("--map {}", map as u8)).unwrap();
            assert!(!options.show_setup());
            assert_eq!(options.start(2, &Identity::default()).arena.map, map);
        }
        let frame = parse("--bots 3 --map 0 --mode 1 --shot capture.png")
            .unwrap()
            .capture(5);
        assert_eq!(frame.arena.map, Map::Courtyard);
        assert_eq!(frame.rules.bases, Map::Courtyard.bases());
        for args in [
            "--map -1",
            "--map 4 --mode 0",
            "--map 0 --mode 3",
            "--map 6",
            "--map 5 --mode 3",
            "--map 5 --mode 4",
            "--map 3 --lane",
            "--map 1 --moving",
            "--map 0 --shot lane.png",
        ] {
            assert!(parse(args).is_err(), "{args}");
        }
    }

    #[test]
    fn only_supported_match_modes_can_be_started_or_captured() {
        for mode in Mode::ALL {
            let opts = parse(&format!("--mode {}", mode as u8)).unwrap();
            assert!(!opts.show_setup());
            assert_eq!(opts.start(1, &Identity::default()).rules.mode, mode);
        }
        let game = parse("--bots 3 --mode 4 --shot league.png")
            .unwrap()
            .capture(30);
        assert_eq!(game.rules.mode, Mode::League);
        assert!((game.time - 89.5).abs() < 1e-10);
        for flags in [
            "--mode 3 --map 3",
            "--mode 5 --map 4",
            "--mode 5 --map 3",
            "--mode 6",
            "--mode 1 --lane",
            "--mode 2 --moving",
            "--mode 1 --shot throw.png",
        ] {
            assert!(parse(flags).is_err(), "{flags}");
        }
    }

    #[test]
    fn mega_accepts_nineteen_bots_regardless_of_argument_order() {
        for flags in [
            "--bots 19 --map 5",
            "--mode 5 --bots 19",
            "--mode 5 --bots 19 --map 5",
        ] {
            let opts = parse(&format!("{flags} --shot mega.png")).unwrap();
            let game = opts.capture(1);
            assert_eq!(game.rules.mode, Mode::Mega);
            assert_eq!(game.arena.map, Map::Outskirts);
            assert_eq!(game.scores, [10, 10]);
            assert_eq!(game.time, DT);
        }
        for flags in [
            "--bots 10 --mode 3",
            "--bots 20 --map 5",
            "--mode 5 --bots 20",
        ] {
            assert!(parse(flags).is_err(), "{flags}");
        }
    }

    #[test]
    fn assault_can_start_from_either_cli_selection_and_has_no_match_timer() {
        for flags in ["--map 4", "--mode 3", "--mode 3 --map 4"] {
            let opts = parse(&format!("--bots 0 {flags} --shot district.png")).unwrap();
            let game = opts.capture(30);
            assert_eq!(game.rules.mode, Mode::Assault);
            assert_eq!(game.arena.map, Map::District);
            assert_eq!(game.rules.assault.as_ref().unwrap().lives, 15);
            assert!((game.rules.preparation - 4.5).abs() < 1e-10);
            assert_eq!(game.time, 0.);
            assert!(!game.finished());
        }
    }

    #[test]
    fn quick_assault_keeps_the_saved_name_and_team_across_matches() {
        let opts = parse("--map 4 --bots 9").unwrap();
        for side in [interface::Side::Coral, interface::Side::Azure] {
            let identity = Identity {
                nick: "Снежинка".into(),
                side,
            };
            let mut game = opts.start(19898, &identity);
            for _ in 0..2 {
                assert_eq!(game.players[0].nick, identity.nick);
                assert_eq!(Some(game.players[0].team), side.team());
                assert_eq!(game.players.iter().filter(|p| p.team == 0).count(), 5);
                game.restart();
            }
        }
    }

    #[test]
    fn select_one_gun_per_class_by_inventory_id() {
        let opts = parse("--bots 0 --guns 9,8 --shot kit.png").unwrap();
        let g = opts.capture(30);
        assert_eq!(g.players[0].guns.primary, Some(Gun::Polar));
        assert_eq!(g.players[0].guns.backup, Some(Gun::Guided));
        assert!(parse("--moving --guns 0").is_ok());
        for flags in [
            "--guns 7",
            "--guns 0,2",
            "--guns 4,8",
            "--guns 9,9",
            "--guns 2,10",
            "--guns 1 --shot throw.png",
        ] {
            assert!(parse(flags).is_err(), "{flags}");
        }
    }

    #[test]
    fn optional_gadget_uses_its_own_slot_and_original_item_number() {
        for gadget in Gadget::ALL {
            let opts = parse(&format!("--guns 8,9 --gadget {} --lane", gadget as u8)).unwrap();
            let game = opts.start(1, &Identity::default());
            let kit = &game.players[0].guns;
            assert_eq!(kit.gadget, Some(gadget));
            assert_eq!(kit.charges, gadget.charges());
            assert_eq!(kit.equipped().count(), 2);
        }
        for flags in [
            "--gadget 9",
            "--gadget 13",
            "--gadget 10 --gadget 11",
            "--gadget 11 --shot x.png",
        ] {
            assert!(parse(flags).is_err(), "{flags}");
        }
    }

    #[test]
    fn reject_invalid_counts_and_mixed_lane_and_practice_flags() {
        for flags in [
            "--bots -1",
            "--bots 10",
            "--bots",
            "--difficulty 3",
            "--moving --lane",
            "--lane --bots 0",
            "--moving --difficulty 1",
            "--difficulty 0 --shot out.png",
            "--frame 100",
        ] {
            assert!(parse(flags).is_err(), "{flags}");
        }
    }
}
