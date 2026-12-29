//! Hit testing and live (non-pausing) overlays in UI/delivery.gd and UI/tablet.gd.
#[cfg(test)]
mod tests;
use super::{
    Button::{self, Key, LeftMouse},
    contains,
};
use glam::{Vec2, vec2};
use snowstrike::{
    player::Player,
    training::{
        Training,
        mega::{
            Drop, Request, Stage, Supply,
            supply::{DRONES, HEAL_PRICE, PRICE},
        },
    },
};
use winit::keyboard::KeyCode::*;

pub const CATALOG: [f32; 4] = [116., 166., 584., 388.];
const DETAIL: [f32; 4] = [733., 134., 310., 259.];
pub const BUY: [f32; 4] = [744., 476., 288., 66.];
const CLOSE: [f32; 4] = [1006., 74., 50., 43.];
pub const LESS: [f32; 4] = [744., 418., 45., 40.];
pub const MORE: [f32; 4] = [843., 418., 45., 40.];
pub const MAP: [f32; 4] = [320., 68., 512., 512.];
pub const EXIT: [f32; 4] = [697., 592., 135., 38.];
pub const MAP_CENTER: Vec2 = vec2(576., 324.);
pub const SCALE: f32 = 512. / 420.;

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum Screen {
    #[default]
    Closed,
    Tablet,
    Target,
}

pub enum Prompt<'a> {
    Unpack,
    Pickup(&'a Drop),
    Target,
}

/// The world hint and the bound use key must choose the same object.
pub fn prompt(g: &Training) -> Option<Prompt<'_>> {
    let supply = &g.rules.mega.as_ref()?.supply;
    let p = &g.players[0];
    if supply.closest_box(p).is_some_and(|o| o.near(&g.arena, p)) {
        Some(Prompt::Unpack)
    } else if let Some(item) = g.aimed_drop() {
        Some(Prompt::Pickup(item))
    } else if supply
        .launcher(p.id)
        .is_some_and(|o| o.stage == Stage::Ready && o.near(&g.arena, p))
    {
        Some(Prompt::Target)
    } else {
        None
    }
}

pub struct DeliveryUi {
    pub screen: Screen,
    pub placing: bool,
    pub selected: usize,
    pub count: u8,
    pub slide: f32,
    opened: f32,
    angles: [f32; 2],
    drag: Option<usize>,
}

impl Default for DeliveryUi {
    fn default() -> Self {
        Self {
            screen: Screen::Closed,
            placing: false,
            selected: 0,
            count: 1,
            slide: 0.,
            opened: 0.,
            angles: [0.56, -0.68],
            drag: None,
        }
    }
}

impl DeliveryUi {
    pub fn open(&self) -> bool {
        self.screen != Screen::Closed
    }

    fn show(&mut self, screen: Screen, time: f32) {
        self.screen = screen;
        self.placing = false;
        self.drag = None;
        self.opened = time;
        self.slide = if screen == Screen::Tablet { 640. } else { 0. };
    }

    pub(super) fn reset(&mut self) {
        self.show(Screen::Closed, 0.);
    }

    pub fn update(&mut self, g: &Training) {
        if !self.open() && !self.placing {
            return;
        }
        let p = &g.players[0];
        let supply = g.rules.mega.as_ref().map(|m| &m.supply);
        let order = supply.and_then(|s| s.launcher(p.id));
        if p.hp == 0
            || g.paused
            || g.finished()
            || supply.is_none()
            || self.screen == Screen::Target
                && !order.is_some_and(|o| o.stage == Stage::Ready && o.near(&g.arena, p))
        {
            self.reset();
            return;
        }
        self.placing &= order.is_some_and(|o| o.stage == Stage::Bag);
        if self.screen == Screen::Tablet {
            let t = ((g.view.timer - self.opened) / 0.32).clamp(0., 1.);
            self.slide =
                (632. * (1. - t).powi(4) - 8. * (t * std::f32::consts::PI).sin() * t).round();
            self.count = self.count.min(supply.unwrap().heal_limit(p).max(1));
        }
    }

    pub fn angles(&self, time: f32) -> [f32; 2] {
        std::array::from_fn(|i| self.angles[i] + 0.13 * (time * 0.85 + i as f32).sin())
    }

