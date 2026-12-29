//! Storm and remaining lives from UI/match_events.gd.
use super::{
    BLUE, GOLD, INK, RED, SHADE, SNOW,
    canvas::{Align::*, Canvas, color},
};
use glam::{EulerRot, Vec2, Vec3Swizzles, vec2};
use snowstrike::{
    training::{Rules, Training},
    view::CENTER,
};

pub(super) fn status(c: &mut Canvas, g: &Training) {
    let storm = g.arena.outskirts.as_ref().unwrap().storm;
    let hue = if storm.moving { GOLD } else { BLUE };
    let label = match (storm.phase, storm.moving, storm.countdown) {
        (0, _, _) => "До метели",
        (_, _, 0) => "Финальная зона",
        (_, true, _) => "Метель наступает",
        _ => "До новой фазы",
    };
    c.plate([450., 56., 252., 44.], SHADE, 7.);
    c.text(label, vec2(466., 78.), 15, hue, true, Left);
    let secs = storm.countdown;
    if secs > 0 {
        c.plate([626., 60., 68., 24.], hue, 5.);
        c.text(
            &format!("{:02}:{:02}", secs / 60, secs % 60),
            vec2(660., 78.),
            15,
            INK,
            true,
            Mid,
        );
    }
    for i in 0..4 {
        let x = 463. + i as f32 * 57.;
        c.panel(
            [x, 86., 54., 9.],
            if i < storm.phase {
                BLUE
            } else {
                color(0x525252)
            },
        );
        if i + 1 == storm.phase {
            c.plate([x - 2., 83., 58., 15.], hue, 4.);
            c.text(
                &storm.phase.to_string(),
                vec2(x + 27., 96.),
                13,
                INK,
                true,
                Mid,
            );
        }
    }
    c.plate([126., 15., 93., 36.], SHADE, 7.);
    super::delivery::gem(c, vec2(150., 33.));
    let balance = g
        .rules
        .mega
        .as_ref()
        .unwrap()
        .supply
        .balance(g.players[0].id);
    c.text(&balance.to_string(), vec2(185., 39.), 18, SNOW, true, Mid);
    c.plate([18., 15., 104., 36.], SHADE, 7.);
    let remaining = Rules::RESPAWNS.saturating_sub(g.players[0].deaths);
    for i in 0..Rules::RESPAWNS {
        let tint = if i < remaining { RED } else { color(0x545454) };
        let at = vec2(41. + f32::from(i) * 29., 32.);
        c.circle(at + vec2(-5., -3.), 6., tint);
        c.circle(at + vec2(5., -3.), 6., tint);
        c.triangle(
            [
                at + vec2(-10., -0.1),
                at + vec2(10., -0.1),
                at + vec2(0., 11.),
            ],
            tint,
        );
    }
    let p = g.viewer();
    if p.hp == 0 || !storm.outside(p.position) {
        return;
    }
    let location = p.position.xz();
    let bounds = Vec2::splat(storm.radius as f32);
    let escape = location.clamp(-bounds, bounds) - location;
    let yaw = g.view.camera.orientation.to_euler(EulerRot::YXZ).0;
    let dir = Vec2::from_angle(yaw).rotate(escape.normalize_or_zero());
    let tip = CENTER + dir * 83.;
    let base = tip - dir * 18.;
    let wing = dir.perp() * 11.;
    c.triangle([tip, base + wing, base - wing], INK);
    c.triangle(
        [tip - dir * 3., base + wing * 0.68, base - wing * 0.68],
        GOLD,
    );
    c.plate([482., 224., 188., 30.], SHADE, 7.);
    c.text(
        &format!("До границы {} м", escape.length().ceil() as u32),
        vec2(576., 245.),
        16,
        GOLD,
        true,
        Mid,
    );
    c.plate([20., 409., 220., 30.], RED, 7.);
    c.text(
        &format!("−{} ОЗ каждую секунду", storm.damage()),
        vec2(33., 430.),
        14,
        INK,
        true,
        Left,
    );
}

