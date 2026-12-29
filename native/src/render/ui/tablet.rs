//! Delivery catalogue, frame and live model previews from UI/tablet.gd.
use super::{
    canvas::{Align::*, Canvas, Tint, color},
    delivery::{gem, timers},
};
use crate::interface::{
    Overlay, contains,
    delivery::{BUY, CATALOG, LESS, MORE},
};
use glam::{Vec2, vec2};
use snowstrike::training::{
    Training,
    mega::supply::{DRONES, HEAL_PRICE, PRICE},
};
use std::f32::consts::TAU;

const MINT: Tint = color(0xadf9d1);
const PALE: Tint = color(0xeafff6);
const MUTED: Tint = color(0x9fbcb4);
const DARK: Tint = color(0x1f1f1f);
const TITLES: [&str; 2] = ["САЛЮТ", "ЛЕЧЕНИЕ"];

fn shell(c: &mut Canvas) {
    for ([x, y, w, h], tint, r) in [
        (
            [61., 56., 1030., 560.],
            color(0x101010).with_w(172. / 255.),
            38.,
        ),
        ([61., 40., 1030., 562.], color(0xaeaeae), 38.),
        ([64., 43., 1024., 556.], color(0x434343), 35.),
        ([70., 49., 1012., 544.], color(0x747474), 29.),
        ([88., 66., 976., 516.], color(0x202020), 13.),
    ] {
        c.panel([x + r, y, w - 2. * r, h], tint);
        for at in [x, x + w - r] {
            c.panel([at, y + r, r, h - 2. * r], tint);
        }
        for dx in [-1., 1.] {
            for dy in [-1., 1.] {
                let v = vec2(dx, dy);
                let center = vec2(x + w * 0.5, y + h * 0.5) + v * vec2(w * 0.5 - r, h * 0.5 - r);
                let arc = |i: usize| center + v * Vec2::from_angle(TAU * i as f32 / 64.) * r;
                for i in 0..16 {
                    c.triangle([center, arc(i), arc(i + 1)], tint);
                }
            }
        }
    }
    for x in [79., 1073.] {
        for y in [66., 576.] {
            c.circle(vec2(x, y), 5., color(0x242424));
            c.line(
                vec2(x - 2., y + 2.),
                vec2(x + 2., y - 2.),
                color(0xa8a8a8),
                1.,
            );
        }
        for y in (273..374).step_by(8) {
            c.circle(vec2(x, y as f32), 2., color(0x242424));
        }
    }
    c.circle(vec2(576., 57.), 6., color(0x141414));
    c.circle(vec2(576., 57.), 3., color(0x355768));
    c.panel([96., 74., 960., 500.], color(0x212121));
    c.panel([720., 116., 336., 458.], color(0x2e2e2e));
    c.panel([96., 74., 960., 42.], color(0x171717));
}

fn header(c: &mut Canvas, g: &Training) {
    let supply = &g.rules.mega.as_ref().unwrap().supply;
    let id = g.players[0].id;
    let time = g.time as u32;
    c.text(
        &format!("{:02}:{:02}", time / 60, time % 60),
        vec2(119., 101.),
        16,
        PALE,
        true,
        Left,
    );
    for j in 0..4 {
        let i = j as f32;
        c.panel([187. + i * 5., 101. - i * 3., 3., 3. + i * 3.], MUTED);
    }
    c.outline([218., 90., 25., 12.], MUTED, 1.);
    c.panel([221., 93., 17., 6.], MUTED);
    c.panel([244., 93., 2., 6.], MUTED);
    let busy = timers(g, supply);
    for j in 0..DRONES {
        let x = 697. + j as f32 * 102.;
        let tint = if j < busy.len() { MINT } else { MUTED };
        for side in [-1., 1.] {
            c.line(
                vec2(x + side * 5., 95.),
                vec2(x + side * 11., 91.),
                tint,
                2.,
            );
            c.panel([x + side * 11. - 6., 88., 12., 2.], tint);
        }
        c.plate([x - 7., 93., 14., 7.], tint, 2.);
        let at = vec2(x + 23., 101.);
        if let Some(t) = busy.get(j) {
            c.text(&format!("{t} с"), at, 15, MINT, true, Left);
        } else {
            c.text("Готов", at, 14, MUTED, false, Left);
        }
    }
    gem(c, vec2(933., 95.));
    c.text(
        &supply.balance(id).to_string(),
        vec2(954., 102.),
        19,
        MINT,
        true,
        Left,
    );
    for side in [-1., 1.] {
        c.line(
            vec2(1023., 95. + side * 7.),
            vec2(1037., 95. - side * 7.),
            PALE,
            2.,
        );
    }
    c.text("КАТАЛОГ", vec2(117., 151.), 23, PALE, true, Left);
}

