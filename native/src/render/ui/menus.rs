//! Match panels. Rows use the very same rectangles as pointer hit testing.
use glam::vec2;
use snowstrike::{
    training::{Ceremony, Training},
    view::smooth,
};

use super::{
    BLUE, GOLD, INK, RED, SNOW, SOFT,
    canvas::{Align::*, Canvas, Tint, color},
};
use crate::interface::{
    ACTIONS, Action, CEREMONY_BUTTON, END_BUTTON, OPTIONS, Overlay, PAUSE, PRACTICE, PROMO, Page,
    SLIDERS, TRACK, values,
};

const TEAMS: [&str; 2] = ["Коралл", "Лазурь"];

pub(super) fn button(
    c: &mut Canvas,
    r: [f32; 4],
    label: &str,
    selected: bool,
    accent: bool,
    arrow: bool,
) -> Tint {
    let [x, y, w, h] = r;
    let (edge, fill, fg) = if selected {
        (SNOW, GOLD, INK)
    } else if accent {
        (BLUE, color(0x434343), SNOW)
    } else {
        (color(0x717171), color(0x2e2e2e), SNOW)
    };
    c.card(r, edge, fill, 8.);
    let at = y + h * 0.5;
    c.text(
        label,
        vec2(x + 18., at + 6.),
        if h >= 39. { 19 } else { 16 },
        fg,
        accent,
        Left,
    );
    if arrow && (accent || selected) {
        c.text("›", vec2(x + w - 15., at + 7.), 22, fg, true, Right);
    }
    if selected { INK } else { BLUE }
}

fn slider(c: &mut Canvas, y: f32, i: usize, value: f32, ui: &Overlay) {
    let [min, max, _] = SLIDERS[i];
    let [start, width] = TRACK;
    let fill = ((value - min) / (max - min) * width).round();
    let x = start + fill;
    let chosen = i == ui.index;
    let tint = if chosen { INK } else { BLUE };
    let text = match i {
        0 => format!("{value:.0}°"),
        1 => format!("{value:.1}"),
        _ => format!("{value:.0}%"),
    };
    c.panel(
        [start, y - 4., width, 8.],
        if chosen {
            INK.with_w(64. / 255.)
        } else {
            color(0x555555)
        },
    );
    c.panel([start, y - 4., fill, 8.], tint);
    let half = if chosen && ui.dragging { 13. } else { 10. };
    c.plate([x - 8., y - half, 16., half * 2.], tint, 4.);
    c.line(
        vec2(x + 1., y - 5.),
        vec2(x - 1., y + 5.),
        if chosen { GOLD } else { INK },
        2.,
    );
    c.text(&text, vec2(802., y + 6.), 18, tint, false, Mid);
}

fn toggle(c: &mut Canvas, y: f32, value: bool, chosen: bool, tint: Tint) {
    c.text(
        if value { "Вкл" } else { "Выкл" },
        vec2(760., y + 6.),
        18,
        tint,
        false,
        Mid,
    );
    for side in [-1., 1.] {
        let p = vec2(760. + 56. * side, y);
        let fill = if chosen {
            INK.with_w(31. / 255.)
        } else {
            Tint::ONE.with_w(38. / 255.)
        };
        c.plate([p.x - 19., y - 15., 38., 30.], fill, 5.);
        c.path(
            &[
                p + vec2(-side * 3., -6.),
                p + vec2(side * 3., 0.),
                p + vec2(-side * 3., 6.),
            ],
            2.5,
            |_| tint,
        );
    }
}

fn settings(c: &mut Canvas, g: &Training, ui: &Overlay) {
    let s = &g.settings;
    for (i, &label) in OPTIONS.iter().enumerate() {
        let row = ui.page.row(i);
        let selected = i == ui.index;
        let tint = button(c, row, label, selected, i == 8, i >= 6);
        let y = row[1] + row[3] * 0.5;
        match i {
            0..=2 => slider(c, y, i, values(s)[i], ui),
            3..=5 => toggle(c, y, [s.fullscreen, s.bob, s.fx][i - 3], selected, tint),
            _ => {}
        }
    }
    let [x, y, w, h] = PROMO;
    c.panel(PROMO, color(if ui.editing { 0x68dbff } else { 0x505050 }));
    c.panel([x + 2., y + 2., w - 4., h - 4.], color(0x1f1f1f));
    let (label, tint) = if ui.promo.is_empty() {
        ("Промокод", SOFT)
    } else {
        (ui.promo.as_str(), SNOW)
    };
    c.text(label, vec2(x + 12., y + 29.), 18, tint, false, Left);
    if ui.editing {
        let at = x + 12. + c.width(&ui.promo, 18, false);
        c.panel([at, y + 11., 1., 22.], SNOW);
    }
    if ui.login_required {
        c.text(
            "Требуется вход в аккаунт",
            vec2(574., 537.),
            16,
            GOLD,
            false,
            Mid,
        );
    }
}