// Physical building hotkeys and tool silhouettes from UI/build_hud.gd.
const ICONS: [&[(i8, i8)]; 7] = [
    &[
        (-14, -10),
        (14, -10),
        (14, 10),
        (-14, 10),
        (-14, -10),
        (0, -10),
        (0, 10),
    ],
    &[(-16, 4), (-6, -6), (16, -6), (6, 4), (-16, 4)],
    &[
        (-15, 11),
        (-15, 5),
        (-5, 5),
        (-5, -2),
        (5, -2),
        (5, -9),
        (15, -9),
    ],
    &[(-16, 8), (0, -10), (16, 8), (-16, 8), (0, 2), (0, -10)],
    &[(-11, 11), (-9, 4), (6, -11), (11, -6), (-4, 9), (-11, 11)],
    &[
        (-13, -7),
        (0, -12),
        (13, -7),
        (13, 7),
        (0, 12),
        (-13, 7),
        (-13, -7),
        (0, -2),
        (13, -7),
        (0, -2),
        (0, 12),
    ],
    &[
        (-6, 10),
        (-6, -4),
        (-10, -4),
        (0, -14),
        (10, -4),
        (6, -4),
        (6, 10),
        (-6, 10),
        (-6, -4),
        (6, -4),
    ],
];

fn key_hint(c: &mut Canvas, key: &str, label: &str, at: Vec2) {
    let mut px = 14;
    while px > 10 && c.width(key, px, true) > 100. {
        px -= 1;
    }
    let w = (c.width(key, px, true) + 16.).max(30.);
    c.plate([at.x, at.y - 18., w, 24.], SNOW, 4.);
    c.text(key, at + Vec2::X * w * 0.5, px, INK, true, Mid);
    c.text(label, at + Vec2::X * (w + 8.), 15, SNOW, false, Left);
}

pub(super) fn building(
    c: &mut Canvas,
    g: &Training,
    ui: &crate::interface::Overlay,
    mega: &snowstrike::training::mega::Mega,
) {
    use crate::interface::{Action, BUILD_KEYS};
    use snowstrike::{arena::timber::Kind, training::mega::Stage};
    let p = &g.players[0];
    let carrying = mega
        .supply
        .launcher(p.id)
        .is_some_and(|o| o.stage == Stage::Bag);
    c.transformed(vec2(272., 77.), Vec2::splat(0.76), |c| {
        for (i, key) in BUILD_KEYS.iter().enumerate() {
            if i == 6 && !carrying {
                break;
            }
            let col = if ui.build_held[i] || (i == 6 && ui.delivery.placing) {
                GOLD
            } else {
                SNOW
            };
            let y = 193. + i as f32 * 50.;
            c.plate([1043., y, 91., 44.], SHADE, 7.);
            c.plate([1094., y + 7., 32., 30.], col, 5.);
            c.text(&key.label(), vec2(1110., y + 28.), 18, INK, true, Mid);
            let mut points = [Vec2::ZERO; 11];
            for (p, &(x, dy)) in points.iter_mut().zip(ICONS[i]) {
                *p = vec2(1071. + f32::from(x), y + 22. + f32::from(dy));
            }
            c.path(&points[..ICONS[i].len()], 2.4, |_| col);
            if i == 0 {
                c.line(vec2(1057., y + 22.), vec2(1085., y + 22.), col, 2.);
            }
            if i == 1 {
                c.line(vec2(1066., y + 26.), vec2(1076., y + 16.), col, 2.);
            }
        }
    });
    if g.motion.transit.gliding {
        c.plate([414., 493., 324., 31.], SHADE, 7.);
        if p.velocity.y > 0. {
            c.text("Дельтаплан", vec2(576., 514.), 15, BLUE, true, Mid);
        } else {
            key_hint(
                c,
                &ui.key_name(Action::Crouch as usize),
                "Зажми для снижения",
                vec2(432., 515.),
            );
        }
    }
    if ui.editing_timber() {
        c.plate([440., 398., 272., 32.], SHADE, 7.);
        if let Some(target) = ui.selected_timber(g) {
            let piece = target.piece;
            let hint = if piece.key.kind == Kind::Stairs {
                "Сменить направление"
            } else {
                "Сменить сектор"
            };
            c.plate([507., 371., 138., 20.], SHADE, 7.);
            c.panel(
                [
                    514.,
                    379.,
                    124. * f32::from(piece.hp) / f32::from(piece.key.kind.hp()),
                    5.,
                ],
                BLUE,
            );
            key_hint(c, "ЛКМ", hint, vec2(454., 420.));
        } else {
            c.text(
                "Наведите на постройку",
                vec2(576., 420.),
                16,
                SNOW,
                false,
                Mid,
            );
        }
    }
}
