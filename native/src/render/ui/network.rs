use super::{
    BLUE, GOLD, INK, RED, SHADE, SNOW, SOFT,
    canvas::{Align::*, Canvas, color},
    menus::button,
};
use crate::interface::{Overlay, network::Panel};
use glam::{Vec2, vec2};
use snowstrike::training::{Mode, Training};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub(super) const COLORS: [u32; 6] = [0xff9766, 0x66f2bd, 0x77eaff, 0xffcc68, 0xc4a0ff, 0x92f7ee];

pub(super) fn badge(c: &mut Canvas, mode: Mode, at: Vec2, scale: f32) {
    let col = color(COLORS[mode as usize]);
    let dark = color(0x1b1b1b);
    c.transformed(at, Vec2::splat(scale), |c| {
        c.circle(Vec2::ZERO, 19., color(0x151515).with_w(0.97));
        match mode {
            Mode::Deathmatch => {
                c.arc(Vec2::ZERO, 9., [0., TAU], 32, col, 2.4);
                c.circle(Vec2::ZERO, 3., col);
                for i in 0..4 {
                    let p = Vec2::from_angle(FRAC_PI_2 * i as f32);
                    c.line(p * 7., p * 14., col, 2.4);
                }
            }
            Mode::Capture => {
                c.circle(vec2(0., 5.), 7.5, col);
                c.circle(vec2(0., -5.), 6.5, col);
                for x in [-2., 2.] {
                    c.circle(vec2(x, -5.), 1.25, dark);
                }
                c.line(vec2(-6., 0.), vec2(6., 0.), dark, 2.);
                c.line(vec2(-8., -10.), vec2(8., -10.), col, 2.);
            }
            Mode::Freeze => {
                for i in 0..6 {
                    let p = Vec2::from_angle(PI * i as f32 / 3. + FRAC_PI_2);
                    c.line(Vec2::ZERO, p * 14., col, 2.);
                    for s in [-1., 1.] {
                        c.line(p * 7., p * 10. + p.perp() * 4. * s, col, 2.);
                    }
                }
            }
            Mode::Assault => {
                c.line(vec2(-7., -12.), vec2(-7., 12.), col, 2.5);
                c.quad(
                    [
                        vec2(-6., -11.),
                        vec2(11., -11.),
                        vec2(6., -5.),
                        vec2(-6., -5.),
                    ],
                    col,
                );
                c.quad(
                    [vec2(-6., -5.), vec2(6., -5.), vec2(11., 1.), vec2(-6., 1.)],
                    col,
                );
                c.line(vec2(-11., 11.), vec2(1., 11.), col, 2.5);
            }
            Mode::League => {
                c.symbol(
                    &[
                        vec2(-5., -7.),
                        vec2(-11., -7.),
                        vec2(-9., 0.),
                        vec2(0., 4.),
                        vec2(9., 0.),
                        vec2(11., -7.),
                        vec2(5., -7.),
                    ],
                    2.,
                    col,
                );
                c.quad(
                    [vec2(-7., -10.), vec2(7., -10.), vec2(5., 1.), vec2(-5., 1.)],
                    col,
                );
                c.triangle([vec2(-5., 1.), vec2(5., 1.), vec2(0., 6.)], col);
                c.line(vec2(0., 3.), vec2(0., 11.), col, 3.);
                c.line(vec2(-6., 11.), vec2(6., 11.), col, 2.5);
            }
            Mode::Mega => {
                for i in [-1_f32, 0., 1.] {
                    let p = vec2(i * 9., i.abs() * 4. - 4.);
                    c.circle(p, 3.5, col);
                    c.line(p + vec2(-3., 6.), p + vec2(3., 6.), col, 3.);
                }
            }
        }
    });
}