fn controls(c: &mut Canvas, ui: &Overlay) {
    for (i, &label) in ACTIONS.iter().enumerate() {
        let row = ui.page.row(i);
        let selected = i == ui.index;
        let tint = button(c, row, label, selected, false, false);
        let text = if selected && ui.rebinding {
            "Нажмите…".to_owned()
        } else {
            ui.key_name(i)
        };
        c.text(&text, vec2(829., row[1] + 20.), 16, tint, false, Right);
    }
    c.plate([305., 527., 45., 24.], SNOW, 4.);
    c.text("1–5", vec2(327.5, 544.), 14, INK, true, Mid);
    for (x, key, label) in [
        (355., "Колесо", "Предмет"),
        (570., "ПКМ", "Прицел"),
        (731., "Esc", "Меню"),
    ] {
        let w = (c.width(key, 14, true) + 16.).max(30.);
        c.plate([x, 527., w, 24.], SNOW, 4.);
        c.text(key, vec2(x + w * 0.5, 545.), 14, INK, true, Mid);
        c.text(label, vec2(x + w + 8., 545.), 15, SNOW, false, Left);
    }
    let i = ACTIONS.len();
    button(c, ui.page.row(i), "Готово", ui.index == i, false, true);
    if ui.reserved {
        c.plate([426., 1., 300., 35.], INK, 7.);
        c.text("Эта клавиша занята", vec2(576., 25.), 17, GOLD, false, Mid);
    }
}

fn practice(c: &mut Canvas, ui: &Overlay) {
    let team = ui.identity.side.team();
    let bots = if ui.bots == 0 {
        "Выкл.".to_owned()
    } else {
        ui.bots.to_string()
    };
    let nick = format!("{}{}", ui.identity.nick, if ui.editing { "|" } else { "" });
    let values = [
        nick.as_str(),
        ui.map.title(),
        ui.mode.title(),
        &bots,
        ["Лёгкий", "Средний", "Эксперт"][ui.difficulty as usize],
        team.map_or("Авто", |t| TEAMS[t as usize]),
    ];
    for (i, label) in PRACTICE.iter().enumerate() {
        let row = ui.page.row(i);
        let tint = button(c, row, label, ui.index == i, i == 6, i >= 6);
        if let Some(value) = values.get(i) {
            c.text(value, vec2(829., row[1] + 26.), 18, tint, false, Right);
        }
    }
    if let Some(t) = team {
        c.circle(vec2(725., 363.), 7., [RED, BLUE][t as usize]);
    }
    if ui.name_missing {
        c.plate([426., 1., 300., 35.], INK, 7.);
        c.text("Введите имя", vec2(576., 25.), 17, GOLD, false, Mid);
    }
}

pub fn options(c: &mut Canvas, g: &Training, ui: &Overlay) {
    c.panel([0., 0., 1152., 648.], color(0x090909).with_w(143. / 255.));
    if ui.page == Page::Online {
        return super::network::draw(c, g, ui);
    }
    let h = if ui.page == Page::Pause { 372. } else { 608. };
    c.card([263., 20., 626., h], color(0x878787), INK, 19.);
    for (i, tint) in [BLUE, BLUE, RED].into_iter().enumerate() {
        c.plate([297. + i as f32 * 17., 20., 19., 7.], tint, 4.);
    }
    let heading = match ui.page {
        Page::Pause => "Меню матча",
        Page::Settings => "Настройки",
        Page::Controls => "Управление",
        Page::Practice => "Тренировка",
        Page::Online => unreachable!(),
    };
    c.text(heading, vec2(302., 79.), 33, SNOW, true, Left);
    match ui.page {
        Page::Pause => {
            c.text("Пауза", vec2(310., 121.), 18, SOFT, false, Left);
            for (i, &label) in PAUSE.iter().enumerate() {
                let label = if i == 3 { ui.leave_label() } else { label };
                button(c, ui.page.row(i), label, ui.index == i, i == 0, true);
            }
        }
        Page::Settings => settings(c, g, ui),
        Page::Controls => controls(c, ui),
        Page::Practice => practice(c, ui),
        Page::Online => unreachable!(),
    }
    if !ui.network.error.is_empty() {
        let label = c.fit(&ui.network.error, 17, 580.);
        c.plate([273., 2., 606., 36.], INK, 7.);
        c.text(label, vec2(576., 26.), 17, GOLD, false, Mid);
    }
}

