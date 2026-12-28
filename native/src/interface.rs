//! Input and hit testing share the reference HUD's letterboxed 1152 × 648 space.
use glam::{Vec2, vec2};
use snowstrike::{
    movement::Movement,
    player::Trigger,
    training::{Input, Settings, Training, Wheel},
    view::VIEW,
};
use std::collections::HashSet;
use winit::keyboard::KeyCode::{self, *};

pub fn viewport(width: u32, height: u32) -> (Vec2, Vec2) {
    let area = vec2(width as f32, height as f32);
    let scaled = VIEW * (area / VIEW).min_element();
    ((area - scaled) * 0.5, scaled)
}

pub fn virtual_position(width: u32, height: u32, cursor: Vec2) -> Vec2 {
    let (origin, size) = viewport(width, height);
    (cursor - origin) * VIEW / size.max(Vec2::ONE)
}

fn contains([x, y, w, h]: [f32; 4], at: Vec2) -> bool {
    at.cmpge(vec2(x, y)).all() && at.cmplt(vec2(x + w, y + h)).all()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Button {
    Key(KeyCode),
    LeftMouse,
}

impl Button {
    pub fn reserved(self) -> bool {
        matches!(
            self,
            Key(Escape
                | Enter
                | F11
                | Digit1
                | Digit2
                | Digit3
                | Digit4
                | Digit5
                | Digit6
                | Digit7
                | Digit8)
        )
    }

    pub fn physical(self) -> Self {
        match self {
            Key(AltRight) => Key(AltLeft),
            Key(ControlRight) => Key(ControlLeft),
            Key(ShiftRight) => Key(ShiftLeft),
            other => other,
        }
    }

    fn label(self) -> String {
        match self {
            Self::LeftMouse => "ЛКМ".to_string(),
            Self::Key(k) => match k {
                ShiftLeft | ShiftRight => "Shift".to_string(),
                ControlLeft | ControlRight => "Ctrl".to_string(),
                AltLeft | AltRight => "Alt".to_string(),
                _ => format!("{k:?}")
                    .trim_start_matches("Key")
                    .trim_start_matches("Digit")
                    .to_string(),
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Action {
    Forward,
    Back,
    Left,
    Right,
    Jump,
    Run,
    Crouch,
    Dash,
    Reload,
    Table = 11,
    Fire,
    Heal,
}
pub const ACTIONS: [&str; 14] = [
    "Вперёд",
    "Назад",
    "Влево",
    "Вправо",
    "Прыжок",
    "Спринт",
    "Подкат",
    "Рывок",
    "Зарядить, выбор боеприпаса",
    "Помощь, стойка зиплайна",
    "Действие, трос",
    "Таблица",
    "Бросить или атаковать",
    "Лечение",
];
use Button::{Key, LeftMouse};

pub const BINDINGS: [Button; ACTIONS.len()] = [
    Key(KeyW),
    Key(KeyS),
    Key(KeyA),
    Key(KeyD),
    Key(Space),
    Key(ShiftLeft),
    Key(ControlLeft),
    Key(AltLeft),
    Key(KeyR),
    Key(KeyE),
    Key(KeyF),
    Key(Tab),
    LeftMouse,
    Key(KeyC),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Pause,
    Settings,
    Controls,
}

pub const PAUSE: [&str; 4] = ["Продолжить", "Настройки", "Перезапустить", "Выйти из игры"];
pub const OPTIONS: [&str; 9] = [
    "Угол обзора",
    "Чувствительность",
    "Громкость",
    "Во весь экран",
    "Покачивание",
    "Эффекты движения и снег",
    "Назначение клавиш",
    "Активировать",
    "Готово",
];
pub const SLIDERS: [[f32; 3]; 3] = [[55., 110., 1.], [0.2, 9., 0.1], [0., 100., 1.]];
pub const TRACK: [f32; 2] = [522., 236.];
pub const PROMO: [f32; 4] = [304., 465., 342., 44.];
pub const END_BUTTON: [f32; 4] = [443., 541., 264., 37.];

impl Page {
    pub fn len(self) -> usize {
        match self {
            Self::Pause => PAUSE.len(),
            Self::Settings => OPTIONS.len(),
            Self::Controls => ACTIONS.len() + 1,
        }
    }

    pub fn row(self, i: usize) -> [f32; 4] {
        let (y, h) = match self {
            Self::Pause => [(176., 44.), (228., 41.), (280., 41.), (335., 41.)][i],
            Self::Settings => match i {
                6 => (411., 41.),
                7 => return [658., 465., 186., 44.],
                8 => (557., 42.),
                _ => (105. + i as f32 * 51., 44.),
            },
            Self::Controls if i == ACTIONS.len() => (562., 41.),
            Self::Controls => (89. + i as f32 * 31., 28.),
        };
        [304., y, 540., h]
    }
}

pub struct Overlay {
    pub table: bool,
    pub page: Page,
    pub index: usize,
    pub dragging: bool,
    pub rebinding: bool,
    pub reserved: bool,
    pub promo: String,
    pub editing: bool,
    pub login_required: bool,
    pub exit: bool,
    pub clicked: bool,
    pub bindings: [Button; ACTIONS.len()],
    cursor: Vec2,
}

impl Default for Overlay {
    fn default() -> Self {
        Self {
            table: false,
            page: Page::Pause,
            index: 0,
            dragging: false,
            rebinding: false,
            exit: false,
            clicked: false,
            bindings: BINDINGS,
            cursor: Vec2::ZERO,
            reserved: false,
            promo: String::new(),
            editing: false,
            login_required: false,
        }
    }
}

pub fn slider(s: &mut Settings, i: usize, value: f32) {
    let [min, max, step] = SLIDERS[i];
    let x = (value.clamp(min, max) / step).round() * step;
    match i {
        0 => s.fov = x,
        1 => s.sensitivity = x,
        _ => s.volume = x as u8,
    }
}

pub fn values(s: &Settings) -> [f32; 3] {
    [s.fov, s.sensitivity, f32::from(s.volume)]
}

impl Overlay {
    pub fn key_name(&self, i: usize) -> String {
        self.bindings[i].label()
    }

    fn hit(&self) -> Option<usize> {
        (0..self.page.len()).find(|&i| contains(self.page.row(i), self.cursor))
    }

    fn drag(&self, g: &mut Training) {
        let [min, max, _] = SLIDERS[self.index];
        slider(
            &mut g.settings,
            self.index,
            min + (self.cursor.x - TRACK[0]) / TRACK[1] * (max - min),
        );
    }

    pub fn hover(&mut self, g: &mut Training, cursor: Vec2) {
        self.cursor = cursor;
        if !g.paused || self.rebinding {
            return;
        }
        if self.dragging {
            self.drag(g);
        } else if let Some(i) = self.hit() {
            self.index = i;
        }
    }

    fn open(&mut self, page: Page, index: usize) {
        self.page = page;
        self.index = index;
        self.dragging = false;
        self.rebinding = false;
        self.reserved = false;
        self.promo.clear();
        self.editing = false;
        self.login_required = false;
    }

    fn back(&mut self, g: &mut Training) {
        if self.dragging {
            self.dragging = false;
        } else if self.editing {
            self.editing = false;
        } else if self.rebinding {
            self.rebinding = false;
            self.reserved = false;
        } else if !g.paused {
            g.pause(true);
            self.open(Page::Pause, 0);
        } else {
            match self.page {
                Page::Pause => g.pause(false),
                Page::Settings => self.open(Page::Pause, 0),
                Page::Controls => self.open(Page::Settings, 0),
            }
        }
    }

    fn choose(&mut self, g: &mut Training, dir: f32) {
        self.clicked = self.page != Page::Settings || self.index != 7;
        self.dragging = false;
        let s = &mut g.settings;
        let i = self.index;
        match self.page {
            Page::Pause => match i {
                0 => g.pause(false),
                1 => self.open(Page::Settings, 0),
                2 => g.restart(),
                _ => self.exit = true,
            },
            Page::Settings => match i {
                0..=2 => slider(s, i, values(s)[i] + dir * SLIDERS[i][2]),
                3 => s.fullscreen = !s.fullscreen,
                4 => s.bob = !s.bob,
                5 => s.fx = !s.fx,
                6 => self.open(Page::Controls, 0),
                7 => self.submit(),
                _ => self.back(g),
            },
            Page::Controls if i == ACTIONS.len() => self.back(g),
            Page::Controls => self.rebinding = true,
        }
    }

    fn assign(&mut self, b: Button) {
        self.reserved = b.reserved();
        if self.reserved {
            return;
        }
        if let Some(prev) = self.bindings.iter().position(|button| *button == b) {
            self.bindings[prev] = self.bindings[self.index];
        }
        self.bindings[self.index] = b;
        self.rebinding = false;
    }

    pub fn type_text(&mut self, text: &str) {
        if !self.editing {
            return;
        }
        self.promo.extend(
            text.chars()
                .filter(char::is_ascii_alphanumeric)
                .map(|c| c.to_ascii_uppercase())
                .take(16 - self.promo.len()),
        );
        self.login_required = false;
    }

    fn submit(&mut self) {
        // Same local response as the reference client in an offline session.
        if self.promo.is_empty() {
            self.editing = true;
        } else {
            self.login_required = true;
        }
    }

    pub fn adjust(&mut self, g: &mut Training, dir: f32) {
        if self.rebinding || self.dragging || self.page != Page::Settings {
            return;
        }
        if let Some(i @ 0..=5) = self.hit() {
            self.index = i;
            self.choose(g, dir);
        }
    }

    fn menu_input(&mut self, g: &mut Training, b: Button) {
        if self.rebinding {
            self.assign(b);
            return;
        }
        if self.dragging {
            return;
        }
        if b == LeftMouse {
            self.editing = self.page == Page::Settings && contains(PROMO, self.cursor);
        }
        if self.editing {
            match b {
                Key(Backspace) => {
                    self.promo.pop();
                    self.login_required = false;
                }
                Key(Enter | NumpadEnter) => self.submit(),
                _ => {}
            }
            return;
        }
        match b {
            Key(ArrowUp | ArrowDown) => {
                let count = self.page.len();
                let delta = if b == Key(ArrowDown) { 1 } else { count - 1 };
                self.index = (self.index + delta) % count;
            }
            Key(ArrowLeft | ArrowRight) if self.page == Page::Settings && self.index == 7 => {}
            Key(Enter | NumpadEnter | ArrowLeft | ArrowRight) => {
                self.choose(g, if b == Key(ArrowLeft) { -1. } else { 1. })
            }
            LeftMouse => {
                let Some(i) = self.hit() else { return };
                self.index = i;
                if self.page == Page::Settings && i < SLIDERS.len() {
                    let [_, y, _, h] = self.page.row(i);
                    if (TRACK[0] - 14. ..=TRACK[0] + TRACK[1] + 14.).contains(&self.cursor.x)
                        && (self.cursor.y - y - h * 0.5).abs() <= 18.
                    {
                        self.dragging = true;
                        self.drag(g);
                    }
                } else {
                    self.choose(g, 1.);
                }
            }
            _ => {}
        }
    }
}

#[derive(Default)]
pub struct Controls {
    pub ui: Overlay,
    held: HashSet<Button>,
    pending: Input,
    altgr: bool,
    ducking: bool,
}

impl Controls {
    fn held(&self, a: Action) -> bool {
        self.held.contains(&self.ui.bindings[a as usize])
    }

    fn clear(&mut self) {
        self.held.clear();
        self.pending = Input::default();
        self.altgr = false;
        self.ducking = false;
        self.ui.table = false;
        self.ui.dragging = false;
    }

    pub fn unfocus(&mut self, g: &mut Training) {
        self.clear();
        if !g.paused && !g.finished() {
            self.ui.back(g);
        }
    }

    pub fn motion(&mut self, g: &mut Training, delta: Vec2) {
        if g.paused || g.finished() || g.players[0].hp == 0 {
            return;
        }
        if g.wheel.open() {
            g.wheel.cursor = (g.wheel.cursor + delta).clamp_length_max(127.);
        } else {
            self.pending.look += delta;
        }
    }

    pub fn scroll(&mut self, g: &mut Training, dir: f32) {
        if g.finished() || g.wheel.open() || dir == 0. {
            return;
        }
        if g.paused {
            self.ui.adjust(g, dir.signum());
        } else if g.players[0].hp == 0 {
            g.select_ally(if dir < 0. { 1 } else { -1 });
        } else {
            g.wheel = Wheel::default();
            self.pending.icicle = Some(!self.pending.icicle.unwrap_or(g.icicle));
        }
    }

    pub fn button(&mut self, g: &mut Training, b: Button, down: bool) {
        // Treat both sides of the modifier keys like Godot's physical keycode.
        let key = b.physical();
        if !down {
            self.held.remove(&key);
            if b == LeftMouse {
                self.ui.dragging = false;
            }
            if key == self.ui.bindings[Action::Reload as usize] && g.wheel.down {
                self.pending.ammo = g.wheel.choice(&g.kinds, &g.players[0]);
                g.wheel = Wheel::default();
            }
            self.ui.table = self.held(Action::Table);
            return;
        }
        if self.ui.dragging && b != Key(Escape) {
            return;
        }
        if b == Key(F11) && !self.ui.editing && !self.ui.rebinding {
            g.settings.fullscreen = !g.settings.fullscreen;
            return;
        }
        if b == Key(Escape) {
            if self.ui.dragging {
                self.ui.dragging = false;
                return;
            }
            self.clear();
            if g.finished() {
                self.ui.exit = true;
            } else {
                self.ui.back(g);
            }
            return;
        }
        if g.finished() {
            if b == Key(Enter) || (b == LeftMouse && contains(END_BUTTON, self.ui.cursor)) {
                self.ui.exit = true;
            }
            return;
        }
        if g.paused {
            self.ui.menu_input(g, key);
            return;
        }
        if g.players[0].hp == 0 {
            if b == LeftMouse {
                g.select_ally(1);
            } else if key == self.ui.bindings[Action::Table as usize] {
                self.held.insert(key);
                self.ui.table = true;
            }
            return;
        }
        if b == Key(AltRight)
            && self.held(Action::Crouch)
            && !self.ducking
            && self.ui.bindings[Action::Dash as usize] == Key(AltLeft)
        {
            self.altgr = true;
        }
        if !self.held.insert(key) {
            return;
        }
        let pressed = |a: Action| self.ui.bindings[a as usize] == key;
        if pressed(Action::Reload) && !g.icicle {
            g.wheel.down = true;
        }
        if let Key(k @ (Digit1 | Digit2 | Digit3 | Digit4 | Digit5)) = key {
            g.wheel = Wheel::default();
            if matches!(k, Digit1 | Digit4) {
                self.pending.icicle = Some(k == Digit4);
            }
        }
        self.ui.table = self.held(Action::Table);
        if !g.wheel.open() {
            if pressed(Action::Fire) {
                self.pending.fire = Trigger::Tap;
            }
            if pressed(Action::Dash) {
                self.pending.movement.dash_pressed = true;
            }
            if pressed(Action::Jump) {
                self.pending.movement.jump_pressed = true;
            }
            if pressed(Action::Heal) {
                self.pending.heal = true;
            }
        }
    }

    pub fn sample(&mut self, g: &Training) -> Input {
        if g.paused || g.finished() {
            self.clear();
            return Input::default();
        }
        if g.players[0].hp == 0 {
            self.pending = Input::default();
            self.held.remove(&LeftMouse);
            return Input::default();
        }
        let mut input = std::mem::take(&mut self.pending);
        if !self.held(Action::Crouch) || !self.held(Action::Dash) {
            self.altgr = false;
        }
        self.ducking = self.held(Action::Crouch) && !self.altgr;
        let axis = |a, b| i32::from(self.held(a)) as f32 - i32::from(self.held(b)) as f32;
        input.movement = Movement {
            wish: vec2(
                axis(Action::Right, Action::Left),
                axis(Action::Back, Action::Forward),
            )
            .clamp_length_max(1.),
            duck: self.ducking,
            run: self.held(Action::Run),
            jump: self.held(Action::Jump),
            ..input.movement
        };
        if self.held(Action::Fire) {
            input.fire = Trigger::Held;
        }
        input
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use snowstrike::throws::Kind;

    fn tap(c: &mut Controls, g: &mut Training, b: Button) {
        c.button(g, b, true);
        c.button(g, b, false);
    }

    #[test]
    fn spectator_clicks_and_scrolling_never_charge_a_throw_or_swap_weapons() {
        let mut g = Training::practice(
            &[],
            snowstrike::training::Practice {
                bots: 5,
                ..Default::default()
            },
            42,
        );
        let mut c = Controls::default();
        g.players[0].hp = 0;
        g.select_ally(0);
        assert_eq!(g.focus(), 4);
        c.button(&mut g, LeftMouse, true);
        assert_eq!(g.focus(), 2);
        c.scroll(&mut g, 1.);
        assert_eq!(g.focus(), 4);
        tap(&mut c, &mut g, Key(Digit4));
        c.button(&mut g, Key(Tab), true);
        assert!(c.ui.table);
        c.button(&mut g, Key(Tab), false);
        assert!(!c.ui.table);
        g.players[0].hp = 100;
        let input = c.sample(&g);
        assert_eq!(input.fire, Trigger::Up);
        assert_eq!(input.icicle, None);
    }

    #[test]
    fn pointer_and_keyboard_share_the_same_rows_after_a_resize() {
        let mut g = Training::new(&[], false);
        let mut c = Controls::default();
        tap(&mut c, &mut g, Key(Escape));
        assert!(g.paused);
        // A 1920 × 900 viewport has a 160px margin on either side.
        c.ui.hover(&mut g, virtual_position(1920, 900, vec2(20., 345.)));
        tap(&mut c, &mut g, LeftMouse);
        assert_eq!(c.ui.page, Page::Pause);
        c.ui.hover(&mut g, virtual_position(1920, 900, vec2(960., 345.)));
        tap(&mut c, &mut g, LeftMouse);
        assert_eq!(c.ui.page, Page::Settings);
        // 1024 × 768 has a 96px top margin.
        c.ui.hover(&mut g, virtual_position(1024, 768, vec2(568., 300.)));
        c.button(&mut g, LeftMouse, true);
        assert!(c.ui.dragging);
        assert_eq!(g.settings.volume, 50);
        c.ui.hover(&mut g, vec2(-20., 500.));
        assert_eq!(g.settings.volume, 0);
        c.button(&mut g, LeftMouse, false);
        tap(&mut c, &mut g, Key(ArrowRight));
        assert_eq!(g.settings.volume, 1);
        tap(&mut c, &mut g, Key(Escape));
        assert_eq!(c.ui.page, Page::Pause);
        tap(&mut c, &mut g, Key(Enter));
        assert!(!g.paused);
    }

    #[test]
    fn binding_swaps_keys_and_rejects_reserved_slots() {
        let mut c = Controls::default();
        let mut g = Training::new(&[], false);
        g.pause(true);
        c.ui.open(Page::Controls, Action::Forward as usize);
        tap(&mut c, &mut g, Key(Enter));
        for key in [Enter, F11, Digit1, Digit8] {
            tap(&mut c, &mut g, Key(key));
            assert!(c.ui.reserved && c.ui.rebinding);
            assert_eq!(c.ui.bindings, BINDINGS);
        }
        tap(&mut c, &mut g, Key(KeyS));
        assert!(!c.ui.rebinding && !c.ui.reserved);
        assert_eq!(c.ui.bindings[0], Key(KeyS));
        assert_eq!(c.ui.bindings[1], Key(KeyW));
        g.pause(false);
        c.button(&mut g, Key(KeyW), true);
        assert_eq!(c.sample(&g).movement.wish, Vec2::Y);
        c.unfocus(&mut g);
        assert!(g.paused);
        tap(&mut c, &mut g, Key(Escape));
        assert_eq!(c.sample(&g).movement.wish, Vec2::ZERO);
    }

    #[test]
    fn taps_between_ticks_are_consumed_once() {
        let mut c = Controls::default();
        let mut g = Training::new(&[], false);
        for b in [LeftMouse, Key(Space), Key(AltLeft), Key(KeyC)] {
            tap(&mut c, &mut g, b);
        }
        let first = c.sample(&g);
        assert_eq!(first.fire, Trigger::Tap);
        assert!(first.movement.jump_pressed && first.movement.dash_pressed && first.heal);
        let second = c.sample(&g);
        assert_eq!(second.fire, Trigger::Up);
        assert!(!second.movement.jump_pressed && !second.movement.dash_pressed && !second.heal);
        c.button(&mut g, Key(Tab), true);
        assert!(c.ui.table);
        c.button(&mut g, Key(Tab), false);
        assert!(!c.ui.table);
    }

    #[test]
    fn right_alt_suppresses_only_a_new_synthetic_control() {
        for previous in [false, true] {
            let mut c = Controls::default();
            let mut g = Training::new(&[], false);
            c.button(&mut g, Key(ControlLeft), true);
            if previous {
                assert!(c.sample(&g).movement.duck);
            }
            c.button(&mut g, Key(AltRight), true);
            let m = c.sample(&g).movement;
            assert!(m.dash_pressed);
            assert_eq!(m.duck, previous);
        }
    }

    #[test]
    fn wheel_selects_on_release_without_firing_or_looking() {
        let mut c = Controls::default();
        let mut g = Training::new(&[Kind::Ice], false);
        c.button(&mut g, Key(KeyR), true);
        for _ in 0..15 {
            g.step(c.sample(&g));
        }
        assert!(g.wheel.open());
        c.motion(&mut g, vec2(-140., 140.));
        tap(&mut c, &mut g, LeftMouse);
        c.scroll(&mut g, 1.);
        c.button(&mut g, Key(KeyR), false);
        let input = c.sample(&g);
        assert_eq!(input.ammo, Some(Kind::Ice));
        assert_eq!(input.look, Vec2::ZERO);
        assert_eq!(input.icicle, None);
        assert_eq!(input.fire, Trigger::Up);
        assert!(!g.wheel.open());
    }

    #[test]
    fn promo_input_is_local_and_filtered() {
        let mut c = Controls::default();
        let mut g = Training::new(&[], false);
        g.pause(true);
        c.ui.open(Page::Settings, 0);
        c.ui.hover(&mut g, vec2(400., 480.));
        tap(&mut c, &mut g, LeftMouse);
        c.ui.type_text("аб-az0123456789_abcdef");
        assert_eq!(c.ui.promo, "AZ0123456789ABCD");
        tap(&mut c, &mut g, Key(Enter));
        assert!(c.ui.login_required);
        tap(&mut c, &mut g, Key(Escape));
        assert!(!c.ui.editing);
        assert_eq!(c.ui.page, Page::Settings);
    }
}