    pub fn status(&self, s: &Supply, p: &Player, waiting: bool) -> Option<&'static str> {
        if s.flights(p.id).count() >= DRONES {
            return Some("ДРОНЫ ЗАНЯТЫ");
        }
        let cost = if self.selected == 1 {
            if s.heal_limit(p) == 0 {
                return Some("ЛИМИТ ЛЕЧЕНИЯ");
            }
            u16::from(self.count) * HEAL_PRICE
        } else {
            if let Some(o) = s.launcher(p.id) {
                return Some(match o.stage {
                    Stage::Flight => "В ПУТИ",
                    Stage::Box => "ДОСТАВЛЕНО",
                    Stage::Bag => "В ИНВЕНТАРЕ",
                    Stage::Ready => "УСТАНОВЛЕНО",
                    Stage::Spent => "ЛИМИТ ИСЧЕРПАН",
                });
            }
            if s.active(p.team) >= 2 {
                return Some("ЛИМИТ КОМАНДЫ");
            }
            PRICE
        };
        (waiting || s.balance(p.id) < cost).then_some("НЕДОСТУПНО")
    }

    pub(super) fn hover(&mut self, dx: f32) {
        if let Some(which) = self.drag {
            self.angles[which] += dx * 0.015;
        }
    }

    pub(super) fn release(&mut self) {
        self.drag = None;
    }

    fn card(&self, point: Vec2) -> Option<usize> {
        if contains(CATALOG, point) {
            let x = point.x - CATALOG[0];
            (x % 300. < 284.).then_some((x / 300.) as usize)
        } else {
            contains(DETAIL, point).then_some(self.selected)
        }
    }

    pub(super) fn scroll(&mut self, cursor: Vec2, dir: f32) {
        if self.screen == Screen::Tablet
            && let Some(i) = self.card(cursor - Vec2::Y * self.slide)
        {
            self.angles[i] -= dir.signum() * 0.29;
        }
    }

    fn click(&mut self, g: &mut Training, cursor: Vec2) {
        let s = &g.rules.mega.as_ref().unwrap().supply;
        let p = &g.players[0];
        let point = cursor - Vec2::Y * self.slide;
        if self.screen == Screen::Target {
            if contains(EXIT, point) {
                self.reset();
            } else if contains(MAP, point) && s.launcher(p.id).is_some_and(|o| o.time <= g.time) {
                g.supply_request(0, Request::Fire((point - MAP_CENTER) / SCALE));
                self.reset();
            }
        } else if contains(CLOSE, point) {
            self.reset();
        } else if self.selected == 1 && (contains(LESS, point) || contains(MORE, point)) {
            let diff = if contains(MORE, point) { 1 } else { -1 };
            self.count = self
                .count
                .saturating_add_signed(diff)
                .clamp(1, s.heal_limit(p).max(1));
        } else if contains(BUY, point) && self.status(s, p, g.rules.waiting()).is_none() {
            let request = if self.selected == 1 {
                Request::BuyHeal(self.count)
            } else {
                Request::Buy
            };
            g.supply_request(0, request);
            self.reset();
        } else if let Some(i) = self.card(point) {
            self.selected = i;
            self.drag = Some(i);
        }
    }

    pub(super) fn press(
        &mut self,
        g: &mut Training,
        key: Button,
        used: bool,
        cursor: Vec2,
    ) -> bool {
        if g.lobby {
            return false;
        }
        let Some(mega) = &g.rules.mega else {
            return false;
        };
        let p = &g.players[0];
        if g.paused || g.finished() || p.hp == 0 || g.wheel.open() {
            return false;
        }
        if self.open() {
            if matches!(key, Key(Escape | KeyI)) {
                self.reset();
            } else if key == LeftMouse {
                self.click(g, cursor);
            }
            return true;
        }
        if key == Key(KeyI) {
            self.show(Screen::Tablet, g.view.timer);
            self.count = self.count.min(mega.supply.heal_limit(p).max(1));
            return true;
        }
        if used && let Some(action) = prompt(g) {
            match action {
                Prompt::Unpack => {
                    g.supply_request(0, Request::Unpack);
                }
                Prompt::Pickup(item) => {
                    g.pickup(0, item.id);
                }
                Prompt::Target => self.show(Screen::Target, g.view.timer),
            }
            return true;
        }
        if key == Key(Digit6)
            && mega
                .supply
                .launcher(p.id)
                .is_some_and(|o| o.stage == Stage::Bag)
        {
            self.placing = !self.placing;
            return true;
        }
        if self.placing {
            match key {
                LeftMouse => {
                    if g.supply_request(0, Request::Place(p.yaw)) {
                        self.placing = false;
                    }
                    return true;
                }
                Key(Escape) => {
                    self.placing = false;
                    return true;
                }
                Key(
                    Digit1 | Digit2 | Digit3 | Digit4 | Digit5 | KeyG | KeyQ | KeyX | KeyZ | KeyV,
                ) => self.placing = false,
                _ => {}
            }
        }
        false
    }
}