fn card(c: &mut Canvas, j: usize, active: bool) {
    const PANEL: [f32; 4] = [0., 0., 284., 388.];
    c.panel(PANEL, color(if active { 0x373737 } else { 0x2d2d2d }));
    let grid = color(0x99e3c1).with_w(19. / 255.);
    for k in 0..11 {
        let x = k as f32 * 30.;
        if x < 284. {
            c.line(vec2(x, 0.), vec2(x, 302.), grid, 1.);
        }
        c.line(vec2(0., x), vec2(284., x), grid, 1.);
    }
    c.transformed(vec2(142., 263.), vec2(1., 0.24), |c| {
        for radius in [96., 80.] {
            c.arc(
                Vec2::ZERO,
                radius,
                [0., TAU],
                84,
                color(0x9ff9cf).with_w(1. / 3.),
                2.,
            );
        }
    });
    c.tablet_item(j, vec2(142., 162.), vec2(204., 248.));
    let (w, category, price) = if j == 0 {
        (106., "ГАДЖЕТ", PRICE)
    } else {
        (140., "РАСХОДНИК", HEAL_PRICE)
    };
    c.plate([14., 18., w, 28.], if active { MINT } else { MUTED }, 6.);
    c.text(category, vec2(28., 38.), 15, DARK, true, Left);
    c.panel(
        [0., 302., 284., 86.],
        color(if active { 0x2c2c2c } else { 0x282828 }),
    );
    c.text(TITLES[j], vec2(19., 337.), 21, PALE, true, Left);
    gem(c, vec2(31., 362.));
    c.text(&price.to_string(), vec2(51., 368.), 18, MINT, true, Left);
    if active {
        c.outline(PANEL, MINT, 2.);
    }
}

fn details(c: &mut Canvas, g: &Training, ui: &Overlay) {
    let d = &ui.delivery;
    let p = &g.players[0];
    let s = &g.rules.mega.as_ref().unwrap().supply;
    let heals = d.selected == 1;
    let dy = if heals { 48. } else { 0. };
    let size = vec2(218., 264.) - Vec2::splat(dy * 0.5);
    c.tablet_item(d.selected, vec2(888., 257. - dy * 0.48), size);
    c.text(
        TITLES[d.selected],
        vec2(744., 416. - dy),
        29,
        PALE,
        true,
        Left,
    );
    let desc = if heals {
        "До 100 ОЗ за 3 секунды"
    } else {
        "Два залпа по пять фейерверков"
    };
    c.text(desc, vec2(744., 447. - dy), 16, MUTED, false, Left);
    if heals {
        for (r, enabled, label) in [
            (LESS, d.count > 1, "−"),
            (MORE, d.count < s.heal_limit(p), "+"),
        ] {
            c.plate(r, if enabled { MINT } else { color(0x494949) }, 5.);
            c.text(label, vec2(r[0] + 22.5, 446.), 24, DARK, true, Mid);
        }
        c.text(&d.count.to_string(), vec2(816., 445.), 20, PALE, true, Mid);
        gem(c, vec2(968., 438.));
        c.text(
            &(u16::from(d.count) * HEAL_PRICE).to_string(),
            vec2(987., 445.),
            20,
            MINT,
            true,
            Left,
        );
    }
    let status = d.status(s, p, g.rules.waiting());
    let hot = contains(BUY, ui.cursor - Vec2::Y * d.slide);
    let tint = if status.is_some() {
        color(0x494949)
    } else if hot {
        PALE
    } else {
        MINT
    };
    c.plate(BUY, tint, 10.);
    c.text(
        status.unwrap_or("ЗАКАЗАТЬ"),
        vec2(888., 516.),
        19,
        if status.is_none() { DARK } else { MUTED },
        true,
        Mid,
    );
}

pub(super) fn draw(c: &mut Canvas, g: &Training, ui: &Overlay) {
    c.transformed(Vec2::Y * ui.delivery.slide, Vec2::ONE, |c| {
        shell(c);
        header(c, g);
        for j in 0..2 {
            let at = vec2(CATALOG[0] + 300. * j as f32, CATALOG[1]);
            c.transformed(at, Vec2::ONE, |c| card(c, j, ui.delivery.selected == j));
        }
        details(c, g, ui);
    });
}
