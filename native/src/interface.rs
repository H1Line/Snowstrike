//! Input and hit testing share the reference HUD's letterboxed 1152 × 648 space.
pub mod delivery;
pub mod equipment;
pub mod network;
use equipment::{Choice, Equipment, Kit};
use glam::{Vec2, vec2, vec3};
use snowstrike::{
    arena::{
        Map,
        timber::{Action as Build, Selection},
    },
    bots::Difficulty,
    movement::Movement,
    player::Trigger,
    simulation::RESPONSE_COUNT,
    training::{AUTO_TEAM, Input, Mode, Practice, Settings, Training, Wheel},
    view::{Camera, VIEW, ZOOMS, rotation},
    weapons::{Arsenal, Gun, Slot},
};
use std::collections::HashSet;
use winit::keyboard::KeyCode::{self, *};

const RESPONSE_KEYS: [KeyCode; RESPONSE_COUNT] = [
    KeyG, KeyH, KeyJ, KeyK, KeyL, KeyT, KeyY, KeyU, KeyI, KeyO, KeyP, KeyZ, KeyX, KeyV, KeyB, KeyN,
    KeyM, KeyQ,
];

pub const BUILD_KEYS: [Button; 7] = [
    Key(KeyQ),
    Key(KeyX),
    Key(KeyZ),
    Key(KeyV),
    Key(KeyG),
    Key(KeyI),
    Key(Digit6),
];

pub fn viewport(width: u32, height: u32) -> (Vec2, Vec2) {
    let area = vec2(width as f32, height as f32);
    let scaled = VIEW * (area / VIEW).min_element();
    ((area - scaled) * 0.5, scaled)
}

pub fn virtual_position(width: u32, height: u32, cursor: Vec2) -> Vec2 {
    let (origin, size) = viewport(width, height);
    (cursor - origin) * VIEW / size.max(Vec2::ONE)
}

