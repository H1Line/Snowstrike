mod audio;
mod interface;
mod preferences;
mod render;

use std::{path::PathBuf, sync::Arc, time::Instant};

use anyhow::{Context, Result, bail, ensure};
use glam::vec2;
use snowstrike::{
    DT,
    throws::Kind,
    training::{SPECIAL, Training},
};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{DeviceEvent, DeviceId, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::PhysicalKey,
    window::{CursorGrabMode, Fullscreen, Window, WindowId},
};

use interface::{Button, Controls, Overlay, virtual_position};
use preferences::Preferences;
use render::Renderer;

const USAGE: &str = "Snowstrike
  --windowed                Открыть в окне 1280 × 720
  --volatile                Не загружать и не сохранять настройки
  --moving                  Движущаяся мишень
  --ammo 1,3,4,6,7          До пяти особых типов (1, 3–10)
  --shot FILE [--frame N]   Сохранить кадр контрольного броска в PNG (по умолчанию 30)";

#[derive(Default)]
struct Options {
    shot: Option<PathBuf>,
    frame: Option<u32>,
    windowed: bool,
    volatile: bool,
    moving: bool,
    ammo: Vec<Kind>,
}

impl Options {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut result = Self::default();
        while let Some(arg) = args.next() {
            let mut value = || {
                args.next()
                    .with_context(|| format!("Для {arg} нужно значение"))
            };
            match arg.as_str() {
                "--windowed" => result.windowed = true,
                "--volatile" => result.volatile = true,
                "--moving" => result.moving = true,
                "--shot" => result.shot = Some(value()?.into()),
                "--frame" => result.frame = Some(value()?.parse().context("Номер кадра")?),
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
        ensure!(
            result.shot.is_none() || (!result.moving && result.ammo.is_empty()),
            "Для контрольного броска нужны неподвижная мишень и исходное снаряжение"
        );
        ensure!(
            result.frame.is_none_or(|n| n <= 54000),
            "Кадр за пределами матча"
        );
        Ok(result)
    }
}

fn main() -> Result<()> {
    if std::env::args()
        .skip(1)
        .any(|a| matches!(a.as_str(), "-h" | "--help"))
    {
        println!("{USAGE}");
        return Ok(());
    }
    let opts = Options::parse(std::env::args().skip(1))?;
    if let Some(path) = opts.shot {
        let frame = opts.frame.unwrap_or(30);
        let game = Training::staged(frame);
        let mut renderer = pollster::block_on(Renderer::new(None))?;
        renderer.draw(&game, &Overlay::default())?;
        renderer
            .save_png(&path)
            .context("Не удалось сохранить кадр")?;
        println!(
            "Кадр {frame} · замах {} · ОЗ цели {}",
            game.players[0].hand.wind, game.players[1].hp
        );
        return Ok(());
    }
    let mut game = Training::new(&opts.ammo, opts.moving);
    let mut controls = Controls::default();
    let preferences = Preferences::open(
        &mut game.settings,
        &mut controls.ui,
        opts.volatile,
        opts.windowed,
    );
    let mut app = Client {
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
        screen.sync(game)?;
        Ok(screen)
    }

    fn sync(&mut self, game: &Training) -> Result<()> {
        if self.fullscreen != game.settings.fullscreen {
            self.fullscreen = game.settings.fullscreen;
            self.window.set_fullscreen(fullscreen(self.fullscreen));
        }
        let capture = self.focused && !game.paused && !game.finished();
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
            } if screen.focused && game.paused && state.is_pressed() => {
                controls.ui.adjust(game, -1.);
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
                if size.width == 0 || size.height == 0 {
                    return Ok(());
                }
                if !game.paused {
                    self.accumulated += elapsed;
                    while self.accumulated >= DT {
                        game.step(controls.sample(game));
                        if let Some(audio) = &mut screen.audio {
                            audio.tick(game);
                        }
                        self.accumulated -= DT;
                    }
                    game.update_view(elapsed as f32);
                }
                screen.renderer.draw(game, &controls.ui)?;
                if !game.paused {
                    screen.window.request_redraw();
                }
            }
            _ => return Ok(()),
        }
        if !redraw {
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
        screen.sync(game)?;
        if !redraw && (game.paused || paused) {
            screen.window.request_redraw();
        }
        Ok(())
    }
}

impl ApplicationHandler for Client {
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
