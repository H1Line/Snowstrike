//! Equipment pages use the same positions and projected inventory models as the HUD.
use super::{
    super::{
        mesh::COLORS,
        scene::{BLADE, HAND_BASE, ITEM_BASE},
    },
    canvas::{Align::*, Canvas, Tint, color},
    hud::{NAMES, SHORT},
};
use crate::interface::equipment::{
    AREA, Choice, EARLIER, EDIT, Equipment, Kit, LATER, Panel, REMOVE, Rect, USE, WHEEL_CENTER,
    WHEEL_RADIUS, bullets, card, row, sector, slot_center,
};
use glam::{Vec2, vec2};
use snowstrike::{
    throws::Kind,
    training::{SUPPLY, WHEEL_SIZE},
    view::ZOOMS,
    weapons::{Gadget, Gun, Slot},
};
use std::f32::consts::{PI, TAU};

const NAVY: Tint = color(0x1b1b1b);
const TILE: Tint = color(0x363636);
const EDGE: Tint = color(0x505050);
const WHITE: Tint = color(0xf6f9ff);
const DIM: Tint = color(0xb1c8df);
const ICE: Tint = color(0x68dbff);
const SUN: Tint = color(0xffb448);
const GREEN: Tint = color(0x78eab9);
const SLOTS: [&str; 5] = [
    "Снежки и гранаты",
    "Основное",
    "Вторичное",
    "Холодное",
    "Гаджет",
];
const CLASS: [&str; 10] = [
    "Пистолет",
    "Автомат",
    "Пистолет-пулемёт",
    "Дробовой",
    "Дальнобойный",
    "Пулемётный",
    "Навесной",
    "",
    "Снайперская винтовка",
    "Самонаведение",
];

fn plate(c: &mut Canvas, [x, y, w, h]: Rect, col: Tint, cut: f32) {
    // The equipment panels have two clipped corners, unlike the skewed HUD cards.
    c.quad(
        [
            vec2(x + cut, y),
            vec2(x + w, y),
            vec2(x + w - cut, y + h),
            vec2(x, y + h),
        ],
        col,
    );
    c.triangle([vec2(x, y + cut), vec2(x + cut, y), vec2(x, y + h)], col);
    c.triangle(
        [
            vec2(x + w, y),
            vec2(x + w, y + h - cut),
            vec2(x + w - cut, y + h),
        ],
        col,
    );
}

fn panel(c: &mut Canvas, rect: Rect, col: Tint) {
    let [x, y, w, h] = rect;
    plate(c, [x + 3., y + 5., w, h], color(0x121212).with_w(0.467), 8.);
    plate(c, rect, EDGE, 8.);
    plate(c, [x + 1., y + 1., w - 2., h - 2.], col, 8.);
}

fn action(c: &mut Canvas, rect: Rect, title: &str, primary: bool, over: bool) {
    let [x, y, w, h] = rect;
    let col = match (primary, over) {
        (true, true) => color(0xffd382),
        (true, false) => SUN,
        (false, true) => ICE,
        (false, false) => TILE,
    };
    plate(
        c,
        [x, y + 4., w, h],
        color(if primary { 0x9b502d } else { 0x121212 }),
        8.,
    );
    plate(c, rect, col, 8.);
    c.text(
        title,
        vec2(x + w * 0.5, y + h * 0.5 + 6.),
        if primary { 18 } else { 16 },
        if primary || over { NAVY } else { WHITE },
        true,
        Mid,
    );
}