pub fn contains([x, y, w, h]: [f32; 4], at: Vec2) -> bool {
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

    pub fn label(self) -> String {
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
    Assist,
    Use,
    Table,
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
    Practice,
    Online,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Side {
    #[default]
    Auto,
    Coral,
    Azure,
}

impl Side {
    pub fn team(self) -> Option<u8> {
        match self {
            Self::Auto => None,
            Self::Coral => Some(0),
            Self::Azure => Some(1),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Identity {
    pub nick: String,
    pub side: Side,
}

impl Default for Identity {
    fn default() -> Self {
        Self {
            nick: "Иней".into(),
            side: Side::Auto,
        }
    }
}

pub const PRACTICE: [&str; 9] = [
    "Имя",
    "Карта",
    "Режим",
    "Боты",
    "Сложность",
    "Цвет команды",
    "Начать",
    "Экипировка",
    "Выйти из игры",
];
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
pub const CEREMONY_BUTTON: [f32; 4] = [445., 593., 262., 39.];

impl Page {
    pub fn len(self) -> usize {
        match self {
            Self::Pause => PAUSE.len(),
            Self::Settings => OPTIONS.len(),
            Self::Controls => ACTIONS.len() + 1,
            Self::Practice => PRACTICE.len(),
            Self::Online => 0, // depends on the roster and leadership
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
            Self::Practice => match i {
                6 => (427., 43.),
                7 => (480., 41.),
                8 => (533., 41.),
                _ => (108. + i as f32 * 47., 40.),
            },
            Self::Online => return [0.; 4],
        };
        [304., y, 540., h]
    }
}

pub struct Overlay {
    pub network: network::Network,
    pub delivery: delivery::DeliveryUi,
    pub build_held: [bool; BUILD_KEYS.len()],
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
    pub identity: Identity,
    pub kit: Kit,
    pub kit_edited: bool,
    equipment: Option<Equipment>,
    pub bots: usize,
    pub map: Map,
    pub mode: Mode,
    pub difficulty: Difficulty,
    pub name_missing: bool,
    fresh: bool,
    from_setup: bool,
    pub cursor: Vec2,
}

impl Default for Overlay {
    fn default() -> Self {
        Self {
            network: network::Network::default(),
            delivery: delivery::DeliveryUi::default(),
            build_held: [false; BUILD_KEYS.len()],
            table: false,
            page: Page::Pause,
            index: 0,
            dragging: false,
            rebinding: false,
            exit: false,
            clicked: false,
            bindings: BINDINGS,
            identity: Identity::default(),
            kit: Kit::default(),
            kit_edited: false,
            equipment: None,
            bots: Practice::default().bots,
            map: Map::default(),
            mode: Mode::default(),
            difficulty: Difficulty::default(),
            name_missing: false,
            fresh: false,
            from_setup: false,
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
    /// Rotate past custom bindings so a deflection never activates another action.
    pub fn response_key(&self, challenge: usize, mode: Mode) -> Button {
        let keys = RESPONSE_KEYS;
        (0..keys.len())
            .map(|offset| Key(keys[(challenge + offset) % keys.len()]))
            .find(|key| {
                !self.bindings.contains(key) && !(mode == Mode::Mega && BUILD_KEYS.contains(key))
            })
            .unwrap_or(Key(keys[challenge]))
    }

    pub fn key_name(&self, i: usize) -> String {
        self.bindings[i].label()
    }

    pub fn editing_timber(&self) -> bool {
        self.build_held[4]
    }

    pub fn selected_timber(&self, g: &Training) -> Option<Selection> {
        let p = &g.players[0];
        if g.lobby
            || !self.editing_timber()
            || self.delivery.open()
            || g.paused
            || g.finished()
            || p.hp == 0
            || g.wheel.open()
        {
            return None;
        }
        g.arena.aim_timber(p.eye(), p.direction())
    }

    fn hit(&self, g: &Training) -> Option<usize> {
        if self.page == Page::Online {
            return network::Panel::new(g, self)
                .rows
                .iter()
                .position(|row| contains(row.rect, self.cursor));
        }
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
        let delta = cursor - self.cursor;
        self.cursor = cursor;
        if self.delivery.open() {
            self.delivery.hover(delta.x);
            return;
        }
        if !g.paused || self.rebinding {
            return;
        }
        if self.page == Page::Practice
            && let Some(editor) = &mut self.equipment
        {
            editor.hover(&self.kit, cursor, delta);
        } else if self.dragging {
            self.drag(g);
        } else if let Some(i) = self.hit(g) {
            self.index = i;
        }
    }

    fn open(&mut self, page: Page, index: usize) {
        self.delivery.reset();
        self.page = page;
        self.index = index;
        self.dragging = false;
        self.rebinding = false;
        self.reserved = false;
        self.promo.clear();
        self.editing = false;
        self.login_required = false;
        self.name_missing = false;
    }

    pub fn show_practice(&mut self, g: &mut Training) {
        self.open(Page::Practice, 0);
        self.equipment = None;
        self.kit.guns = g.players[0].guns.equipped().collect();
        self.kit.gadget = g.players[0].guns.gadget;
        self.kit.ammo.clone_from(&g.kinds);
        self.from_setup = true;
        self.table = false;
        g.pause(true);
        g.view.camera = Camera {
            eye: vec3(-3.38, 1.1, 1.12),
            orientation: rotation(-0.22_f32.atan2(3.22), 0., 0.),
            fov: 57.,
        };
    }

    pub fn leave_label(&self) -> &'static str {
        if self.from_setup {
            "В главное меню"
        } else {
            "Выйти из игры"
        }
    }

    fn end_button(&self, g: &Training) -> [f32; 4] {
        if g.ceremony.is_some() && !self.table {
            CEREMONY_BUTTON
        } else {
            END_BUTTON
        }
    }

    fn leave(&mut self, g: &mut Training) {
        self.network = Default::default();
        if self.from_setup {
            self.bots = Practice::default().bots;
            self.map = Map::default();
            self.mode = Mode::default();
            *g = self.new_game(g, 0);
            self.show_practice(g);
        } else {
            self.exit = true;
        }
    }

    fn new_game(&self, g: &Training, bots: usize) -> Training {
        let setup = Practice {
            bots,
            map: self.map,
            mode: self.mode,
            difficulty: self.difficulty,
            team: self.identity.side.team().unwrap_or(AUTO_TEAM),
        };
        let mut game = Training::practice(&self.kit.ammo, setup, crate::match_seed());
        game.players[0].guns =
            Arsenal::from_guns(self.kit.guns.iter().copied()).with_gadget(self.kit.gadget);
        game.settings = g.settings;
        game.players[0].nick.clone_from(&self.identity.nick);
        game
    }

    fn practice_action(&mut self, g: &mut Training, dir: f32) {
        let step = |i: usize, n: usize| (i + if dir < 0. { n - 1 } else { 1 }) % n;
        self.name_missing = false;
        match self.index {
            0 => {
                self.editing = true;
                self.fresh = true;
            }
            1 => {
                self.map = Map::ALL[step(self.map as usize, Map::ALL.len())];
                if let Some(mode) = Mode::required_by(self.map) {
                    self.mode = mode;
                } else if self.mode.map_for(self.map) != self.map {
                    self.mode = Mode::Deathmatch;
                }
            }
            2 => {
                self.mode = Mode::ALL[step(self.mode as usize, Mode::ALL.len())];
                self.map = self.mode.map_for(self.map);
            }
            3 => self.bots = step(self.bots, self.mode.max_bots() + 1),
            4 => {
                use Difficulty::*;
                self.difficulty = [Easy, Medium, Expert][step(self.difficulty as usize, 3)];
            }
            5 => {
                use Side::*;
                self.identity.side = [Auto, Coral, Azure][step(self.identity.side as usize, 3)];
            }
            6 if self.identity.nick.trim().is_empty() => self.name_missing = true,
            6 => {
                *g = self.new_game(g, self.bots);
                self.open(Page::Pause, 0);
            }
            7 => self.equipment = Some(Equipment::default()),
            8 => self.exit = true,
            _ => {}
        }
        self.bots = self.bots.min(self.mode.max_bots());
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
            self.open(
                if g.online.is_some() {
                    Page::Online
                } else {
                    Page::Pause
                },
                0,
            );
        } else {
            match self.page {
                Page::Online if g.online.is_none() => self.leave(g),
                Page::Online => g.pause(false),
                Page::Pause => g.pause(false),
                Page::Settings if self.equipment.is_some() => self.open(Page::Practice, 7),
                Page::Settings if g.online.is_some() => self.open(Page::Online, 0),
                Page::Settings => self.open(Page::Pause, 0),
                Page::Controls => self.open(Page::Settings, 0),
                Page::Practice if self.equipment.is_some() => self.equipment = None,
                Page::Practice => self.exit = true,
            }
        }
    }

    fn choose(&mut self, g: &mut Training, dir: f32) {
        self.network.error.clear();
        self.clicked = self.page != Page::Settings || self.index != 7;
        self.dragging = false;
        let s = &mut g.settings;
        let i = self.index;
        match self.page {
            Page::Online => self.online_action(g, dir),
            Page::Pause => match i {
                0 => g.pause(false),
                1 => self.open(Page::Settings, 0),
                2 => g.restart(),
                _ => self.leave(g),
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
            Page::Practice => self.practice_action(g, dir),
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
        if self.page == Page::Practice {
            for ch in text.chars().filter(|ch| !ch.is_control()) {
                if self.fresh {
                    self.identity.nick.clear();
                    self.fresh = false;
                }
                if self.identity.nick.chars().count() == 16 {
                    break;
                }
                self.identity.nick.push(ch);
            }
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
        if self.rebinding || self.dragging || self.equipment().is_some() {
            return;
        }
        if let Some(i) = self.hit(g)
            && (matches!(
                (self.page, i),
                (Page::Settings, 0..=5) | (Page::Practice, 1..=5)
            ) || (self.page == Page::Online && network::Panel::new(g, self).can_adjust(i)))
        {
            self.editing = false;
            self.index = i;
            self.choose(g, dir);
        }
    }

    pub fn equipment(&self) -> Option<&Equipment> {
        self.equipment
            .as_ref()
            .filter(|_| self.page == Page::Practice)
    }

    fn menu_input(&mut self, g: &mut Training, b: Button) {
        if self.page == Page::Practice
            && let Some(editor) = &mut self.equipment
        {
            let Some(choice) = editor.input(&self.kit, b, self.cursor) else {
                return;
            };
            self.clicked = true;
            match choice {
                Choice::Back => self.equipment = None,
                Choice::Settings => self.open(Page::Settings, 0),
                _ => {
                    let old = self.kit.clone();
                    editor.choose(&mut self.kit, choice);
                    self.kit_edited |= self.kit != old;
                }
            }
            return;
        }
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
                Key(Backspace) if self.page == Page::Practice => {
                    self.identity.nick.pop();
                    self.fresh = false;
                }
                Key(Enter | NumpadEnter) if self.page == Page::Practice => self.editing = false,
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
                let count = if self.page == Page::Online {
                    network::Panel::new(g, self).rows.len()
                } else {
                    self.page.len()
                };
                let delta = if b == Key(ArrowDown) { 1 } else { count - 1 };
                self.index = (self.index + delta) % count;
            }
            Key(ArrowLeft | ArrowRight) if self.page == Page::Settings && self.index == 7 => {}
            Key(ArrowLeft | ArrowRight)
                if self.page == Page::Online
                    && !network::Panel::new(g, self).can_adjust(self.index) => {}
            Key(Enter | NumpadEnter | ArrowLeft | ArrowRight) => {
                self.choose(g, if b == Key(ArrowLeft) { -1. } else { 1. })
            }
            LeftMouse => {
                let Some(i) = self.hit(g) else { return };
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

    fn clear_gameplay(&mut self) {
        self.ui.build_held.fill(false);
        self.held.clear();
        self.pending = Input::default();
        self.altgr = false;
        self.ducking = false;
        self.ui.table = false;
    }

    fn clear(&mut self) {
        self.clear_gameplay();
        self.ui.dragging = false;
        if let Some(editor) = &mut self.ui.equipment {
            editor.dragging = false;
        }
    }

    pub fn unfocus(&mut self, g: &mut Training) {
        self.clear();
        self.ui.delivery.reset();
        if !g.paused && !g.finished() {
            self.ui.back(g);
        }
    }

    pub fn motion(&mut self, g: &mut Training, delta: Vec2) {
        if g.paused || g.finished() || self.ui.delivery.open() || g.players[0].hp == 0 {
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
        if self.ui.delivery.open() {
            self.ui.delivery.scroll(self.ui.cursor, dir);
            return;
        }
        self.ui.delivery.placing = false;
        if g.paused {
            self.ui.adjust(g, dir.signum());
        } else if g.players[0].hp == 0 {
            g.select_ally(if dir < 0. { 1 } else { -1 });
        } else {
            g.wheel = Wheel::default();
            let guns = &g.players[0].guns;
            let current = self.pending.slot.unwrap_or(guns.slot);
            let mut index = current as usize - 1;
            let slots = Slot::ORDER;
            let step = if dir < 0. { 1 } else { slots.len() - 1 };
            loop {
                index = (index + step) % slots.len();
                if guns.has(slots[index]) {
                    self.pending.slot = Some(slots[index]);
                    break;
                }
            }
        }
    }

    pub fn right_mouse(&mut self, g: &mut Training, down: bool) {
        if !down {
            g.view.aiming = false;
        } else if self.ui.delivery.open() || self.ui.delivery.placing {
            self.ui.delivery.placing = false;
        } else if g.paused {
            self.ui.adjust(g, -1.);
        } else if !g.finished() && !g.wheel.open() {
            if g.players[0].hp == 0 {
                g.select_ally(-1);
            } else {
                g.view.aiming = g.players[0].guns.firearm().is_some();
            }
        }
    }

    pub fn middle_mouse(&self, g: &mut Training) {
        let p = &g.players[0];
        if !g.paused
            && !g.finished()
            && !self.ui.delivery.open()
            && !g.wheel.open()
            && p.hp > 0
            && p.guns.current() == Some(Gun::Polar)
        {
            g.view.scope_index = (g.view.scope_index + 1) % ZOOMS.len();
        }
    }

    pub fn button(&mut self, g: &mut Training, b: Button, down: bool) {
        // Treat both sides of the modifier keys like Godot's physical keycode.
        let key = b.physical();
        let build_key = BUILD_KEYS.iter().position(|&k| k == key);
        if !down {
            if let Some(i) = build_key {
                self.ui.build_held[i] = false;
            }
            self.held.remove(&key);
            if b == LeftMouse {
                self.ui.dragging = false;
                self.ui.delivery.release();
                if let Some(editor) = &mut self.ui.equipment {
                    editor.dragging = false;
                }
            }
            if key == self.ui.bindings[Action::Reload as usize] && g.wheel.down {
                if g.wheel.open() {
                    self.pending.ammo = g.wheel.choice(&g.wheel_kinds(), &g.players[0]);
                } else if g.players[0].guns.current().is_some() {
                    self.pending.reload = true;
                }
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
        let building = !g.paused
            && !g.lobby
            && !g.finished()
            && g.players[0].hp > 0
            && g.rules.mode == Mode::Mega
            && !g.wheel.open()
            && !self.ui.delivery.open();
        if building && let Some(i) = build_key {
            self.ui.build_held[i] = true;
        }
        if self.ui.delivery.press(
            g,
            key,
            key == self.ui.bindings[Action::Use as usize],
            self.ui.cursor,
        ) {
            if self.ui.delivery.open() {
                self.clear();
                g.cancel_input();
            }
            return;
        }
        if b == Key(Escape) {
            if self.ui.dragging {
                self.ui.dragging = false;
                return;
            }
            self.clear();
            if g.finished() {
                self.ui.leave(g);
            } else {
                self.ui.back(g);
            }
            return;
        }
        if g.finished() {
            if key == self.ui.bindings[Action::Table as usize] {
                self.held.insert(key);
                self.ui.table = true;
            } else if b == Key(Enter)
                || (b == LeftMouse && contains(self.ui.end_button(g), self.ui.cursor))
            {
                self.clear();
                self.ui.leave(g);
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
        if building {
            if let Some(i) = build_key {
                if let Some(&action) =
                    [Build::Wall, Build::Floor, Build::Stairs, Build::Roof].get(i)
                {
                    self.pending.build = Some(action);
                }
                return;
            }
            if b == LeftMouse && self.ui.editing_timber() {
                self.pending.build = Some(Build::Edit);
                return;
            }
        }
        if let Some(warning) = g.sim.warning(&g.players[0])
            && key == self.ui.response_key(warning.challenge, g.rules.mode)
        {
            if let Some(link) = &mut g.online {
                link.request(snowstrike::net::ActionRequest::Deflect(
                    warning.id,
                    warning.challenge,
                ));
            } else {
                g.sim
                    .deflect(g.players[0].id, warning.id, warning.challenge);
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
        if pressed(Action::Reload) && !matches!(g.players[0].guns.slot, Slot::Blade | Slot::Gadget)
        {
            g.wheel.down = true;
        }
        if let Key(k @ (Digit1 | Digit2 | Digit3 | Digit4 | Digit5)) = key {
            g.wheel = Wheel::default();
            let slot = match k {
                Digit1 => Slot::Hands,
                Digit2 => Slot::Primary,
                Digit3 => Slot::Secondary,
                Digit4 => Slot::Blade,
                Digit5 => Slot::Gadget,
                _ => return,
            };
            if g.players[0].guns.has(slot) {
                self.pending.slot = Some(slot);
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
            if pressed(Action::Assist) {
                self.pending.assist = true;
            }
            if pressed(Action::Use) {
                self.pending.movement.grab_pressed = true;
            }
        }
    }

    pub fn sample(&mut self, g: &Training) -> Input {
        self.ui.delivery.update(g);
        if self.ui.delivery.open() {
            return Input {
                fire: Trigger::Cancel,
                ..Input::default()
            };
        }
        if g.finished() {
            let table = self.ui.bindings[Action::Table as usize];
            self.ui.build_held.fill(false);
            self.held.retain(|&key| key == table);
            self.pending = Input::default();
            return Input::default();
        }
        if g.paused {
            // Network clocks keep ticking while a menu is open. Leave the
            // pointer interaction in that menu alone until release or blur.
            self.clear_gameplay();
            return Input::default();
        }
        if g.players[0].hp == 0 {
            self.ui.build_held.fill(false);
            self.pending = Input::default();
            self.held.remove(&LeftMouse);
            return Input::default();
        }
        let mut input = std::mem::take(&mut self.pending);
        // The selected slot persists in local_cmd[5] while prepare-time
        // commands are sampled but not yet simulated.
        if g.rules.preparation > 0. {
            self.pending.slot = input.slot;
        }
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
            grab: self.held(Action::Use),
            ..input.movement
        };
        // Releasing a charged throw normally fires it. Editing or positioning
        // the launcher cancels the charge even if the click ended this tick.
        if self.ui.editing_timber() || input.build == Some(Build::Edit) || self.ui.delivery.placing
        {
            input.fire = Trigger::Cancel;
        } else if self.held(Action::Fire) {
            input.fire = Trigger::Held;
        }
        input.assist |= self.held(Action::Assist);
        input
    }
}

#[cfg(test)]
mod tests {
    mod construction;
    mod network;
    use super::*;
    use snowstrike::throws::Kind;

    fn tap(c: &mut Controls, g: &mut Training, b: Button) {
        c.button(g, b, true);
        c.button(g, b, false);
    }

    fn click(c: &mut Controls, g: &mut Training, x: f32, y: f32) {
        c.ui.hover(g, vec2(x, y));
        tap(c, g, LeftMouse);
    }

    #[test]
    fn rebound_post_and_wire_taps_survive_release_between_ticks() {
        let mut g = Training::new(&[], false);
        let mut c = Controls::default();
        c.ui.bindings
            .swap(Action::Use as usize, Action::Assist as usize);
        tap(&mut c, &mut g, Key(KeyF));
        let post = c.sample(&g);
        assert!(post.assist && !post.movement.grab_pressed);
        tap(&mut c, &mut g, Key(KeyE));
        let tap = c.sample(&g);
        assert!(tap.movement.grab_pressed && !tap.movement.grab && !tap.assist);
        assert!(!c.sample(&g).movement.grab_pressed);
        c.button(&mut g, Key(KeyE), true);
        assert!(c.sample(&g).movement.grab_pressed);
        let held = c.sample(&g);
        assert!(held.movement.grab && !held.movement.grab_pressed);
    }

    #[test]
    fn loadout_cards_and_catalog_share_one_kit_through_match_and_restart() {
        use equipment::Panel;
        let mut g = Training::practice(&[], Default::default(), 32);
        let mut c = Controls::default();
        c.ui.show_practice(&mut g);
        click(&mut c, &mut g, 542., 500.);
        assert!(!c.ui.kit_edited);
        click(&mut c, &mut g, 207., 432.);
        tap(&mut c, &mut g, Key(Enter));
        assert_eq!(c.ui.kit.guns, [Gun::Blizzard]);
        click(&mut c, &mut g, 880., 557.);
        assert_eq!(c.ui.kit.guns, [Gun::Polar]);
        click(&mut c, &mut g, 576., 202.);
        click(&mut c, &mut g, 200., 433.);
        assert_eq!(c.ui.kit.guns, [Gun::Polar, Gun::Frost]);
        click(&mut c, &mut g, 1050., 338.);
        assert_eq!(c.ui.kit.guns, [Gun::Polar]);
        click(&mut c, &mut g, 253., 108.);
        click(&mut c, &mut g, 138., 591.);
        click(&mut c, &mut g, 913., 531.);
        let kit = [Gun::Polar, Gun::Guided];
        assert!(c.ui.kit_edited);
        assert_eq!(c.ui.kit.guns, kit);
        click(&mut c, &mut g, 106., 108.);
        assert_eq!(
            c.ui.equipment().unwrap().panel,
            Panel::Loadout(Slot::Secondary)
        );
        click(&mut c, &mut g, 244., 42.);
        assert!(c.ui.equipment().is_none() && g.paused);
        click(&mut c, &mut g, 520., 455.);
        assert!(!g.paused);
        assert_eq!(g.players[0].guns.equipped().collect::<Vec<_>>(), kit);
        assert_eq!(c.sample(&g).fire, Trigger::Up);
        tap(&mut c, &mut g, Key(Digit3));
        g.step(c.sample(&g));
        assert_eq!(g.players[0].guns.current(), Some(Gun::Guided));
        g.restart();
        assert_eq!(g.players[0].guns.equipped().collect::<Vec<_>>(), kit);
        assert_eq!(g.players[0].guns.slot, Slot::Hands);
        tap(&mut c, &mut g, Key(Escape));
        click(&mut c, &mut g, 552., 347.);
        assert_eq!(c.ui.kit.guns, kit);
    }

    #[test]
    fn fifth_slot_uses_the_gadget_catalog_and_never_opens_the_ammo_wheel() {
        use equipment::{Model, Panel};
        use snowstrike::weapons::Gadget;
        let mut g = Training::practice(&[Kind::Ice], Default::default(), 4);
        let mut c = Controls::default();
        c.ui.show_practice(&mut g);
        click(&mut c, &mut g, 542., 500.);
        click(&mut c, &mut g, 1006., 204.);
        click(&mut c, &mut g, 922., 405.);
        assert_eq!(c.ui.kit.gadget, Some(Gadget::Fort));
        click(&mut c, &mut g, 398., 113.);
        let editor = c.ui.equipment().unwrap();
        assert_eq!(editor.panel, Panel::Gadgets);
        let preview = editor.preview().unwrap();
        assert_eq!(preview.model, Model::Gadget(Gadget::Fort));
        assert_eq!(preview.angle, vec2(0.8, -0.105));
        click(&mut c, &mut g, 955., 527.);
        assert_eq!(c.ui.kit.gadget, None);
        click(&mut c, &mut g, 136., 234.);
        click(&mut c, &mut g, 955., 527.);
        assert_eq!(c.ui.kit.gadget, Some(Gadget::Turret));
        click(&mut c, &mut g, 94., 105.);
        assert_eq!(
            c.ui.equipment().unwrap().panel,
            Panel::Loadout(Slot::Gadget)
        );
        click(&mut c, &mut g, 1011., 338.);
        assert_eq!(c.ui.kit.gadget, None);
        click(&mut c, &mut g, 212., 415.);
        tap(&mut c, &mut g, Key(Escape));
        click(&mut c, &mut g, 518., 454.);
        assert_eq!(g.players[0].guns.gadget, Some(Gadget::Rocket));
        tap(&mut c, &mut g, Key(Digit5));
        g.step(c.sample(&g));
        assert_eq!(g.players[0].guns.slot, Slot::Gadget);
        c.right_mouse(&mut g, true);
        assert!(g.view.aiming);
        c.button(&mut g, Key(KeyR), true);
        for _ in 0..24 {
            g.step(c.sample(&g));
        }
        assert!(!g.wheel.down);
        c.button(&mut g, Key(KeyR), false);
        assert!(!c.sample(&g).reload);
        c.scroll(&mut g, -1.);
        g.step(c.sample(&g));
        assert_eq!(g.players[0].guns.slot, Slot::Hands);
        assert!(!g.view.aiming);
        c.scroll(&mut g, 1.);
        g.step(c.sample(&g));
        assert_eq!(g.players[0].guns.slot, Slot::Gadget);
        g.players[0].guns.gadget = Some(Gadget::Fort);
        c.right_mouse(&mut g, true);
        assert!(!g.view.aiming);
    }

    #[test]
    fn editing_the_wheel_preserves_snow_and_updates_the_match_stock() {
        use equipment::sector;
        let mut g = Training::practice(
            &[Kind::Ice, Kind::Stone, Kind::Bounce],
            Default::default(),
            32,
        );
        let mut c = Controls::default();
        c.ui.show_practice(&mut g);
        click(&mut c, &mut g, 542., 500.);
        click(&mut c, &mut g, 146., 202.);
        click(&mut c, &mut g, 455., 576.);
        assert_eq!(
            c.ui.kit.ammo,
            [Kind::Snow, Kind::Bounce, Kind::Stone, Kind::Ice]
        );
        click(&mut c, &mut g, 610., 576.);
        assert_eq!(
            c.ui.kit.ammo,
            [Kind::Snow, Kind::Ice, Kind::Stone, Kind::Bounce]
        );
        let p = sector(2, 4);
        click(&mut c, &mut g, p.x, p.y);
        assert_eq!(c.ui.equipment().unwrap().kind, Kind::Stone);
        click(&mut c, &mut g, 928., 530.);
        for i in [9, 7, 8, 2, 0] {
            click(&mut c, &mut g, 130., 177. + i as f32 * 47.);
            click(&mut c, &mut g, 928., 530.);
        }
        let order = [
            Kind::Snow,
            Kind::Ice,
            Kind::Bounce,
            Kind::Frag,
            Kind::Grenade,
            Kind::Smoke,
        ];
        assert_eq!(c.ui.kit.ammo, order);
        tap(&mut c, &mut g, Key(Escape));
        click(&mut c, &mut g, 520., 455.);
        assert_eq!(g.kinds, order);
        assert_eq!(g.players[0].hand.bag[Kind::Stone as usize], 0);
        assert_eq!(g.players[0].hand.bag[Kind::Smoke as usize], 3);
        assert_eq!(g.players[0].hand.bag[Kind::Grenade as usize], 4);
        assert_eq!(g.players[0].hand.bag[Kind::Frag as usize], 2);
    }

    #[test]
    fn dragging_a_model_and_opening_settings_never_equips_or_fires_it() {
        use equipment::Model;
        let mut g = Training::practice(&[], Default::default(), 32);
        let mut c = Controls::default();
        c.ui.show_practice(&mut g);
        click(&mut c, &mut g, 542., 500.);
        click(&mut c, &mut g, 249., 110.);
        let preview = |c: &Controls| c.ui.equipment().unwrap().preview().unwrap();
        assert_eq!(preview(&c).model, Model::Gun(Gun::Frost));
        c.ui.hover(&mut g, vec2(550., 350.));
        c.button(&mut g, LeftMouse, true);
        c.ui.hover(&mut g, vec2(939., 527.));
        c.button(&mut g, LeftMouse, false);
        let rotated = preview(&c);
        assert!((rotated.angle.x - 2.628).abs() < 0.00001);
        assert_eq!(rotated.angle.y, 1.48);
        click(&mut c, &mut g, 1095., 43.);
        assert_eq!(c.ui.page, Page::Settings);
        assert!(c.ui.equipment().is_none());
        tap(&mut c, &mut g, Key(Escape));
        assert_eq!(preview(&c), rotated);
        click(&mut c, &mut g, 551., 107.);
        assert_eq!(preview(&c).model, Model::Orb(Kind::Ice));
        assert_eq!(preview(&c).angle, vec2(0.46, -0.105));
        assert!(!c.ui.kit_edited);
        tap(&mut c, &mut g, Key(Escape));
        click(&mut c, &mut g, 520., 455.);
        assert!(!c.ui.exit && !g.paused);
        assert_eq!(c.sample(&g).fire, Trigger::Up);
        assert_eq!(g.players[0].guns.equipped().count(), 0);
    }

    #[test]
    fn results_use_the_bound_scoreboard_key_and_only_the_visible_leave_button() {
        for leave_from_table in [true, false] {
            let mut g = Training::practice(&[], Default::default(), 12);
            let mut c = Controls::default();
            c.ui.show_practice(&mut g);
            click(&mut c, &mut g, 542., 445.);
            g.scores = [0, 25];
            g.update_view(2.);
            c.ui.bindings[Action::Table as usize] = Key(KeyB);
            c.button(&mut g, Key(Tab), true);
            assert!(!c.ui.table);
            click(&mut c, &mut g, 552., 560.);
            assert!(g.finished());
            c.button(&mut g, Key(KeyB), true);
            for _ in 0..4 {
                g.step(c.sample(&g));
                assert!(c.ui.table);
            }
            click(&mut c, &mut g, 552., 612.);
            assert!(g.finished());
            if leave_from_table {
                click(&mut c, &mut g, 552., 560.);
            } else {
                c.button(&mut g, Key(KeyB), false);
                assert!(!c.ui.table);
                click(&mut c, &mut g, 552., 612.);
            }
            assert!(g.paused && !g.finished() && !c.ui.exit && !c.ui.table);
            assert_eq!(c.ui.page, Page::Practice);
        }
    }

    #[test]
    fn practice_menu_cycles_settings_and_uses_the_same_kit_after_leaving() {
        let mut g = Training::practice(&[Kind::Smoke], Default::default(), 42);
        g.settings.sensitivity = 4.;
        let mut c = Controls::default();
        c.ui.show_practice(&mut g);
        assert!(g.paused);
        tap(&mut c, &mut g, Key(Enter));
        c.ui.type_text("Снежинка");
        tap(&mut c, &mut g, Key(Enter));
        assert_eq!(c.ui.identity.nick, "Снежинка");
        tap(&mut c, &mut g, Key(ArrowDown));
        assert_eq!(c.ui.index, 1);
        tap(&mut c, &mut g, Key(ArrowRight));
        assert_eq!((c.ui.map, c.ui.mode), (Map::District, Mode::Assault));
        tap(&mut c, &mut g, Key(ArrowRight));
        assert_eq!((c.ui.map, c.ui.mode), (Map::Outskirts, Mode::Mega));
        tap(&mut c, &mut g, Key(ArrowRight));
        assert_eq!(c.ui.mode, Mode::Deathmatch);
        assert_eq!(c.ui.map, Map::Courtyard);
        c.ui.hover(&mut g, vec2(552., 171.));
        c.scroll(&mut g, 1.);
        assert_eq!(c.ui.map, Map::Station);
        tap(&mut c, &mut g, LeftMouse);
        assert_eq!(c.ui.map, Map::Fortress);
        tap(&mut c, &mut g, Key(ArrowDown));
        assert_eq!(c.ui.index, 2);
        tap(&mut c, &mut g, Key(ArrowDown));
        assert_eq!(c.ui.index, 3);
        for _ in 0..4 {
            tap(&mut c, &mut g, Key(ArrowLeft));
        }
        assert_eq!(c.ui.bots, 9);
        c.ui.hover(&mut g, vec2(552., 317.));
        c.scroll(&mut g, 1.);
        assert_eq!(c.ui.difficulty, Difficulty::Expert);
        c.ui.hover(&mut g, vec2(552., 363.));
        c.scroll(&mut g, -1.);
        assert_eq!(c.ui.identity.side, Side::Azure);
        c.ui.hover(&mut g, vec2(552., 450.));
        tap(&mut c, &mut g, LeftMouse);
        assert!(!g.paused);
        assert_eq!(g.players.len(), 10);
        assert_eq!(g.arena.map, Map::Fortress);
        assert_eq!(
            (g.players[0].nick.as_str(), g.players[0].team),
            ("Снежинка", 1)
        );
        assert_eq!(g.kinds, [Kind::Snow, Kind::Smoke]);
        assert_eq!(g.settings.sensitivity, 4.);
        assert_eq!(c.sample(&g).fire, Trigger::Up);
        tap(&mut c, &mut g, Key(Escape));
        c.ui.hover(&mut g, vec2(552., 347.));
        tap(&mut c, &mut g, LeftMouse);
        assert!(g.paused && !c.ui.exit);
        assert_eq!(c.ui.page, Page::Practice);
        assert_eq!(c.ui.bots, 3);
        assert_eq!(c.ui.map, Map::Park);
        assert_eq!(c.ui.difficulty, Difficulty::Expert);
        c.ui.hover(&mut g, vec2(552., 450.));
        tap(&mut c, &mut g, LeftMouse);
        assert_eq!(g.players.len(), 4);
        assert_eq!(g.kinds, [Kind::Snow, Kind::Smoke]);
        g.scores[1] = 25;
        tap(&mut c, &mut g, Key(Enter));
        assert!(g.paused && !g.finished() && !c.ui.exit);
        assert_eq!(c.ui.page, Page::Practice);
    }

    #[test]
    fn selecting_mega_allows_nineteen_bots_and_switching_back_clamps_the_roster() {
        let mut g = Training::practice(&[], Default::default(), 7);
        let mut c = Controls::default();
        c.ui.show_practice(&mut g);
        c.ui.identity.side = Side::Azure;
        c.ui.hover(&mut g, vec2(552., 220.));
        c.scroll(&mut g, -1.);
        assert_eq!((c.ui.map, c.ui.mode), (Map::Outskirts, Mode::Mega));
        c.ui.hover(&mut g, vec2(552., 267.));
        for _ in 0..4 {
            tap(&mut c, &mut g, Key(ArrowLeft));
        }
        assert_eq!(c.ui.bots, 19);
        c.ui.hover(&mut g, vec2(552., 171.));
        c.scroll(&mut g, -1.);
        assert_eq!((c.ui.mode, c.ui.bots), (Mode::Assault, 9));
        click(&mut c, &mut g, 552., 171.);
        assert_eq!(c.ui.mode, Mode::Mega);
        c.ui.hover(&mut g, vec2(552., 267.));
        for _ in 0..10 {
            c.scroll(&mut g, 1.);
        }
        click(&mut c, &mut g, 552., 449.);
        assert_eq!(g.players.len(), 20);
        assert_eq!(g.players[0].team, 1);
        assert_eq!(g.arena.map, Map::Outskirts);
        assert!(!g.paused);
    }

    #[test]
    fn assault_and_district_select_each_other_and_preserve_explicit_side() {
        let mut g = Training::practice(&[], Default::default(), 7);
        let mut c = Controls::default();
        c.ui.show_practice(&mut g);
        c.ui.identity.side = Side::Azure;
        c.ui.hover(&mut g, vec2(552., 220.));
        c.scroll(&mut g, -1.);
        tap(&mut c, &mut g, Key(ArrowLeft));
        tap(&mut c, &mut g, Key(ArrowLeft));
        assert_eq!((c.ui.map, c.ui.mode), (Map::District, Mode::Assault));
        tap(&mut c, &mut g, Key(ArrowLeft));
        assert_eq!((c.ui.map, c.ui.mode), (Map::Courtyard, Mode::Freeze));
        click(&mut c, &mut g, 552., 220.);
        assert_eq!((c.ui.map, c.ui.mode), (Map::District, Mode::Assault));
        c.ui.hover(&mut g, vec2(552., 171.));
        c.scroll(&mut g, -1.);
        assert_eq!((c.ui.map, c.ui.mode), (Map::Park, Mode::Deathmatch));
        click(&mut c, &mut g, 552., 171.);
        click(&mut c, &mut g, 552., 449.);
        assert!(!g.paused);
        assert_eq!((g.arena.map, g.rules.mode), (Map::District, Mode::Assault));
        assert_eq!(g.players[0].team, 1);
        assert_eq!(g.players[0].position, g.arena.spawn(1, 0).0);
        assert_eq!(g.rules.preparation, 5.);
        g.restart();
        assert_eq!(g.players[0].team, 1);
        assert_eq!(g.arena.map, Map::District);
    }

    #[test]
    fn preparation_allows_looking_and_remembers_the_last_weapon_but_not_taps() {
        let mut g = Training::practice(
            &[],
            Practice {
                mode: Mode::Assault,
                bots: 0,
                ..Default::default()
            },
            42,
        );
        let mut c = Controls::default();
        let (start, yaw) = (g.players[0].position, g.players[0].yaw);
        c.motion(&mut g, vec2(100., -50.));
        tap(&mut c, &mut g, Key(Digit4));
        tap(&mut c, &mut g, LeftMouse);
        g.step(c.sample(&g));
        g.update_view(snowstrike::DT as f32);
        let p = &g.players[0];
        assert!((p.yaw - yaw + 0.204).abs() < 1e-6);
        assert!((p.pitch - 0.102).abs() < 1e-6);
        assert!(
            g.view
                .camera
                .orientation
                .angle_between(rotation(p.pitch, p.yaw, 0.))
                < 0.001
        );
        for _ in 1..300 {
            g.step(c.sample(&g));
        }
        assert_eq!(g.players[0].position, start);
        assert_eq!(g.players[0].guns.slot, Slot::Hands);
        assert_eq!(g.players[0].shield, 1.45);
        assert_eq!(g.players[0].hand.shots, 0);
        let active = c.sample(&g);
        assert_eq!(active.fire, Trigger::Up);
        g.step(active);
        assert_eq!(g.players[0].guns.slot, Slot::Blade);
    }

    #[test]
    fn mode_row_cycles_with_keys_mouse_and_wheel_and_help_respects_rebinding() {
        let mut g = Training::practice(&[], Default::default(), 7);
        let mut c = Controls::default();
        c.ui.show_practice(&mut g);
        c.ui.hover(&mut g, vec2(552., 220.));
        c.scroll(&mut g, -1.);
        assert_eq!(c.ui.mode, Mode::Mega);
        c.scroll(&mut g, -1.);
        assert_eq!(c.ui.mode, Mode::League);
        tap(&mut c, &mut g, Key(ArrowRight));
        assert_eq!(c.ui.mode, Mode::Mega);
        tap(&mut c, &mut g, Key(ArrowRight));
        assert_eq!(c.ui.mode, Mode::Deathmatch);
        click(&mut c, &mut g, 552., 220.);
        assert_eq!(c.ui.mode, Mode::Capture);
        c.scroll(&mut g, 1.);
        assert_eq!(c.ui.mode, Mode::Freeze);
        click(&mut c, &mut g, 552., 449.);
        assert_eq!(g.rules.mode, Mode::Freeze);
        c.ui.bindings[Action::Assist as usize] = Key(KeyB);
        tap(&mut c, &mut g, Key(KeyE));
        assert!(!c.sample(&g).assist);
        tap(&mut c, &mut g, Key(KeyB));
        assert!(c.sample(&g).assist);
        assert!(!c.sample(&g).assist);
        c.button(&mut g, Key(KeyB), true);
        for _ in 0..3 {
            assert!(c.sample(&g).assist);
        }
        g.wheel.down = true;
        g.wheel.held = 0.3;
        // The radial wheel ignores taps but the held command keeps its help bit.
        assert!(c.sample(&g).assist);
        c.button(&mut g, Key(KeyB), false);
        tap(&mut c, &mut g, Key(KeyB));
        assert!(!c.sample(&g).assist);
        g.restart();
        assert_eq!(g.rules.mode, Mode::Freeze);
        tap(&mut c, &mut g, Key(Escape));
        click(&mut c, &mut g, 552., 347.);
        assert_eq!(c.ui.mode, Mode::Deathmatch);
    }

    #[test]
    fn practice_rejects_blank_names_and_counts_characters_instead_of_bytes() {
        let mut g = Training::practice(&[], Default::default(), 12);
        let mut c = Controls::default();
        c.ui.show_practice(&mut g);
        tap(&mut c, &mut g, Key(Enter));
        c.ui.type_text("  ");
        c.ui.hover(&mut g, vec2(720., 448.));
        tap(&mut c, &mut g, LeftMouse);
        assert!(c.ui.name_missing && g.paused);
        c.ui.hover(&mut g, vec2(440., 120.));
        tap(&mut c, &mut g, LeftMouse);
        c.ui.type_text("1234567890абвгдеёж\n");
        assert_eq!(c.ui.identity.nick, "1234567890абвгде");
        tap(&mut c, &mut g, Key(Backspace));
        c.ui.type_text("ё");
        tap(&mut c, &mut g, Key(Escape));
        assert_eq!(c.ui.identity.nick, "1234567890абвгдё");
        assert!(g.paused && !c.ui.editing && !c.ui.exit);
        c.ui.hover(&mut g, vec2(720., 448.));
        tap(&mut c, &mut g, LeftMouse);
        assert!(!g.paused);
        assert_eq!(g.players[0].team, 0);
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
        assert_eq!(input.slot, None);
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
        assert_eq!(input.slot, None);
        assert_eq!(input.fire, Trigger::Up);
        assert!(!g.wheel.open());
    }

    #[test]
    fn quick_slots_skip_empty_keys_but_keep_their_physical_numbers() {
        let mut c = Controls::default();
        let mut g = Training::new(&[], false);
        g.players[0].guns = Arsenal::from_guns([Gun::Frost]);
        tap(&mut c, &mut g, Key(Digit2));
        assert_eq!(c.sample(&g).slot, None);
        c.scroll(&mut g, -1.);
        g.step(c.sample(&g));
        assert_eq!(g.players[0].guns.slot, Slot::Secondary);
        c.scroll(&mut g, -1.);
        c.scroll(&mut g, -1.);
        g.step(c.sample(&g));
        assert_eq!(g.players[0].guns.slot, Slot::Hands);
        c.scroll(&mut g, 1.);
        g.step(c.sample(&g));
        assert_eq!(g.players[0].guns.slot, Slot::Blade);
        tap(&mut c, &mut g, Key(Digit3));
        g.step(c.sample(&g));
        assert_eq!(g.players[0].guns.current(), Some(Gun::Frost));
        c.middle_mouse(&mut g);
        assert_eq!(g.view.scope_index, 0);
    }

    #[test]
    fn tap_reload_and_held_wheel_share_a_key_without_changing_slots() {
        let mut c = Controls::default();
        let mut g = Training::new(&[Kind::Grenade, Kind::Ice], false);
        g.players[0].guns = Arsenal::from_guns([Gun::Polar]);
        c.right_mouse(&mut g, true);
        assert!(!g.view.aiming);
        tap(&mut c, &mut g, Key(Digit2));
        g.step(c.sample(&g));
        c.right_mouse(&mut g, true);
        for expected in [1, 2, 0] {
            c.middle_mouse(&mut g);
            assert_eq!(g.view.scope_index, expected);
        }
        for _ in 0..15 {
            g.step(c.sample(&g));
            g.update_view(snowstrike::DT as f32);
        }
        assert_eq!(g.view.zoom, 2.);
        tap(&mut c, &mut g, LeftMouse);
        g.step(c.sample(&g));
        assert_eq!(g.players[0].guns.stock(Gun::Polar), 3);
        tap(&mut c, &mut g, Key(KeyR));
        g.step(c.sample(&g));
        assert_eq!(g.players[0].guns.refill, Gun::Polar.reload_time());
        assert!(!c.sample(&g).reload);
        c.button(&mut g, Key(KeyR), true);
        for _ in 0..15 {
            g.step(c.sample(&g));
        }
        assert!(!g.view.aiming && g.wheel.open());
        c.middle_mouse(&mut g);
        assert_eq!(g.view.scope_index, 0);
        c.motion(&mut g, vec2(-100., 100.));
        c.button(&mut g, Key(KeyR), false);
        for _ in 0..33 {
            g.step(c.sample(&g));
        }
        assert_eq!(g.players[0].kind(), Kind::Ice);
        assert_eq!(g.players[0].guns.slot, Slot::Primary);
        c.right_mouse(&mut g, true);
        g.update_view(0.25);
        assert_eq!(g.view.zoom, 2.);
        c.unfocus(&mut g);
        assert!(g.paused && !g.view.aiming && g.view.zoom == 1.);
    }

    #[test]
    fn remapped_response_key_does_not_trigger_a_bound_action() {
        let mut c = Controls::default();
        let mut g = Training::new(&[], false);
        g.players[1].guns = Arsenal::from_guns([Gun::Guided]);
        g.players[1].guns.slot = Slot::Secondary;
        g.sim.launch(&g.arena, &mut g.players, 1, Trigger::Tap);
        g.step(Input::default());
        let warning = g.sim.warning(&g.players[0]).unwrap();
        let occupied = c.ui.response_key(warning.challenge, g.rules.mode);
        c.ui.bindings[Action::Heal as usize] = occupied;
        let free = c.ui.response_key(warning.challenge, g.rules.mode);
        assert_ne!(occupied, free);
        tap(&mut c, &mut g, occupied);
        assert!(c.sample(&g).heal);
        assert_eq!(g.sim.warning(&g.players[0]), Some(warning));
        tap(&mut c, &mut g, free);
        assert!(!c.sample(&g).heal);
        assert_eq!(g.sim.warning(&g.players[0]), None);
        assert_eq!(g.sim.balls[0].gravity, 12.);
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
