//! Joining, online pause and the two-column warm-up panel in UI/interface.gd.
use super::{Controls, Overlay, Page, Training};
use crate::session::Launch;
use snowstrike::net::ActionRequest;
use std::net::SocketAddr;

#[derive(Default)]
pub struct Network {
    pub launch: Option<Launch>,
    pub destination: String,
    pub looking_up: bool,
    pub seconds: u64,
    pub error: String,
    pub addresses: Vec<SocketAddr>,
    pub address: usize,
    pub copy_status: Option<&'static str>,
    clipboard: Option<arboard::Clipboard>,
}

impl Network {
    fn copy(&mut self) {
        let Some(address) = self.addresses.get(self.address) else {
            return;
        };
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        let copied = self
            .clipboard
            .as_mut()
            .is_some_and(|c| c.set_text(address.to_string()).is_ok());
        self.copy_status = Some(if copied {
            "Скопировано"
        } else {
            "Ошибка"
        });
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Choice {
    Start,
    Resume,
    Settings,
    Leave,
    Address,
    Copy,
}

pub struct Row {
    pub rect: [f32; 4],
    pub label: &'static str,
    pub primary: bool,
    pub value: Option<String>,
    action: Choice,
}

pub struct Panel {
    pub top: f32,
    pub height: f32,
    pub row_height: f32,
    pub rows: Vec<Row>,
}

impl Panel {
    pub(super) fn can_adjust(&self, index: usize) -> bool {
        self.rows
            .get(index)
            .is_some_and(|r| r.action == Choice::Address)
    }

    pub fn new(g: &Training, ui: &Overlay) -> Self {
        use Choice::*;
        let mut rows = Vec::new();
        let mut add = |rect, label, action| {
            rows.push(Row {
                rect,
                label,
                primary: rows.is_empty(),
                value: None,
                action,
            });
        };
        let mut top = 20.;
        let mut height = 608.;
        let hosted = !ui.network.addresses.is_empty();
        let row_height = if hosted { 20. } else { 24. };
        if g.online.is_none() {
            add([304., 555., 540., 41.], "Отмена", Leave);
            rows[0].primary = false;
        } else if g.lobby {
            let coral = g.players.iter().filter(|p| p.team == 0).count();
            let count = coral.max(g.players.len() - coral).max(1);
            height = 344. + count as f32 * row_height + if hosted { 92. } else { 0. };
            top = (648. - height) * 0.5;
            let y = top + height - 126.;
            if g.is_leader() {
                add([304., y, 266., 46.], "Начать матч", Start);
                add([582., y, 266., 46.], "Вернуться к разминке", Resume);
            } else {
                add([304., y, 544., 46.], "Вернуться к разминке", Resume);
            }
            add([304., y + 56., 266., 41.], "Настройки", Settings);
            add([582., y + 56., 266., 41.], "Выйти", Leave);
            if let Some(addr) = ui.network.addresses.get(ui.network.address) {
                let label = if addr.ip().is_loopback() {
                    "Этот ПК"
                } else if ui.network.addresses.len() > 1 {
                    "Локальная сеть ›"
                } else {
                    "Локальная сеть"
                };
                add([304., y - 92., 355., 36.], label, Address);
                add(
                    [665., y - 92., 179., 36.],
                    ui.network.copy_status.unwrap_or("Копировать"),
                    Copy,
                );
                let n = rows.len() - 2;
                rows[n].value = Some(addr.to_string());
            }
        } else {
            height = 372.;
            add([304., 176., 540., 44.], "Продолжить", Resume);
            add([304., 228., 540., 41.], "Настройки", Settings);
            add([304., 335., 540., 41.], "В главное меню", Leave);
        }
        Self {
            top,
            height,
            row_height,
            rows,
        }
    }
}

impl Overlay {
    pub fn connect(&mut self, g: &mut Training, launch: Launch) {
        self.network = Network {
            launch: Some(launch),
            seconds: 10,
            ..Default::default()
        };
        self.from_setup = true;
        self.open(Page::Online, 0);
        g.pause(true);
    }

    pub(super) fn online_action(&mut self, g: &mut Training, dir: f32) {
        let panel = Panel::new(g, self);
        let Some(row) = panel.rows.get(self.index) else {
            return;
        };
        match row.action {
            Choice::Start => {
                if g.is_leader()
                    && g.lobby
                    && let Some(link) = &mut g.online
                {
                    link.request(ActionRequest::Start);
                }
            }
            Choice::Resume => g.pause(false),
            Choice::Settings => self.open(Page::Settings, 0),
            Choice::Leave => self.leave(g),
            Choice::Address => {
                let count = self.network.addresses.len();
                let step = if dir < 0. { count - 1 } else { 1 };
                self.network.address = (self.network.address + step) % count;
                self.network.copy_status = None;
            }
            Choice::Copy => self.network.copy(),
        }
    }

    pub fn in_session(&self, g: &Training) -> bool {
        g.online.is_some() || self.page == Page::Online
    }
}

impl Controls {
    pub fn change_stage(&mut self, g: &mut Training) {
        self.clear();
        self.ui.open(Page::Pause, 0);
        g.pause(false);
    }

    pub fn disconnected(&mut self, g: &mut Training, reason: String) {
        self.clear();
        self.ui.leave(g);
        self.ui.network.error = reason;
    }
}