fn warmup(c: &mut Canvas, g: &Training, ui: &Overlay, panel: &Panel) {
    let top = panel.top;
    for (i, tint) in [BLUE, BLUE, RED].into_iter().enumerate() {
        c.plate([306. + i as f32 * 17., top, 19., 7.], tint, 4.);
    }
    c.text("Разминка", vec2(305., top + 55.), 32, SNOW, true, Left);
    if !g.is_leader() {
        c.text(
            "Ждём ведущего",
            vec2(846., top + 54.),
            16,
            GOLD,
            false,
            Right,
        );
    }
    for (x, label, value) in [
        (304., "КАРТА", g.arena.map.title()),
        (582., "РЕЖИМ", g.rules.mode.title()),
    ] {
        c.plate([x, top + 78., 266., 56.], color(0x2e2e2e), 7.);
        c.text(label, vec2(x + 57., top + 99.), 12, SOFT, true, Left);
        let value = c.fit(value, 16, 198.);
        c.text(value, vec2(x + 57., top + 121.), 16, SNOW, false, Left);
    }
    let pin = vec2(333., top + 102.);
    c.circle(pin + vec2(0., 4.), 19., INK);
    c.triangle(
        [pin + vec2(-8., 4.), pin + vec2(8., 4.), pin + vec2(0., 16.)],
        BLUE,
    );
    c.circle(pin, 9., BLUE);
    c.circle(pin, 4., INK);
    badge(c, g.rules.mode, vec2(611., top + 106.), 1.);
    let leader = g.online.as_ref().and_then(|online| online.leader);
    for (team, tint) in [RED, BLUE].into_iter().enumerate() {
        let x = 304. + team as f32 * 278.;
        let players = g.players.iter().filter(|p| p.team as usize == team);
        let n = players.clone().count();
        let seats = g.rules.mode.max_bots().div_ceil(2);
        c.plate([x, top + 149., 266., 34.], tint.with_w(0.13), 7.);
        c.plate([x, top + 149., 12., 34.], tint, 6.);
        c.text(
            ["Коралл", "Лазурь"][team],
            vec2(x + 22., top + 172.),
            17,
            tint,
            true,
            Left,
        );
        c.text(
            &format!("{n} из {seats}"),
            vec2(x + 250., top + 172.),
            16,
            tint,
            false,
            Right,
        );
        if n == 0 {
            c.text(
                "Нет игроков",
                vec2(x + 22., top + 209.),
                16,
                SOFT,
                false,
                Left,
            );
        }
        for (i, p) in players.enumerate() {
            let y = top + 209. + i as f32 * panel.row_height;
            let name = c.fit(&p.nick, 17, 207.);
            c.text(name, vec2(x + 22., y), 17, SNOW, false, Left);
            if Some(p.id) == leader {
                let center = vec2(x + 243., y - 6.);
                for j in 0..5 {
                    let a = TAU * j as f32 / 5. - FRAC_PI_2;
                    c.triangle(
                        [
                            center + Vec2::from_angle(a) * 9.,
                            center + Vec2::from_angle(a + 2.51) * 5.,
                            center + Vec2::from_angle(a - 2.51) * 5.,
                        ],
                        GOLD,
                    );
                }
            }
        }
    }
    if !ui.network.addresses.is_empty() {
        c.text(
            "Для подключения в локальной сети сообщите адрес игрокам",
            vec2(304., top + panel.height - 154.),
            16,
            SOFT,
            false,
            Left,
        );
    }
}

pub(super) fn draw(c: &mut Canvas, g: &Training, ui: &Overlay) {
    let panel = Panel::new(g, ui);
    c.card(
        [263., panel.top, 626., panel.height],
        color(0x878787),
        INK,
        if g.lobby { 16. } else { 19. },
    );
    if g.lobby {
        warmup(c, g, ui, &panel);
    } else {
        for (i, tint) in [BLUE, BLUE, RED].into_iter().enumerate() {
            c.plate([297. + i as f32 * 17., 20., 19., 7.], tint, 4.);
        }
        if g.online.is_some() {
            c.text("Меню матча", vec2(302., 79.), 33, SNOW, true, Left);
            c.text("Матч продолжается", vec2(310., 121.), 18, SOFT, false, Left);
        } else {
            c.text("Подключение…", vec2(302., 79.), 33, SNOW, true, Left);
            let target = c.fit(&ui.network.destination, 20, 532.);
            c.text(target, vec2(306., 159.), 20, BLUE, false, Left);
            c.text(
                if ui.network.looking_up {
                    "Поиск адреса"
                } else {
                    "Ожидание ответа"
                },
                vec2(306., 202.),
                18,
                SOFT,
                false,
                Left,
            );
            c.text(
                &format!("{} с", ui.network.seconds),
                vec2(842., 202.),
                18,
                GOLD,
                true,
                Right,
            );
        }
    }
    for (i, row) in panel.rows.iter().enumerate() {
        let tint = button(
            c,
            row.rect,
            row.label,
            i == ui.index,
            row.primary,
            row.value.is_none(),
        );
        if let Some(value) = &row.value {
            let [x, y, w, h] = row.rect;
            c.text(
                value,
                vec2(x + w - 15., y + h * 0.5 + 6.),
                16,
                tint,
                false,
                Right,
            );
        }
    }
}

pub(super) fn status(c: &mut Canvas, g: &Training) {
    c.card([389., 15., 374., 34.], GOLD, SHADE, 7.);
    c.text("Разминка", vec2(404., 38.), 16, GOLD, true, Left);
    c.plate([501., 20., 78., 24.], GOLD, 5.);
    c.text(
        &format!("{} из {}", g.players.len(), g.rules.mode.max_bots() + 1),
        vec2(540., 38.),
        15,
        INK,
        true,
        Mid,
    );
    if g.is_leader() {
        c.plate([628., 20., 44., 24.], SNOW, 5.);
        c.text("Esc", vec2(650., 38.), 15, INK, true, Mid);
        c.text("Играть", vec2(748., 38.), 16, SNOW, false, Right);
    } else {
        c.text("Ждём ведущего", vec2(748., 38.), 16, SNOW, false, Right);
    }
}