pub fn results(c: &mut Canvas, g: &Training, ui: &Overlay, stage: &Ceremony) {
    let accent = [RED, BLUE][stage.team];
    let won = stage.team == g.players[0].team as usize;
    let t = smooth(0.12, 0.78, stage.time);
    let dark = color(0x171717).with_w(239. / 255.);
    c.panel([0., 0., 1152., 130.], dark.with_w(218. / 255.));
    c.text(
        if won {
            "ПОБЕДА"
        } else {
            "ПОРАЖЕНИЕ"
        },
        vec2(576., 79. - 20. * (1. - t)),
        56,
        SNOW,
        true,
        Mid,
    );
    c.text(
        &TEAMS[stage.team].to_uppercase(),
        vec2(576., 114.),
        20,
        accent,
        true,
        Mid,
    );
    for p in &stage.winners {
        let Some(at) = g.view.camera.screen(p.position) else {
            continue;
        };
        let y = (at.y + 7.).clamp(437., 485.) + 30. * (1. - t);
        let x = at.x.clamp(95., 1057.);
        c.card([x - 89., y, 178., 55.], accent, dark, 8.);
        let mut size = 16;
        while size > 10 && c.width(&p.nick, size, true) > 164. {
            size -= 1;
        }
        c.text(&p.nick, vec2(x, y + 22.), size, SNOW, true, Mid);
        c.text("Устр", vec2(x - 76., y + 43.), 13, SOFT, false, Left);
        c.text(
            &p.kills.to_string(),
            vec2(x - 9., y + 43.),
            14,
            accent,
            true,
            Right,
        );
        c.text("Выб", vec2(x + 10., y + 43.), 13, SOFT, false, Left);
        c.text(
            &p.deaths.to_string(),
            vec2(x + 74., y + 43.),
            14,
            SNOW,
            true,
            Right,
        );
    }
    c.panel([0., 557., 1152., 91.], dark);
    let key = ui.key_name(Action::Table as usize);
    let w = c.width(&key, 14, true) + 22.;
    c.plate([36., 590., w, 28.], SOFT, 4.);
    c.text(&key, vec2(36. + w * 0.5, 608.9), 14, INK, true, Mid);
    c.text("Таблица", vec2(48. + w, 610.), 16, SNOW, false, Left);
    button(c, CEREMONY_BUTTON, ui.leave_label(), true, false, true);
    c.text(
        &format!("Осталось {} с", g.end_left.ceil() as u32),
        vec2(1110., 611.),
        16,
        SOFT,
        false,
        Right,
    );
    c.panel(
        [0., 0., 1152., 648.],
        glam::vec4(0.07, 0.07, 0.07, 1. - smooth(0.04, 0.55, stage.time)),
    );
}

pub fn board(c: &mut Canvas, g: &Training, ui: &Overlay) {
    c.card(
        [217., 54., 718., 537.],
        color(0x878787),
        color(0x181818).with_w(249. / 255.),
        18.,
    );
    let heading = if !g.finished() {
        "ТАБЛИЦА"
    } else if g.winner().is_none() {
        "НИЧЬЯ"
    } else {
        "ПОБЕДА"
    };
    if let Some(team) = g.winner() {
        c.text(
            &TEAMS[team].to_uppercase(),
            vec2(576., 124.),
            16,
            [RED, BLUE][team],
            true,
            Mid,
        );
    }
    c.text(heading, vec2(576., 100.), 29, SNOW, true, Mid);
    if !g.finished()
        && let Some(s) = &g.rules.assault
    {
        c.text("Резерв наступающих", vec2(548., 124.), 15, RED, false, Mid);
        c.plate([644., 106., 46., 23.], RED, 4.);
        c.text(&s.lives.to_string(), vec2(667., 122.4), 14, INK, true, Mid);
    }
    for (i, tint) in [RED, BLUE].into_iter().enumerate() {
        let x = 242. + 340. * i as f32;
        c.text(TEAMS[i], vec2(x + 9., 150.), 16, tint, true, Left);
        for (dx, label) in [(219., "Устр."), (267., "Выб."), (319., "Пинг")] {
            c.text(label, vec2(x + dx, 150.), 14, SOFT, false, Right);
        }
        for (row, p) in g
            .players
            .iter()
            .filter(|p| p.team as usize == i)
            .enumerate()
        {
            let y = 181. + 31. * row as f32;
            let fill = if p.id == g.players[0].id {
                0x424242
            } else {
                0x2a2a2a
            };
            c.plate([x, y - 21., 329., 28.], color(fill), 7.);
            c.plate([x, y - 21., 10., 28.], tint, 4.);
            let nick = c.fit(&p.nick, 15, 173.);
            c.text(nick, vec2(x + 14., y), 15, tint, false, Left);
            for (dx, value) in [
                (219., p.kills.to_string()),
                (267., p.deaths.to_string()),
                (
                    319.,
                    if p.id < 0 {
                        "БОТ".to_owned()
                    } else {
                        p.ping_ms.to_string()
                    },
                ),
            ] {
                c.text(&value, vec2(x + dx, y), 15, SNOW, false, Right);
            }
        }
    }
    if g.finished() {
        c.text(
            &format!("Следующий матч через {} с", g.end_left.ceil() as u32),
            vec2(576., 530.),
            18,
            SOFT,
            false,
            Mid,
        );
        button(c, END_BUTTON, ui.leave_label(), true, false, true);
    }
}
