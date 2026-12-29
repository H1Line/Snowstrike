//! Delivery prompts and tactical map from UI/delivery.gd.
use super::{
    BLUE, GOLD, INK, RED, SHADE, SNOW, SOFT,
    canvas::{Align::*, Canvas, Tint, color},
    objectives,
};
use crate::interface::{
    Action, Overlay, contains,
    delivery::{EXIT, MAP, MAP_CENTER, Prompt, SCALE, prompt},
};
use glam::{EulerRot, Vec2, Vec3, Vec3Swizzles, vec2};
use snowstrike::{
    arena::{Arena, Part, outskirts::Outskirts},
    training::{
        Training,
        mega::{
            Stage, Supply,
            supply::{COOLDOWN, FUSE, RADIUS},
        },
    },
    view::CENTER,
};
use std::f32::consts::{PI, TAU};

const VIOLET: Tint = color(0xc49bff);

pub(super) fn gem(c: &mut Canvas, at: Vec2) {
    let a = at + vec2(-11., -4.);
    let b = at + vec2(-5., -10.);
    let d = at + vec2(11., -4.);
    let right = at + vec2(4., -4.);
    let tip = at + vec2(0., 11.);
    c.triangle([a, d, tip], VIOLET);
    c.quad([a, b, at + vec2(5., -10.), d], color(0xf0daff));
    c.triangle([a, right, tip], color(0x8654ed));
    c.triangle([at + vec2(-4., -4.), right, tip], color(0x5232bb));
}

pub(super) fn timers(g: &Training, s: &Supply) -> Vec<u32> {
    let mut list: Vec<_> = s
        .flights(g.players[0].id)
        .map(|p| (p.time - g.time).ceil() as u32)
        .collect();
    list.sort_unstable();
    list
}

pub(super) fn hud(c: &mut Canvas, g: &Training, ui: &Overlay, s: &Supply) {
    let p = &g.players[0];
    if let Some(shot) = s
        .shots
        .iter()
        .find(|shot| shot.team != p.team && shot.aim.xz().distance(p.position.xz()) < 12.)
    {
        let left = (shot.time + FUSE - g.time).ceil() as u32;
        c.plate([414., 125., 324., 37.], RED, 7.);
        c.text("САЛЮТ", vec2(440., 151.), 21, INK, true, Left);
        c.plate([631., 130., 91., 27.], INK, 5.);
        c.text(&format!("{left} с"), vec2(676., 150.), 17, SNOW, true, Mid);
    }
    for (j, t) in timers(g, s).iter().enumerate() {
        let x = 22. + j as f32 * 115.;
        c.plate([x, 57., 110., 29.], SHADE, 7.);
        c.text("Дрон", vec2(x + 10., 77.), 14, SNOW, false, Left);
        c.text(&format!("{t} с"), vec2(x + 99., 77.), 15, GOLD, true, Right);
    }
    let key = ui.key_name(Action::Use as usize);
    let (key, hint) = match prompt(g) {
        Some(Prompt::Pickup(item)) => {
            let gun = item.gun.title();
            let action = match p.guns.at(item.gun.slot()) {
                Some(previous) => format!("Заменить {} на {gun}", previous.title()),
                None => format!("Подобрать {gun}"),
            };
            c.plate([354., 389., 444., 36.], SHADE, 7.);
            c.plate([365., 394., 38., 26.], GOLD, 4.);
            c.text(&key, vec2(384., 413.), 15, INK, true, Mid);
            c.text(&action, vec2(594., 413.), 16, SNOW, true, Mid);
            return;
        }
        Some(Prompt::Unpack) => (key.as_str(), "Распаковать груз"),
        Some(Prompt::Target) => (key.as_str(), "Открыть карту наведения"),
        None => {
            let Some(o) = s.closest_box(p).or_else(|| s.launcher(p.id)) else {
                return;
            };
            match o.stage {
                Stage::Bag if ui.delivery.placing => ("ЛКМ", "Установить Салют"),
                Stage::Bag => ("6", "Выбрать Салют"),
                Stage::Box | Stage::Ready => {
                    let (height, title) = if o.stage == Stage::Box {
                        (1.55, "Груз")
                    } else {
                        (2.8, "Салют")
                    };
                    let cam = g.view.camera;
                    let detail = format!("{} м", p.position.distance(o.position).round() as u32);
                    objectives::tag(
                        c,
                        cam.screen(o.position + Vec3::Y * height),
                        title,
                        GOLD,
                        Some(&detail),
                    );
                    let yaw = cam.orientation.to_euler(EulerRot::YXZ).0;
                    let dir = Vec2::from_angle(yaw)
                        .rotate((o.position - p.position).xz().normalize_or_zero());
                    let at = CENTER + dir * 88.;
                    c.triangle(
                        [at + dir * 11., at + dir.perp() * 7., at - dir.perp() * 7.],
                        GOLD,
                    );
                    return;
                }
                _ => return,
            }
        }
    };
    let kw = c.width(key, 14, true) + 20.;
    let width = c.width(hint, 16, true) + kw + 36.;
    let x = 576. - width * 0.5;
    c.plate([x, 449., width, 32.], SHADE, 7.);
    c.plate([x + 8., 453., kw, 24.], GOLD, 4.);
    c.text(key, vec2(x + 8. + kw * 0.5, 470.), 14, INK, true, Mid);
    c.text(hint, vec2(576. + kw * 0.5, 471.), 16, SNOW, true, Mid);
}