fn logo(c: &mut Canvas) {
    // UI/wordmark.gd uses a 3 px grid for the two lines and snowball trail.
    let blue = color(0x508aff);
    for (word, y) in [("SNOW", 13.), ("STRIKE", 40.6)] {
        let mut x = 33.;
        for ch in word.chars() {
            let glyph = match ch {
                'S' => [30, 49, 48, 30, 3, 35, 30],
                'N' => [51, 59, 59, 63, 55, 55, 51],
                'O' => [30, 51, 51, 51, 51, 51, 30],
                'W' => [99, 99, 107, 107, 127, 119, 99],
                'T' => [63, 63, 12, 12, 12, 12, 12],
                'R' => [62, 51, 51, 62, 54, 51, 51],
                'I' => [30, 30, 12, 12, 12, 30, 30],
                'K' => [51, 54, 60, 56, 60, 54, 51],
                _ => [63, 48, 48, 62, 48, 48, 63],
            };
            let width = if ch == 'W' { 7 } else { 6 };
            for (j, bits) in glyph.into_iter().enumerate() {
                for col in 0..width {
                    if bits & (1 << (width - 1 - col)) != 0 {
                        let pos = vec2(x + col as f32 * 3., y + j as f32 * 3.);
                        c.panel([pos.x, pos.y + 3., 3., 3.], color(0x2858b8));
                        c.panel([pos.x, pos.y, 3., 3.], WHITE.lerp(blue, j as f32 * 0.065));
                    }
                }
            }
            x += (width + 1) as f32 * 3.;
        }
    }
    for i in 0..3 {
        c.panel(
            [123. - (i % 2) as f32 * 6., 16. + i as f32 * 6., 18., 3.],
            color(0xffd582),
        );
    }
    for (i, inset) in [6., 3., 0., 0., 0., 3., 6.].into_iter().enumerate() {
        c.panel(
            [135. + inset, 13. + i as f32 * 3., 21. - inset * 2., 3.],
            if i < 5 { WHITE } else { blue },
        );
    }
}

fn header(c: &mut Canvas, page: Panel, focus: Choice) {
    c.panel([0., 0., 1152., 77.], color(0x181818));
    c.panel([0., 76., 1152., 2.], EDGE);
    logo(c);
    if focus == Choice::Back {
        c.panel([185., 0., 119., 76.], color(0x272727));
    }
    c.panel([304., 0., 166., 76.], TILE);
    c.panel([304., 73., 166., 3.], ICE);
    c.text(
        "Главная",
        vec2(244.5, 45.),
        17,
        if focus == Choice::Back { WHITE } else { DIM },
        true,
        Mid,
    );
    c.text("Экипировка", vec2(387., 45.), 17, ICE, true, Mid);
    c.text("Задания", vec2(530.5, 45.), 17, DIM, true, Mid);
    c.panel([0., 78., 1152., 60.], color(0x202020));
    for (i, (text, key, active)) in [
        (
            "Снаряжение",
            Choice::Slots,
            matches!(page, Panel::Loadout(_)),
        ),
        ("Оружие", Choice::Weapons, page == Panel::Weapons),
        ("Гаджеты", Choice::Gadgets, page == Panel::Gadgets),
        ("Снежки", Choice::Snow, page == Panel::Snow),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 29. + 151. * i as f32;
        let over = key == focus;
        if active || over {
            plate(c, [x, 87., 145., 41.], if active { ICE } else { TILE }, 6.);
        }
        let col = if active {
            NAVY
        } else if over {
            WHITE
        } else {
            DIM
        };
        c.text(text, vec2(x + 72., 113.), 16, col, true, Mid);
    }
    plate(c, [812., 20., 115., 36.], color(0x2e2e2e), 8.);
    c.text("0 °F", vec2(869., 44.), 18, SUN, true, Mid);
    plate(c, [936., 20., 108., 36.], TILE, 8.);
    let (a, b, d, e, m) = (
        vec2(959., 26.),
        vec2(968., 37.),
        vec2(959., 50.),
        vec2(950., 37.),
        vec2(959., 40.),
    );
    c.triangle([a, b, m], ICE);
    c.triangle([e, a, m], color(0xcaffff));
    c.triangle([b, d, m], color(0x328be6));
    c.triangle([d, e, m], color(0x309dcd));
    c.text("0", vec2(998., 44.), 18, ICE, true, Mid);
    let over = focus == Choice::Settings;
    plate(c, [1070., 15., 51., 46.], if over { ICE } else { TILE }, 8.);
    for i in 0..3 {
        c.panel(
            [1084., 29. + i as f32 * 8., 23., 3.],
            if over { NAVY } else { WHITE },
        );
    }
}

