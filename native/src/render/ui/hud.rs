use super::super::{
    mesh::COLORS,
    scene::{BLADE, HAND_BASE},
};
use super::{
    BLUE, GOLD, INK, RED, SHADE, SNOW, SOFT,
    canvas::{Align::*, Canvas, Tint, color},
};
use crate::interface::{Action, Overlay};
use glam::{Vec2, Vec3, vec2, vec4};
use snowstrike::{
    movement::DASH_COOLDOWN,
    player::{HEAL_TICKS, Player, RECOVERY_TICKS, WIND_MIN},
    throws::Kind,
    training::{Training, Wheel},
    view::{CENTER, smooth},
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

const NAMES: [&str; 11] = [
    "Снег",
    "Лёд",
    "Лечение",
    "Жёлтый",
    "Мороз",
    "Дымовая граната",
    "Попрыгунчик",
    "Подозрительный снежок",
    "Трансфер",
    "Обычная граната",
    "Осколочная граната",
];
const SHORT: [&str; 11] = [
    "Снег",
    "Лёд",
    "Лечение",
    "Жёлтый",
    "Мороз",
    "Дымовая",
    "Попрыгунчик",
    "Подозрительный",
    "Трансфер",
    "Граната",
    "Осколочная",
];

fn reserve(p: &Player, k: Kind) -> String {
    if k == Kind::Snow {
        "∞".to_owned()
    } else {
        p.hand.bag[k as usize].to_string()
    }
}

fn tag(c: &mut Canvas, g: &Training) {
    let other = &g.players[1];
    let camera = g.view.camera;
    let eye = other.eye();
    if other.hp == 0
        || eye.distance_squared(camera.eye) > 24. * 24.
        || g.sim.obscured(camera.eye, eye)
        || g.arena.ray(camera.eye, eye, false).is_some()
    {
        return;
    }
    let top = other.position + Vec3::Y * (other.pose().height + 0.27);
    let Some(mut at) = camera.screen(top) else {
        return;
    };
    if !(20. ..=1132.).contains(&at.x) || !(64. ..=550.).contains(&at.y) {
        return;
    }
    let w = c.width("Кедр", 14, false) + 14.;
    at.x = at.x.clamp(w * 0.5 + 5., 1147. - w * 0.5);
    c.plate([at.x - w * 0.5 - 3., at.y - 15., w + 6., 21.], SHADE, 4.);
    c.text("Кедр", at + Vec2::Y, 14, BLUE, false, Mid);
}

fn events(c: &mut Canvas, age: f32) {
    if age >= 2. {
        return;
    }
    let t = smooth(0., 0.16, age) * (1. - smooth(1.7, 2., age));
    let y = 526. + 24. * (1. - t);
    let w = c.width("Кедр", 16, true) + 64.;
    let x = 576. - w * 0.5;
    c.plate([x, y - 20., w, 33.], INK.with_w(t * 0.96), 6.);
    let skull = vec2(x + 21., y - 6.);
    c.circle(skull, 9., GOLD.with_w(t));
    c.panel([x + 16., y - 1., 10., 7.], GOLD.with_w(t));
    for side in [-1., 1.] {
        c.circle(skull + vec2(3.5 * side, 1.), 2.3, INK.with_w(t));
        c.panel([x + 20. + side * 2., y + 3., 1., 3.], INK.with_w(t));
    }
    c.text(
        "Кедр",
        vec2(x + 41., y + 2.),
        16,
        SNOW.with_w(t),
        true,
        Left,
    );
    let alpha = smooth(0., 0.13, age) * smooth(0., 0.15, 1.98 - age);
    let edge = 1136. + ((1. - alpha) * 48.).round();
    let w = c.width("Кедр", 16, false).ceil() + 32.;
    c.plate(
        [edge - w, 17., w, 30.],
        INK.lerp(RED, 0.28).with_w(alpha),
        7.,
    );
    c.text(
        "Кедр",
        vec2(edge - 16., 38.),
        16,
        SNOW.with_w(alpha),
        false,
        Right,
    );
    let edge = edge - w - 3.;
    let w = c.width("Иней", 16, false).ceil() + 32.;
    c.plate([edge - w, 17., w, 30.], SHADE.with_w(0.93 * alpha), 7.);
    c.text(
        "Иней",
        vec2(edge - w + 16., 38.),
        16,
        BLUE.with_w(alpha),
        false,
        Left,
    );
}

fn health(c: &mut Canvas, p: &Player, heal_key: &str) {
    let green = color(COLORS[2]);
    c.card(
        [19., 565., 166., 60.],
        if p.hp > 25 { SNOW } else { RED },
        SHADE,
        8.,
    );
    c.plate([26., 569., 43., 38.], RED, 7.);
    c.panel([36., 585., 22., 6.], INK);
    c.panel([44., 577., 6., 22.], INK);
    c.text(&p.hp.to_string(), vec2(76., 601.), 32, SNOW, true, Left);
    if p.recovery_left > 0 {
        let recovery = 1. - f32::from(p.recovery_left) / f32::from(RECOVERY_TICKS);
        c.arc(
            vec2(155., 587.),
            12.,
            [-FRAC_PI_2, TAU * recovery - FRAC_PI_2],
            31,
            green,
            3.,
        );
        c.text("+", vec2(155., 592.), 15, green, true, Mid);
    }
    for i in 0..10 {
        let x = 26. + 14. * i as f32;
        c.panel([x, 611., 13., 8.], color(0x515151));
        let amount = f32::from(p.hp.saturating_sub(i * 10)).min(10.) / 10.;
        if amount > 0. {
            c.panel([x, 611., 13. * amount, 8.], RED);
        }
    }
    c.card(
        [191., 567., 58., 58.],
        if p.heals > 0 { green } else { SOFT },
        SHADE,
        0.,
    );
    c.icon(2, vec2(222., 592.), Vec2::splat(56.), false);
    if p.heal_ticks > 0 || p.heals == 0 {
        let remaining = if p.heals > 0 {
            f32::from(p.heal_ticks) / f32::from(HEAL_TICKS)
        } else {
            1.
        };
        c.panel(
            [192., 624. - 56. * remaining, 56., 56. * remaining],
            color(0x121212).with_w(0.604),
        );
    }
    let at = vec2(195., 621.);
    let heals = p.heals.to_string();
    for i in 0..12 {
        c.text(
            &heals,
            at + Vec2::from_angle(TAU * i as f32 / 12.) * 2.,
            16,
            INK,
            true,
            Left,
        );
    }
    c.text(&heals, at, 16, SNOW, true, Left);
    let w = c.width(heal_key, 13, true) + 10.;
    c.plate([248. - w, 568., w, 19.], SNOW, 4.);
    c.text(heal_key, vec2(248. - w * 0.5, 582.), 13, INK, true, Mid);
}

fn slots(c: &mut Canvas, g: &Training) {
    let team_base = color(0x101c32);
    let light = RED.lerp(Tint::ONE, 0.18);
    let kind = g.players[0].hand.kind as usize;
    c.quad(
        [
            vec2(385., 590.),
            vec2(767., 590.),
            vec2(824., 648.),
            vec2(328., 648.),
        ],
        color(0x101b30).lerp(RED, 0.24).with_w(0.94),
    );
    c.line(vec2(329., 648.), vec2(386., 590.), RED, 2.);
    c.line(vec2(823., 648.), vec2(766., 590.), RED, 2.);
    for (number, x) in [(1, 391.), (2, 479.), (3, 575.), (4, 671.), (5, 781.)] {
        let selected = number == if g.icicle { 4 } else { 1 };
        let edge = if selected {
            light
        } else {
            team_base.lerp(RED, 0.7)
        };
        let fill = team_base.lerp(RED, if selected { 0.38 } else { 0.18 });
        let pos = vec2(x, 583.);
        match number {
            1 => {
                c.circle(pos, 40., color(0x1b1b1b));
                c.circle(pos, 38., edge);
                c.circle(pos, 36., fill);
                c.icon(HAND_BASE + kind, pos, Vec2::splat(76.), false);
            }
            5 => {
                let purple = color(0xbcafff);
                let top = pos - vec2(0., 39.);
                let right = pos + vec2(61., 0.);
                let bottom = pos + vec2(0., 39.);
                let left = pos - vec2(61., 0.);
                c.quad([top, right, bottom, left], color(0x333333));
                c.path(&[top, right, bottom, left, top], 1.6, |_| purple);
                for side in [-1., 1.] {
                    let tip = pos + vec2(side * 52., 0.);
                    c.path(
                        &[
                            tip + vec2(-side * 10., -6.),
                            tip,
                            tip + vec2(-side * 10., 6.),
                        ],
                        2.,
                        |_| purple,
                    );
                }
                c.text("–", vec2(x, 589.), 20, purple, false, Mid);
            }
            _ => {
                let d = if selected { 2. } else { 1. };
                c.plate([x - 46., 552., 92., 62.], edge, 13.);
                c.plate(
                    [x - 46. + d, 552. + d, 92. - 2. * d, 62. - 2. * d],
                    fill,
                    13.,
                );
                if number == 4 {
                    c.icon(BLADE, pos, vec2(68., 47.), true);
                } else {
                    c.text("–", vec2(x, 589.), 20, RED, false, Mid);
                }
            }
        }
        let accent = if number == 1 || number == 4 {
            RED
        } else {
            color(0x829ab4)
        };
        if selected {
            c.plate([x - 17., 624., 34., 22.], light, 5.);
        }
        c.text(
            &number.to_string(),
            vec2(x, 641.),
            16,
            if selected { INK } else { accent },
            true,
            Mid,
        );
    }
    let left = g.motion.dash_cooldown;
    let ready = left == 0 && (g.motion.air_dash || g.motion.grounded);
    let tint = if ready { BLUE } else { SOFT };
    c.plate([258., 584., 94., 34.], SHADE, 7.);
    if left > 0 {
        c.text("Рывок", vec2(265., 606.), 13, SOFT, false, Left);
        c.text(
            &format!("{:.1}", f32::from(left.div_ceil(6)) * 0.1),
            vec2(346., 606.),
            14,
            BLUE,
            true,
            Right,
        );
    } else {
        c.text("Рывок", vec2(305., 606.), 14, tint, false, Mid);
    }
    c.panel(
        [
            263.,
            612.,
            84. * (1. - f32::from(left) / f32::from(DASH_COOLDOWN)),
            3.,
        ],
        tint,
    );
}

fn equipment(c: &mut Canvas, g: &Training) {
    let p = &g.players[0];
    let kind = if g.icicle { 0 } else { p.hand.kind as usize };
    let col = color(COLORS[kind]);
    c.card([854., 565., 279., 60.], col, SHADE, 8.);
    c.plate([858., 569., 51., 52.], color(0x3d3d3d), 7.);
    c.icon(
        if g.icicle { BLADE } else { kind },
        vec2(884., 594.),
        Vec2::splat(52.),
        true,
    );
    c.text(
        if g.icicle {
            "Ближний бой"
        } else {
            NAMES[kind]
        },
        vec2(914., 587.),
        13,
        col,
        false,
        Left,
    );
    c.text(
        if g.icicle {
            "Обычная сосулька"
        } else {
            "Руки"
        },
        vec2(912., 614.),
        17,
        SNOW,
        true,
        Left,
    );
    if g.icicle {
        c.text("Холодное", vec2(1117., 587.), 14, SOFT, false, Right);
    } else {
        c.text(
            &reserve(p, p.hand.kind),
            vec2(1116., 612.),
            17,
            SNOW,
            true,
            Right,
        );
    }
    let mut y = 522.;
    for (time, text, hue) in [
        (p.cold, "МОРОЗ", color(COLORS[4])),
        (p.lemon, "ЖЁЛТЫЙ", color(COLORS[3])),
        (p.shield, "ЗАЩИТА", BLUE),
    ] {
        if time > 0. {
            c.plate([36., y, 168., 26.], SHADE, 7.);
            c.text(text, vec2(47., y + 19.), 15, hue, false, Left);
            c.text(
                &format!("{time:.1} с"),
                vec2(191., y + 19.),
                14,
                SNOW,
                false,
                Right,
            );
            y -= 30.;
        }
    }
}

fn sight(c: &mut Canvas, g: &Training) {
    let mut mark = None;
    if let Some(guide) = g.arc() {
        let alpha = guide.alpha;
        for (width, tint) in [
            (10., vec4(0.28, 0.39, 0.53, 0.14)),
            (8., vec4(0.95, 0.97, 1., 0.16)),
            (5., Tint::ONE.with_w(0.32)),
            (2.5, Tint::ONE.with_w(0.85)),
        ] {
            c.path(&guide.path, width, |i| {
                tint.with_w(tint.w * alpha * smooth(0.01, 0.49, i as f32 / 40.))
            });
        }
        mark = guide.mark();
        if let (Some(dots), Some(end)) = (guide.marker, mark) {
            for at in dots {
                c.circle(at, 1.9, vec4(0.12, 0.2, 0.3, 0.46 * alpha));
                c.circle(at, 1.23, Tint::ONE.with_w(alpha));
            }
            c.circle(end, 3.8, vec4(0.15, 0.23, 0.31, 0.58 * alpha));
            c.circle(end, 2.4, Tint::ONE.with_w(alpha));
        }
    }
    for i in 0..4 {
        let angle = i as f32 * FRAC_PI_2;
        if mark.is_none() {
            let d = Vec2::from_angle(angle);
            c.line(CENTER + d * 5., CENTER + d * 12., INK, 4.);
            c.line(CENTER + d * 5., CENTER + d * 11., SNOW, 2.);
        }
        if g.hit_left > 0. {
            let d = Vec2::from_angle(angle + FRAC_PI_4);
            let start = CENTER + d * (7. + g.hit_left * 24.);
            c.line(start, start + d * 8., INK, 5.);
            c.line(start, start + d * 8., GOLD, 3.);
        }
    }
    let hand = &g.players[0].hand;
    if !g.icicle && hand.wind >= WIND_MIN {
        let power = hand.strength() as f32;
        let pos = mark.map_or(CENTER, |v| v + vec2(0., 13.));
        c.arc(pos, 20., [0.62, PI - 0.62], 19, INK, 5.);
        c.arc(
            pos,
            20.,
            [0.62, 0.62 + (PI - 1.24) * power.max(0.015)],
            19,
            if power >= 1. { GOLD } else { SNOW },
            3.,
        );
    }
}

pub fn draw(c: &mut Canvas, g: &Training, ui: &Overlay) {
    let p = &g.players[0];
    let speed = vec2(p.velocity.x, p.velocity.z).length();
    if g.settings.fx && speed > 11. {
        for j in 0..28 {
            let v = Vec2::from_angle(TAU * j as f32 / 28.) * 629. * vec2(1., 0.55);
            c.line(CENTER + v, CENTER + v * 0.79, Tint::ONE.with_w(0.27), 2.);
        }
    }
    tag(c, g);
    c.plate([477., 15., 198., 36.], SHADE, 7.);
    c.plate([477., 15., 47., 36.], RED, 7.);
    c.plate([628., 15., 47., 36.], BLUE, 7.);
    c.text(&g.score.to_string(), vec2(500., 41.), 21, INK, true, Mid);
    c.text("0", vec2(652., 41.), 21, INK, true, Mid);
    let seconds = g.time.ceil() as u32;
    c.text(
        &format!("{:02}:{:02}", seconds / 60, seconds % 60),
        vec2(576., 40.),
        19,
        SNOW,
        true,
        Mid,
    );
    events(c, g.out_age);
    health(c, p, &ui.key_name(Action::Heal as usize));
    slots(c, g);
    equipment(c, g);
    c.plate([20., 18., 142., 24.], SHADE, 7.);
    c.text(
        &format!("{speed:.1} м/с"),
        vec2(91., 35.),
        14,
        SOFT,
        false,
        Mid,
    );
    sight(c, g);
}

pub fn wheel(c: &mut Canvas, g: &Training) {
    let p = &g.players[0];
    let choice = g.wheel.choice(&g.kinds, p);
    let count = g.kinds.len();
    let step = TAU / count as f32;
    let radius = 173.;
    let gap = if count == 1 { 0. } else { 0.018 };
    let points = 120_usize.div_ceil(count);
    for (i, &kind) in g.kinds.iter().enumerate() {
        let angle = Wheel::angle(i, count);
        let selected = choice == Some(kind);
        let empty = !p.hand.available(kind);
        let outer = radius + if selected { 4. } else { 0. };
        let inner = radius * 0.48;
        let range = [angle - step * 0.5 + gap, angle + step * 0.5 - gap];
        let fill = if empty {
            color(0x272727)
        } else {
            color(0x4e4e4e)
        }
        .with_w(if selected { 0.85 } else { 0.533 });
        c.arc(
            CENTER,
            (inner + outer) * 0.5,
            range,
            points,
            fill,
            outer - inner,
        );
        let border = if selected {
            color(COLORS[kind as usize])
        } else {
            Tint::ONE.with_w(0.467)
        };
        c.arc(
            CENTER,
            outer - 2.,
            range,
            points,
            border,
            if selected { 4. } else { 2. },
        );
        c.arc(
            CENTER,
            inner + 1.,
            range,
            points,
            Tint::ONE.with_w(1. / 3.),
            2.,
        );
        let pos = CENTER + Vec2::from_angle(angle) * radius * 0.735;
        let at = pos - vec2(0., 9.);
        c.icon(kind as usize, at, Vec2::splat(48.), false);
        if empty {
            c.circle(at, 24., color(0x232323).with_w(0.667));
        }
        c.plate([pos.x - 21., pos.y + 17., 42., 22.], color(0x1b1b1b), 5.);
        c.text(
            &reserve(p, kind),
            pos + vec2(0., 34.),
            17,
            if empty {
                color(0xb1c8df)
            } else {
                color(0xf6f9ff)
            },
            true,
            Mid,
        );
    }
    if let Some(kind) = choice {
        c.plate([504., 310., 144., 28.], INK, 7.);
        c.text(
            SHORT[kind as usize],
            vec2(576., 330.),
            14,
            color(COLORS[kind as usize]),
            false,
            Mid,
        );
    }
    let point = CENTER + g.wheel.cursor.clamp_length_max(72.);
    c.circle(point, 5., INK);
    c.circle(point, 3.5, SNOW);
}