fn project(pos: Vec3) -> Vec2 {
    MAP_CENTER + pos.xz() * SCALE
}

/// Static top-down geometry only. The storm, players and destructible objects
/// are drawn on top and never reveal the opposing team's positions.
pub(super) fn bake(arena: &Arena) -> Vec<[u8; 4]> {
    fn rgba(hex: u32) -> [u8; 4] {
        let [_, r, g, b] = hex.to_be_bytes();
        [r, g, b, 255]
    }
    fn rect(img: &mut [[u8; 4]], x: i32, y: i32, w: i32, h: i32, hex: u32) {
        let left = x.clamp(0, 512) as usize;
        let right = (x + w).clamp(0, 512) as usize;
        for row in y.clamp(0, 512)..(y + h).clamp(0, 512) {
            let at = row as usize * 512;
            img[at + left..at + right].fill(rgba(hex));
        }
    }
    fn disk(img: &mut [[u8; 4]], center: Vec2, r: f32, hex: u32) {
        for y in -(r as i32)..=r as i32 {
            let half = (r * r - (y * y) as f32).max(0.).sqrt();
            rect(
                img,
                (center.x - half) as i32,
                (center.y + y as f32) as i32,
                ((half * 2.) as i32).max(1),
                1,
                hex,
            );
        }
    }
    let mut img = vec![rgba(0x243855); 512 * 512];
    let origin = vec2(MAP[0], MAP[1]);
    for hill in Outskirts::hills().iter().filter(|h| !h.distant) {
        disk(
            &mut img,
            project(hill.center) - origin,
            hill.size.x * 0.5 * SCALE,
            0x385072,
        );
    }
    for piece in &arena.pieces {
        let pose = piece.pose;
        if piece.part == Part::Fence24 && pose.w_axis.truncate().xz().abs().max_element() >= 210. {
            continue;
        }
        let Ok((min, size)) = piece.part.bounds() else {
            continue;
        };
        let center = pose.transform_point3(min + size * 0.5);
        let span = (pose.x_axis.truncate().abs() * size.x
            + pose.y_axis.truncate().abs() * size.y
            + pose.z_axis.truncate().abs() * size.z)
            .xz()
            * SCALE;
        let at = project(center) - span * 0.5 - origin;
        if matches!(piece.part, Part::Birch | Part::Fir | Part::Spruce) {
            let r = span.x * 0.5;
            disk(&mut img, at + Vec2::splat(r), r, 0x386269);
        } else if span.x * span.y > 9. {
            let [x, y] = at.as_ivec2().to_array();
            let [w, h] = span.max(Vec2::ONE).as_ivec2().to_array();
            rect(
                &mut img,
                x,
                y,
                w,
                h,
                if piece.part == Part::Floe {
                    0x7ca2c8
                } else {
                    0x8395b2
                },
            );
            if w > 5 && h > 5 {
                rect(&mut img, x + 1, y + 1, w - 2, h - 2, 0x506685);
            }
        }
    }
    img
}

fn marker(c: &mut Canvas, p: Vec2, kind: usize, yaw: f32) {
    match kind {
        0 => {
            let [a, b, d, e] = [vec2(0., -8.), vec2(7., 6.), vec2(0., 3.), vec2(-7., 6.)]
                .map(|v| p + Vec2::from_angle(-yaw).rotate(v));
            c.quad([a, b, d, e], SNOW);
        }
        1 => {
            c.circle(p, 6., INK);
            c.circle(p, 4., BLUE);
        }
        2 => c.panel([p.x - 3., p.y - 3., 6., 6.], GOLD),
        _ => {
            c.quad(
                [
                    p - Vec2::Y * 8.,
                    p + Vec2::X * 8.,
                    p + Vec2::Y * 8.,
                    p - Vec2::X * 8.,
                ],
                VIOLET,
            );
            c.circle(p, 3., INK);
        }
    }
}