fn slot_icons(c: &mut Canvas, selected: Slot, kit: &Kit, focus: Choice) {
    c.quad(
        [
            vec2(103., 206.),
            vec2(1049., 206.),
            vec2(1124., 299.),
            vec2(28., 299.),
        ],
        NAVY.with_w(239. / 255.),
    );
    c.panel([32., 298., 1088., 2.], EDGE);
    for slot in Slot::ORDER {
        let x = slot_center(slot);
        let at = vec2(x, 202.);
        let active = slot == selected;
        let over = focus == Choice::Slot(slot);
        let accent = if active {
            SUN
        } else if over {
            WHITE
        } else {
            ICE
        };
        let edge = if active || over {
            accent
        } else {
            color(0x9a9a9a)
        };
        let title = if slot == Slot::Hands {
            c.circle(at, 56., NAVY);
            c.circle(at, 54., edge);
            c.circle(at, 52., color(0x737373));
            c.icon(HAND_BASE, at, Vec2::splat(108.), false);
            "Круг выбора"
        } else if slot == Slot::Gadget {
            gadget_slot(c, at, kit.gadget, active, over, true);
            kit.gadget.map_or("", Gadget::title)
        } else {
            let d = if active || over { 2. } else { 1. };
            let fill = if active || over {
                color(0x494949)
            } else {
                color(0x2d2d2d)
            };
            c.plate([x - 95., 157.5, 190., 89.], edge, 19.);
            c.plate(
                [x - 95. + d, 157.5 + d, 190. - 2. * d, 89. - 2. * d],
                fill,
                19.,
            );
            if slot == Slot::Blade {
                c.icon(BLADE, at, vec2(154., 74.), true);
                "Обычная сосулька"
            } else if let Some(gun) = kit.gun(slot) {
                c.icon(ITEM_BASE + gun as usize, at, vec2(154., 74.), true);
                gun.title()
            } else {
                c.text("+", at + vec2(0., 9.), 30, accent, false, Mid);
                ""
            }
        };
        slot_label(c, slot as usize, x, title, accent);
    }
}

pub(super) fn gadget_slot(
    c: &mut Canvas,
    at: Vec2,
    gadget: Option<Gadget>,
    active: bool,
    over: bool,
    large: bool,
) {
    let (w, h) = if large { (93., 55.) } else { (61., 39.) };
    let accent = if active {
        SUN
    } else if over {
        WHITE
    } else {
        color(0xbcafff)
    };
    let fill = if active || over {
        color(0x494949)
    } else {
        color(0x333333)
    };
    let top = at - Vec2::Y * h;
    let right = at + Vec2::X * w;
    let bottom = at + Vec2::Y * h;
    let left = at - Vec2::X * w;
    c.quad([top, right, bottom, left], fill);
    c.path(
        &[top, right, bottom, left, top],
        if active { 2.5 } else { 1.6 },
        |_| accent,
    );
    for side in [-1., 1.] {
        let tip = at + vec2(side * (w - 9.), 0.);
        c.path(
            &[
                tip + vec2(-side * 10., -6.),
                tip,
                tip + vec2(-side * 10., 6.),
            ],
            2.,
            |_| accent,
        );
    }
    if let Some(gadget) = gadget {
        c.icon(
            ITEM_BASE + gadget as usize,
            at,
            vec2(w * 0.91, h * 1.04),
            true,
        );
    } else if large {
        c.text("+", at + vec2(0., 9.), 30, accent, false, Mid);
    } else {
        c.text("–", at + vec2(0., 6.), 20, accent, false, Mid);
    }
}

fn slot_label(c: &mut Canvas, number: usize, x: f32, title: &str, accent: Tint) {
    plate(c, [x - 96., 262., 31., 26.], accent, 4.);
    c.text(
        &number.to_string(),
        vec2(x - 81., 281.),
        16,
        NAVY,
        true,
        Mid,
    );
    c.text(
        &SLOTS[number - 1].to_uppercase(),
        vec2(x - 56., 271.),
        13,
        accent,
        true,
        Left,
    );
    c.text(title, vec2(x - 56., 291.), 15, WHITE, true, Left);
}

fn loadout(c: &mut Canvas, kit: &Kit, selected: Slot, focus: Choice) {
    slot_icons(c, selected, kit, focus);
    if selected == Slot::Blade {
        panel(c, [42., 375., 1064., 209.], color(0x272727));
        c.icon(BLADE, vec2(204., 479.), vec2(275., 177.), true);
        c.text("Обычная сосулька", vec2(390., 438.), 27, WHITE, true, Left);
        for (i, (label, value)) in [
            ("УРОН", "35 ОЗ"),
            ("ДАЛЬНОСТЬ", "2.1 м"),
            ("ИНТЕРВАЛ", "0.55 с"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 390. + i as f32 * 215.;
            if i > 0 {
                c.panel([x - 24., 458., 1., 51.], EDGE);
            }
            c.text(label, vec2(x, 472.), 13, DIM, true, Left);
            c.text(value, vec2(x, 502.), 22, ICE, true, Left);
        }
        c.text(
            "Всегда с собой. Удерживай кнопку атаки для серии ударов.",
            vec2(390., 552.),
            17,
            DIM,
            false,
            Left,
        );
        return;
    }
    if kit.gun(selected).is_some() || (selected == Slot::Gadget && kit.gadget.is_some()) {
        action(c, REMOVE, "Снять", false, focus == Choice::Remove);
    }
    let guns = Gun::ALL
        .into_iter()
        .filter(|g| g.slot() == selected)
        .map(|g| {
            (
                Choice::Pick(g),
                g as usize,
                g.title(),
                kit.guns.contains(&g),
                None,
            )
        });
    let gadgets = Gadget::ALL
        .into_iter()
        .filter(|_| selected == Slot::Gadget)
        .map(|g| {
            (
                Choice::PickGadget(g),
                g as usize,
                g.title(),
                kit.gadget == Some(g),
                Some(g.charges()),
            )
        });
    for (i, (key, id, title, active, charges)) in guns.chain(gadgets).enumerate() {
        let [x, y, w, h] = card(i);
        let over = focus == key;
        let edge = if active {
            ICE
        } else if over {
            WHITE
        } else {
            EDGE
        };
        plate(c, card(i), edge, 8.);
        plate(
            c,
            [x + 2., y + 2., w - 4., h - 4.],
            if active { color(0x4f4f4f) } else { TILE },
            8.,
        );
        if active {
            plate(c, [x + w - 30., y + 8., 23., 21.], GREEN, 4.);
            tick(c, vec2(x + w - 19., y + 18.), NAVY, 0.64);
        }
        let center = x + w * 0.5;
        // UI/career_menu.gd scales the entire 512 × 264 viewport for these
        // cards. The square atlas stores the projected silhouette separately.
        let viewport = vec2(512., 264.);
        let size = viewport * (vec2(w - 26., h * 0.47) / viewport).min_element() / 1.03;
        c.icon(ITEM_BASE + id, vec2(center, y + h * 0.32), size, true);
        c.text(title, vec2(center, y + h - 35.), 17, WHITE, true, Mid);
        if active {
            c.text(
                "Экипирован",
                vec2(center, y + h - 13.),
                14,
                GREEN,
                false,
                Mid,
            );
        } else if let Some(charges) = charges {
            c.text(
                "Зарядов на матч",
                vec2(center - 17., y + h - 13.),
                14,
                DIM,
                false,
                Mid,
            );
            plate(c, [center + 54., y + h - 30., 32., 23.], NAVY, 4.);
            c.text(
                &charges.to_string(),
                vec2(center + 70., y + h - 13.),
                14,
                ICE,
                true,
                Mid,
            );
        } else {
            c.text(CLASS[id], vec2(center, y + h - 13.), 14, ICE, false, Mid);
        }
    }
}

fn tick(c: &mut Canvas, pos: Vec2, col: Tint, scale: f32) {
    c.path(
        &[
            pos + vec2(-7., 0.) * scale,
            pos + vec2(-2., 5.) * scale,
            pos + vec2(7., -5.) * scale,
        ],
        2.4 * scale,
        |_| col,
    );
}

const INFO: [&str; 11] = [
    "Базовый",
    "Усиленный удар",
    "Лечение",
    "Урон со временем",
    "Замедляет цель",
    "Дымовая завеса",
    "Рикошет",
    "Камень внутри",
    "Телепортация",
    "Взрыв",
    "Вторичные взрывы",
];
const DESC: [&str; 11] = [
    "Всегда под рукой. Запас бесконечный.",
    "Наносит на 22% больше урона и пробивает мягкие укрытия.",
    "Постепенно восстанавливает до 100 ОЗ за 3 секунды.",
    "Наносит урон при попадании и ещё несколько секунд после него.",
    "Ненадолго замедляет соперника.",
    "Снежная завеса радиусом 5 м на 3,2 с. Только бросок рукой.",
    "До четырёх раз отскакивает от стен и игроков. При каждом отскоке теряет скорость.",
    "Устраняет соперника одним попаданием. Бросай рукой или заряжай в Самонаводчик.",
    "Переносит к месту попадания или меняет тебя местами с игроком. Только рукой.",
    "Взрыв при контакте. Снимает 50 ОЗ в радиусе 5 м. Только бросок рукой.",
    "Взрыв на 50 ОЗ в радиусе 5 м. В пределах 2 м падают и взрываются осколки. Только рукой.",
];

fn wheel(c: &mut Canvas, kit: &Kit, kind: Kind, focus: Choice) {
    super::hud::wheel_ring(c, WHEEL_CENTER, WHEEL_RADIUS, &kit.ammo, Some(kind), None);
    if let Choice::Sector(over) = focus
        && let Some(i) = kit.ammo.iter().position(|&k| k == over)
    {
        c.arc(sector(i, kit.ammo.len()), 22., [0., TAU], 36, WHITE, 2.);
    }
    let count = format!("{} из {WHEEL_SIZE}", kit.ammo.len());
    c.text(&count, vec2(544., 370.), 19, WHITE, true, Mid);
    if kit.can_move(kind) {
        action(c, EARLIER, "←", false, focus == Choice::Earlier);
        action(c, LATER, "→", false, focus == Choice::Later);
    }
}

fn showroom(c: &mut Canvas, dragging: bool) {
    let [x, y, w, h] = AREA;
    let center = vec2(x + w * 0.5, y + h * 0.5);
    for i in 0..12 {
        c.circle(
            center,
            225. - i as f32 * 15.,
            color(0xadadad).with_w(8. / 255.),
        );
    }
    let base = center + vec2(0., 142.);
    let ellipse = |angle: f32, r: f32| base + Vec2::from_angle(angle) * vec2(r, r * 0.16);
    for i in 0..108 {
        let start = TAU * i as f32 / 108.;
        let end = TAU * (i + 1) as f32 / 108.;
        c.triangle(
            [base, ellipse(start, 178.), ellipse(end, 178.)],
            color(0x101010).with_w(0.502),
        );
    }
    for i in 0..54 {
        let start = 0.15 + (PI - 0.3) * i as f32 / 54.;
        let end = 0.15 + (PI - 0.3) * (i + 1) as f32 / 54.;
        c.quad(
            [
                ellipse(start, 175.),
                ellipse(start, 181.),
                ellipse(end, 181.),
                ellipse(end, 175.),
            ],
            color(0x69c7ff).with_w(0.44),
        );
    }
    c.preview(center);
    let col = if dragging { ICE } else { color(0x8ba7c7) };
    for side in [-1., 1.] {
        let tip = center + vec2(side * 30., 194.);
        c.path(
            &[tip + vec2(-side * 8., -6.), tip, tip + vec2(-side * 8., 6.)],
            2.,
            |_| col,
        );
        c.line(tip, tip + vec2(-side * 23., 0.), col, 2.);
    }
}

fn list(c: &mut Canvas, editor: &Equipment, kit: &Kit, focus: Choice) {
    let snow = matches!(editor.panel, Panel::Snow | Panel::Loadout(Slot::Hands));
    let len = match editor.panel {
        Panel::Weapons => Gun::ALL.len(),
        Panel::Gadgets => Gadget::ALL.len(),
        _ => bullets().count(),
    };
    panel(
        c,
        [24., 152., 278., row(0, snow)[3] * len as f32 + 4.],
        color(0x202020),
    );
    for i in 0..len {
        let (key, active, equipped, title, icon, accent) = if snow {
            let kind = bullets().nth(i).unwrap();
            (
                Choice::Kind(kind),
                editor.kind == kind,
                kit.ammo.contains(&kind),
                SHORT[kind as usize],
                kind as usize,
                color(COLORS[kind as usize]),
            )
        } else if editor.panel == Panel::Gadgets {
            let g = Gadget::ALL[i];
            (
                Choice::Gadget(g),
                editor.gadget == g,
                kit.gadget == Some(g),
                g.title(),
                ITEM_BASE + g as usize,
                ICE,
            )
        } else {
            let gun = Gun::ALL[i];
            (
                Choice::Gun(gun),
                editor.gun == gun,
                kit.guns.contains(&gun),
                gun.title(),
                ITEM_BASE + gun as usize,
                ICE,
            )
        };
        let [x, y, _, h] = row(i, snow);
        let over = focus == key;
        if active || over {
            c.panel(row(i, snow), if active { color(0x494949) } else { TILE });
            c.panel([x, y, 4., h], accent);
        } else if i > 0 {
            c.panel([41., y, 243., 1.], color(0x383838));
        }
        let center = y + h * 0.5;
        c.icon(icon, vec2(66., center), vec2(62., h - 8.), !snow);
        c.text(
            title,
            vec2(106., center + 5.),
            if title.chars().count() > 14 { 14 } else { 15 },
            if active || over { WHITE } else { DIM },
            true,
            Left,
        );
        if equipped {
            tick(c, vec2(279., center), GREEN, 1.);
        }
    }
}

fn details(c: &mut Canvas, title: &str, category: &str, slot: Option<Slot>, accent: Tint) {
    panel(c, [788., 199., 338., 376.], color(0x222222));
    c.panel([811., 220., 4., 16.], accent);
    let category = category.to_uppercase();
    let mut px = 13;
    if let Some(slot) = slot {
        let label = SLOTS[slot as usize - 1];
        let width = c.width(label, 13, true) + 18.;
        while px > 10 && c.width(&category, px, true) > 266. - width {
            px -= 1;
        }
        plate(c, [1102. - width, 216., width, 24.], TILE, 4.);
        c.text(label, vec2(1102. - width * 0.5, 233.), 13, WHITE, true, Mid);
    }
    c.text(&category, vec2(825., 234.), px, accent, true, Left);
    let mut px = 26;
    while px > 16 && c.width(title, px, true) > 288. {
        px -= 1;
    }
    c.text(title, vec2(812., 274.), px, WHITE, true, Left);
    c.panel([812., 292., 290., 1.], EDGE);
}

fn gun_info(c: &mut Canvas, gun: Gun, kit: &Kit, focus: Choice) {
    details(c, gun.title(), CLASS[gun as usize], Some(gun.slot()), ICE);
    let stats = gun.stats();
    let close = gun.power_at(0.);
    let mut power = stats.power.to_string();
    if close > stats.power {
        power.push_str(&format!("–{close}"));
    }
    if stats.pellets > 1 {
        power.push_str(&format!(" × {}", stats.pellets));
    }
    let speed = stats.ballistics.speed;
    for (i, (title, value, part)) in [
        (
            "Урон",
            power,
            f32::from(close) * f32::from(stats.pellets) / 50.,
        ),
        (
            "Темп огня",
            format!("{:.1} в с", 1. / stats.delay),
            0.08 / stats.delay as f32,
        ),
        ("Скорость", format!("{speed} м/с"), speed / 650.),
        (
            "Магазин",
            stats.capacity.to_string(),
            f32::from(stats.capacity) / 55.,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 322. + i as f32 * 41.;
        c.text(title, vec2(818., y), 15, DIM, false, Left);
        c.text(&value, vec2(1092., y), 16, WHITE, false, Right);
        c.panel([818., y + 9., 274., 5.], color(0x171717));
        c.panel([818., y + 9., 274. * part.clamp(0., 1.), 5.], ICE);
    }
    if gun == Gun::Guided {
        c.text(
            "Принимает снежок с камнем",
            vec2(818., 488.),
            15,
            DIM,
            false,
            Left,
        );
    } else if gun == Gun::Polar {
        c.text("Прицел", vec2(818., 488.), 15, DIM, false, Left);
        for (i, zoom) in ZOOMS.iter().enumerate() {
            let x = 949. + i as f32 * 50.;
            plate(c, [x, 470., 44., 24.], TILE, 4.);
            c.text(&format!("{zoom}×"), vec2(x + 22., 487.), 14, ICE, true, Mid);
        }
    }
    action(
        c,
        USE,
        if kit.guns.contains(&gun) {
            "Снять"
        } else {
            "Экипировать"
        },
        true,
        focus == Choice::UseGun,
    );
}

fn description(c: &mut Canvas, mut text: &str) {
    let mut y = 326.;
    while !text.is_empty() {
        let line = c.fit(text, 17, 288.);
        let line = if line.len() < text.len() {
            line.rsplit_once(' ').map_or(line, |(s, _)| s)
        } else {
            line
        };
        c.text(line, vec2(812., y), 17, DIM, false, Left);
        text = text[line.len()..].trim_start();
        y += 21.;
    }
}

fn gadget_info(c: &mut Canvas, gadget: Gadget, kit: &Kit, focus: Choice) {
    details(c, gadget.title(), "Гаджет", None, ICE);
    description(
        c,
        match gadget {
            Gadget::Rocket => {
                "Прямое попадание устраняет соперника. Выстрел под ноги подбрасывает вверх."
            }
            Gadget::Turret => {
                "Охраняет участок в радиусе 25 м в течение 15 секунд. У турели 100 ОЗ."
            }
            Gadget::Fort => {
                "Укрытие на 15 секунд. Союзники внутри восстанавливают 10 ОЗ в секунду."
            }
        },
    );
    c.text("Заряды за матч", vec2(812., 443.), 16, DIM, false, Left);
    c.text(
        &gadget.charges().to_string(),
        vec2(1098., 444.),
        20,
        ICE,
        true,
        Right,
    );
    action(
        c,
        USE,
        if kit.gadget == Some(gadget) {
            "Снять"
        } else {
            "Экипировать"
        },
        true,
        focus == Choice::UseGadget,
    );
}

fn snow_info(c: &mut Canvas, kind: Kind, kit: &Kit, editing: bool, focus: Choice) {
    let i = kind as usize;
    let accent = color(COLORS[i]);
    details(c, NAMES[i], INFO[i], None, accent);
    description(c, DESC[i]);
    c.text("Запас на матч", vec2(812., 443.), 16, DIM, false, Left);
    let reserve = if kind == Kind::Snow {
        "∞".to_owned()
    } else {
        SUPPLY[i].to_string()
    };
    c.text(&reserve, vec2(1098., 444.), 20, accent, true, Right);
    if kind == Kind::Snow {
        c.text("Всегда в круге", vec2(957., 536.), 17, ICE, true, Mid);
    } else if kit.can_toggle(kind) {
        let title = if kit.ammo.contains(&kind) {
            "Убрать из круга"
        } else {
            "Добавить в круг"
        };
        action(c, USE, title, true, focus == Choice::UseSnow);
        if !editing {
            action(c, EDIT, "Круг выбора", false, focus == Choice::Edit);
        }
    } else {
        c.text("Круг заполнен", vec2(957., 483.), 16, SUN, true, Mid);
        if !editing {
            action(c, USE, "Изменить круг", false, focus == Choice::Edit);
        }
    }
}

pub fn draw(c: &mut Canvas, editor: &Equipment, kit: &Kit) {
    let focus = editor.focused(kit);
    c.panel([0., 0., 1152., 648.], color(0x161616));
    for i in 0..16 {
        let x = i as f32 * 100.;
        c.line(
            vec2(x - 300., 648.),
            vec2(x + 100., 78.),
            color(0x4e4e4e).with_w(12. / 255.),
            2.,
        );
    }
    match editor.panel {
        Panel::Loadout(slot) if slot != Slot::Hands => loadout(c, kit, slot, focus),
        panel => {
            let editing = panel == Panel::Loadout(Slot::Hands);
            if editing {
                wheel(c, kit, editor.kind, focus);
            } else {
                showroom(c, editor.dragging);
            }
            list(c, editor, kit, focus);
            if panel == Panel::Weapons {
                gun_info(c, editor.gun, kit, focus);
            } else if panel == Panel::Gadgets {
                gadget_info(c, editor.gadget, kit, focus);
            } else {
                snow_info(c, editor.kind, kit, editing, focus);
            }
        }
    }
    header(c, editor.panel, focus);
}