fn grid(c: &mut Canvas, margin: f32, mouse: Vec2, hover: bool) {
    c.terrain(MAP);
    if margin > 0. {
        c.outline(MAP, color(0xb1d5ff).with_w(68. / 255.), margin);
        c.outline(
            [
                320. + margin,
                68. + margin,
                512. - margin * 2.,
                512. - margin * 2.,
            ],
            BLUE,
            1.,
        );
    }
    for x in 0..8 {
        for y in 0..8 {
            let at = vec2(320. + x as f32 * 64., 68. + y as f32 * 64.);
            let cell = [at.x, at.y, 64., 64.];
            let hot = hover && contains(cell, mouse);
            if hot {
                c.panel(cell, color(0xffcc50).with_w(0.2));
            }
            let border = color(0xc6deff).with_w(1. / 3.);
            if x > 0 {
                c.line(at, at + Vec2::Y * 64., border, 1.);
            }
            if y > 0 {
                c.line(at, at + Vec2::X * 64., border, 1.);
            }
            let label = format!("{}{}", char::from(b'A' + x), y + 1);
            let base = at + vec2(5., 15.);
            for n in 0..8 {
                c.text(
                    &label,
                    base + Vec2::from_angle(TAU * n as f32 / 8.) * 1.5,
                    12,
                    INK,
                    true,
                    Left,
                );
            }
            c.text(
                &label,
                base,
                12,
                if hot { GOLD } else { color(0xc2d3e9) },
                true,
                Left,
            );
        }
    }
}

pub(super) fn targeting(c: &mut Canvas, g: &Training, ui: &Overlay) {
    let mega = g.rules.mega.as_ref().unwrap();
    let p = &g.players[0];
    let Some(o) = mega.supply.launcher(p.id) else {
        return;
    };
    let radius = g.arena.outskirts.as_ref().unwrap().storm.radius as f32;
    for (k, (x, w, name)) in [
        (320., 81., "Вы"),
        (404., 134., "Союзники"),
        (541., 146., "Постройки"),
        (690., 142., "Установки"),
    ]
    .into_iter()
    .enumerate()
    {
        c.plate([x, 18., w, 38.], SHADE, 7.);
        marker(c, vec2(x + 20., 37.), k, 0.);
        c.text(name, vec2(x + 34., 43.), 15, SNOW, true, Left);
    }
    let mouse = ui.cursor;
    let hover = contains(MAP, mouse);
    grid(c, 256. * (1. - radius / 210.), mouse, hover);
    for piece in g.arena.outskirts.as_ref().unwrap().timber.pieces() {
        let at = project(piece.key.location());
        c.panel([at.x - 2., at.y - 2., 4., 4.], GOLD);
    }
    for unit in &g.arena.units {
        marker(c, project(unit.position), 2, 0.);
    }
    for ally in &mega.supply.orders {
        if ally.team == p.team && ally.stage == Stage::Ready {
            marker(c, project(ally.position), 3, 0.);
        }
    }
    for ally in &g.players[1..] {
        if ally.team == p.team && ally.hp > 0 {
            marker(c, project(ally.position), 1, 0.);
        }
    }
    marker(c, project(p.position), 0, p.yaw);
    let left = (o.time - g.time).ceil() as u32;
    if hover {
        let r = RADIUS * SCALE;
        c.circle(mouse, r, color(0xff7346).with_w(0.4));
        c.arc(
            mouse,
            r,
            [0., TAU],
            32,
            if left == 0 { RED } else { SOFT },
            2.,
        );
        c.circle(mouse, 2., SNOW);
    }
    c.plate([320., 592., 159., 38.], SHADE, 7.);
    let tint = if left == 0 { SNOW } else { SOFT };
    c.arc(vec2(343., 607.), 8., [PI, TAU], 12, tint, 2.);
    c.arc(vec2(343., 615.), 8., [0., PI], 12, tint, 2.);
    for x in [335., 351.] {
        c.line(vec2(x, 607.), vec2(x, 615.), tint, 2.);
    }
    c.line(vec2(335., 609.), vec2(351., 609.), tint, 2.);
    c.quad(
        [
            vec2(335., 609.),
            vec2(336., 604.),
            vec2(339., 600.),
            vec2(343., 600.),
        ],
        GOLD,
    );
    c.triangle([vec2(335., 609.), vec2(343., 600.), vec2(343., 609.)], GOLD);
    c.text("Залп", vec2(365., 617.), 16, tint, true, Left);
    for j in 0..2 {
        c.plate(
            [423. + j as f32 * 20., 604., 17., 14.],
            if j < o.charges { GOLD } else { color(0x545454) },
            3.,
        );
    }
    if left > 0 {
        c.plate([517., 592., 118., 38.], SHADE, 7.);
        c.plate(
            [
                524.,
                621.,
                104. * (1. - (o.time - g.time) / COOLDOWN) as f32,
                4.,
            ],
            GOLD,
            2.,
        );
        c.text(&format!("{left} с"), vec2(576., 616.), 16, GOLD, true, Mid);
    }
    c.plate(EXIT, SHADE, 7.);
    c.plate([706., 599., 41., 24.], SNOW, 4.);
    c.text("Esc", vec2(726., 616.), 14, INK, true, Mid);
    c.text("Выход", vec2(756., 617.), 16, SNOW, true, Left);
}
