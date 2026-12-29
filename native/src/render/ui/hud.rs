use super::super::{
    mesh::COLORS,
    scene::{BLADE, HAND_BASE, ITEM_BASE},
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
    training::{Message, Mode, Training, Wheel},
    view::{CENTER, ZOOMS, smooth},
    weapons::{Gadget, Gun, Slot},
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

pub(super) const NAMES: [&str; 11] = [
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
pub(super) const SHORT: [&str; 11] = [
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

fn team(p: &Player) -> Tint {
    if p.team == 0 { RED } else { BLUE }
}

fn tags(c: &mut Canvas, g: &Training) {
    let viewer = g.viewer();
    let camera = g.view.camera;
    for u in &g.arena.units {
        if u.gadget != Gadget::Turret {
            continue;
        }
        let point = u.position + Vec3::Y * 1.3;
        let distance = point.distance(camera.eye);
        if distance < 22.
            && g.arena.ray(camera.eye, point, false).is_none()
            && let Some(at) = camera.screen(point)
        {
            let px = (0.005 * 28. * 324. / ((camera.fov.to_radians() * 0.5).tan() * distance))
                .clamp(7., 48.) as u8;
            let col = if u.team == 0 { RED } else { BLUE };
            c.text(
                &u.hp.to_string(),
                at + Vec2::Y * (px as f32 * 0.35),
                px,
                col,
                true,
                Mid,
            );
        }
    }
    let mut visible = Vec::new();
    for other in &g.players {
        if other.id == viewer.id || other.hp == 0 {
            continue;
        }
        let head = other.position + Vec3::Y * (other.pose().height - 0.23);
        let distance = head.distance_squared(camera.eye);
        if (distance > 24. * 24. && other.team != viewer.team)
            || camera.screen(head).is_none()
            || g.sim.obscured(camera.eye, head)
            || g.arena.ray(camera.eye, head, false).is_some()
            || g.players
                .iter()
                .any(|p| p.id != other.id && p.id != viewer.id && p.blocks_sight(camera.eye, head))
        {
            continue;
        }
        if let Some(at) = camera.screen(head + Vec3::Y * 0.5) {
            visible.push((distance, at, other));
        }
    }
    visible.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut occupied: Vec<(Vec2, f32)> = Vec::new();
    for (distance, mut at, other) in visible {
        if distance > 24. * 24. {
            if at.y > 62. && at.y < 545. {
                c.triangle(
                    [at + vec2(-5., -4.), at + vec2(5., -4.), at + vec2(0., 3.)],
                    team(other),
                );
            }
            continue;
        }
        if !(20. ..=1132.).contains(&at.x) || !(64. ..=550.).contains(&at.y) {
            continue;
        }
        let w = c.width(&other.nick, 14, false) + 14.;
        at.x = at.x.clamp(w * 0.5 + 5., 1147. - w * 0.5);
        for offset in 0..3 {
            if !occupied.iter().any(|&(p, width)| {
                (at.y - p.y).abs() < 23. && (at.x - p.x).abs() < (w + width) * 0.5 + 8.
            }) {
                occupied.push((at, w));
                c.plate([at.x - w * 0.5 - 3., at.y - 15., w + 6., 21.], SHADE, 4.);
                c.text(&other.nick, at + Vec2::Y, 14, team(other), false, Mid);
                break;
            }
            if offset == 2 || at.y < 88. {
                break;
            }
            at.y -= 24.;
        }
    }
}

fn elimination(c: &mut Canvas, name: &str, age: f32, row: usize) {
    let t = smooth(0., 0.16, age) * (1. - smooth(1.7, 2., age));
    let y = 526. - 38. * row as f32 + 24. * (1. - t);
    let w = c.width(name, 16, true) + 64.;
    let x = 576. - w * 0.5;
    c.plate([x, y - 20., w, 33.], INK.with_w(t * 0.96), 6.);
    let skull = vec2(x + 21., y - 6.);
    c.circle(skull, 9., GOLD.with_w(t));
    c.panel([x + 16., y - 1., 10., 7.], GOLD.with_w(t));
    for side in [-1., 1.] {
        c.circle(skull + vec2(3.5 * side, 1.), 2.3, INK.with_w(t));
        c.panel([x + 20. + side * 2., y + 3., 1., 3.], INK.with_w(t));
    }
    c.text(name, vec2(x + 41., y + 2.), 16, SNOW.with_w(t), true, Left);
}

fn events(c: &mut Canvas, g: &Training) {
    for row in &g.feed {
        let alpha = smooth(0., 0.13, row.age) * smooth(0., 0.15, 1.98 - row.age);
        let mut edge = 1136. + ((1. - alpha) * 48.).round();
        let y = (17. + row.y).round();
        if row.count > 1 && !row.message.major() {
            let tint = if matches!(row.message, Message::Text(_)) {
                BLUE
            } else {
                RED
            };
            c.plate([edge - 44., y, 44., 30.], tint.with_w(alpha), 5.);
            c.text(
                &format!("×{}", row.count),
                vec2(edge - 22., y + 20.),
                14,
                INK.with_w(alpha),
                true,
                Mid,
            );
            edge -= 48.;
        }
        let (text, tint) = match &row.message {
            Message::Horn | Message::Storm { .. } | Message::Lives { .. } => {
                let (title, tint) = match row.message {
                    Message::Horn => ("Сигнал к атаке", GOLD),
                    Message::Storm { moving: true } => ("Надвигается метель", GOLD),
                    Message::Storm { moving: false } => ("Метель стихла", BLUE),
                    Message::Lives { deaths: 1 } => ("Осталось два возрождения", RED),
                    Message::Lives { deaths: 2 } => ("Осталось одно возрождение", RED),
                    Message::Lives { deaths: 3 } => ("Последняя жизнь", RED),
                    _ => ("Вы выбыли", RED),
                };
                super::objectives::notice(c, title, tint, row.age, row.y, g.settings.fx);
                continue;
            }
            Message::Text(text) => (text.as_str(), BLUE.lerp(SNOW, 0.63)),
            Message::Elimination { victim, .. } | Message::Fall { victim } => {
                let victim = &g.players[*victim].nick;
                let w = c.width(victim, 16, false).ceil() + 32.;
                c.plate([edge - w, y, w, 30.], INK.lerp(RED, 0.28).with_w(alpha), 7.);
                c.text(
                    victim,
                    vec2(edge - 16., y + 21.),
                    16,
                    SNOW.with_w(alpha),
                    false,
                    Right,
                );
                edge -= w + 3.;
                let cause = match row.message {
                    Message::Fall { .. } => "Падение",
                    Message::Elimination { owner: Some(i), .. } => g.players[i].nick.as_str(),
                    _ if g.rules.mode == Mode::Assault => "За пределами сектора",
                    _ if g.rules.mode == Mode::Mega => "Метель",
                    _ => "Снег",
                };
                (cause, BLUE)
            }
        };
        let w = c.width(text, 16, false).ceil() + 32.;
        c.plate([edge - w, y, w, 30.], SHADE.with_w(0.93 * alpha), 7.);
        c.text(
            text,
            vec2(edge - w + 16., y + 21.),
            16,
            tint.with_w(alpha),
            false,
            Left,
        );
    }
}

fn feedback(c: &mut Canvas, g: &Training) {
    let p = &g.players[0];
    if g.settings.fx && p.hp <= 30 {
        let alpha = (0.13 + 0.045 * (g.view.timer * 4.5).sin()) * (1. - f32::from(p.hp) / 45.);
        let edge = vec4(1., 0.12, 0.16, alpha * 2.);
        let clear = edge.with_w(0.);
        let corners = [
            Vec2::ZERO,
            vec2(1152., 0.),
            vec2(1152., 648.),
            vec2(0., 648.),
        ];
        for i in 0..4 {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            c.gradient(
                [a, b, b.lerp(CENTER, 0.32), a.lerp(CENTER, 0.32)],
                [edge, edge, clear, clear],
            );
        }
    }
    if g.hurt_left > 0. {
        let angle = g.damage_direction + p.yaw - FRAC_PI_2;
        let alpha = (g.hurt_left * 3.).min(1.);
        let tint = color(0xff684d).with_w(alpha);
        for (width, col) in [(7., INK.with_w(alpha)), (4., tint)] {
            c.arc(CENTER, 62., [angle - 0.44, angle + 0.44], 21, col, width);
        }
        let forward = Vec2::from_angle(angle);
        let base = CENTER + forward * 67.;
        let side = forward.perp() * 8.;
        c.triangle([base + side, base + forward * 11., base - side], tint);
    }
    for (i, &(victim, age)) in g.eliminations.iter().enumerate() {
        elimination(c, &g.players[victim].nick, age, i);
    }
}

fn health(c: &mut Canvas, p: &Player, heal_key: Option<&str>) {
    let green = color(COLORS[2]);
    c.card(
        [19., 565., 166., 60.],
        if p.hp > 25 { SNOW } else { RED },
        SHADE,
        8.,
    );
    c.plate([26., 569., 43., 38.], team(p), 7.);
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
            c.panel([x, 611., 13. * amount, 8.], team(p));
        }
    }
    let Some(heal_key) = heal_key else { return };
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
    let accent = team(&g.players[0]);
    let light = accent.lerp(Tint::ONE, 0.18);
    let kind = g.players[0].hand.kind as usize;
    c.quad(
        [
            vec2(385., 590.),
            vec2(767., 590.),
            vec2(824., 648.),
            vec2(328., 648.),
        ],
        color(0x101b30).lerp(accent, 0.24).with_w(0.94),
    );
    c.line(vec2(329., 648.), vec2(386., 590.), accent, 2.);
    c.line(vec2(823., 648.), vec2(766., 590.), accent, 2.);
    let guns = &g.players[0].guns;
    for (number, x) in [(1, 391.), (2, 479.), (3, 575.), (4, 671.), (5, 781.)] {
        let selected = number == guns.slot as u8;
        let gun = match number {
            2 => guns.primary,
            3 => guns.backup,
            _ => None,
        };
        let edge = if selected {
            light
        } else {
            team_base.lerp(accent, 0.7)
        };
        let fill = team_base.lerp(accent, if selected { 0.38 } else { 0.18 });
        let pos = vec2(x, 583.);
        match number {
            1 => {
                c.circle(pos, 40., color(0x1b1b1b));
                c.circle(pos, 38., edge);
                c.circle(pos, 36., fill);
                c.icon(HAND_BASE + kind, pos, Vec2::splat(76.), false);
            }
            5 => super::equipment::gadget_slot(c, pos, guns.gadget, selected, false, false),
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
                } else if let Some(gun) = gun {
                    c.icon(ITEM_BASE + gun as usize, pos, vec2(68., 47.), true);
                } else {
                    c.text("–", vec2(x, 589.), 20, accent, false, Mid);
                }
            }
        }
        let accent = if number == 5 && guns.gadget.is_some() {
            let badge = if selected { GOLD } else { BLUE };
            c.plate([x + 32., 599., 24., 20.], badge, 4.);
            c.text(
                &guns.charges.to_string(),
                vec2(x + 44., 614.),
                14,
                INK,
                true,
                Mid,
            );
            badge
        } else if number == 1 || number == 4 || gun.is_some() {
            accent
        } else {
            color(0x829ab4)
        };
        if selected {
            c.plate(
                [x - 17., 624., 34., 22.],
                if number == 5 { GOLD } else { light },
                5.,
            );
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
    let p = g.viewer();
    let icicle = p.guns.slot == Slot::Blade;
    let kind = p.kind() as usize;
    let col = color(COLORS[kind]);
    c.card([854., 565., 279., 60.], col, SHADE, 8.);
    c.plate([858., 569., 51., 52.], color(0x3d3d3d), 7.);
    if let Some(gadget) = p.guns.active_gadget() {
        c.icon(
            ITEM_BASE + gadget as usize,
            vec2(884., 594.),
            Vec2::splat(52.),
            true,
        );
        let desc = if gadget == Gadget::Rocket {
            "Реактивный"
        } else {
            "Капсула"
        };
        c.text(desc, vec2(914., 587.), 13, col, false, Left);
        c.text("Гаджет", vec2(1117., 587.), 14, SOFT, false, Right);
        c.text(gadget.title(), vec2(912., 614.), 14, SNOW, true, Left);
        let left = format!("{} из {}", p.guns.charges, gadget.charges());
        c.text(&left, vec2(1116., 612.), 17, SNOW, true, Right);
        return;
    }
    c.icon(
        if icicle { BLADE } else { kind },
        vec2(884., 594.),
        Vec2::splat(52.),
        true,
    );
    c.text(
        if icicle {
            "Ближний бой"
        } else if p.guns.current().is_some() {
            SHORT[kind]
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
        if icicle {
            "Обычная сосулька"
        } else if let Some(gun) = p.guns.current() {
            gun.title()
        } else {
            "Руки"
        },
        vec2(912., 614.),
        17,
        SNOW,
        true,
        Left,
    );
    if icicle {
        c.text("Холодное", vec2(1117., 587.), 14, SOFT, false, Right);
    } else if let Some(gun) = p.guns.current() {
        let slot = if p.guns.primary == Some(gun) {
            "Основное"
        } else {
            "Вторичное"
        };
        c.text(slot, vec2(1117., 587.), 14, SOFT, false, Right);
        c.text(
            &p.rounds(gun).to_string(),
            vec2(1070., 613.),
            18,
            SNOW,
            true,
            Right,
        );
        c.plate([1077., 594., 42., 23.], col, 4.);
        c.text(&reserve(p, p.kind()), vec2(1098., 611.), 15, INK, true, Mid);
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

fn scope(c: &mut Canvas, index: usize) {
    let dark = color(0x101010);
    for i in 0..4 {
        let d = Vec2::from_angle(i as f32 * FRAC_PI_2);
        c.line(CENTER + d * 5., CENTER + d * 165., dark, 1.3);
        c.line(CENTER + d * 165., CENTER + d * 239., dark, 5.);
        for k in 1..8 {
            let at = CENTER + d * (k as f32 * 20.);
            let span = d.perp() * if k % 2 == 1 { 5. } else { 3. };
            c.line(at - span, at + span, dark, 1.3);
        }
    }
    c.circle(CENTER, 2.1, color(0xf23c34));
    for (i, factor) in ZOOMS.iter().enumerate() {
        let x = 512. + i as f32 * 64.;
        let (bg, fg) = if i == index { (GOLD, INK) } else { (INK, SOFT) };
        c.plate([x - 27., 590., 54., 30.], bg, 7.);
        c.text(&format!("{factor}×"), vec2(x, 611.), 16, fg, true, Mid);
    }
}

pub fn incoming(c: &mut Canvas, g: &Training, ui: &Overlay) {
    let local = &g.players[0];
    if local.hp == 0 {
        return;
    }
    let Some(warning) = g.sim.warning(local) else {
        return;
    };
    let key = ui.response_key(warning.challenge).label();
    c.card([408., 418., 336., 52.], RED, SHADE, 8.);
    c.icon(
        warning.kind as usize,
        vec2(441., 444.),
        Vec2::splat(40.),
        false,
    );
    c.text("СНЕЖОК ЛЕТИТ В ВАС", vec2(469., 440.), 15, RED, true, Left);
    c.text(
        "Сбросить наведение",
        vec2(469., 459.),
        15,
        SNOW,
        false,
        Left,
    );
    c.plate([682., 425., 48., 38.], GOLD, 5.);
    c.text(&key, vec2(706., 452.), 23, INK, true, Mid);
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
    let p = &g.players[0];
    let aim = g.view.aim;
    if aim > 0.5 && p.guns.current() != Some(Gun::Polar) {
        c.circle(CENTER, 6., color(0xff4123).with_w(42. / 255.));
        c.circle(CENTER, 3., color(0x590d13).with_w(207. / 255.));
        c.circle(CENTER, 2.1, color(0xff3020));
        c.circle(CENTER, 0.85, color(0xffeaaa));
    }
    for i in 0..4 {
        let angle = i as f32 * FRAC_PI_2;
        if mark.is_none() && aim <= 0.5 {
            let d = Vec2::from_angle(angle);
            let start = CENTER + d * (5. + aim * 2.);
            c.line(start, CENTER + d * (12. - aim * 1.5), INK, 4. - aim);
            c.line(start, CENTER + d * (11. - aim), SNOW, 2. - aim);
        }
        if g.hit_left > 0. {
            let d = Vec2::from_angle(angle + FRAC_PI_4);
            let start = CENTER + d * (7. + g.hit_left * 24.);
            c.line(start, start + d * 8., INK, 5.);
            c.line(start, start + d * 8., GOLD, 3.);
        }
    }
    if let Some(gun) = p.guns.current()
        && p.guns.refill > 0.
    {
        let fraction = 1. - (p.guns.refill / gun.reload_time()).clamp(0., 1.) as f32;
        c.plate([859., 554., 269., 7.], INK, 2.);
        c.panel([861., 555., (265. * fraction).max(0.01), 5.], BLUE);
    }
    let hand = &p.hand;
    if p.guns.throwable() && hand.wind >= WIND_MIN {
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
    let p = g.viewer();
    let local = &g.players[0];
    let speed = vec2(p.velocity.x, p.velocity.z).length();
    if g.settings.fx && speed > 11. {
        for j in 0..28 {
            let v = Vec2::from_angle(TAU * j as f32 / 28.) * 629. * vec2(1., 0.55);
            c.line(CENTER + v, CENTER + v * 0.79, Tint::ONE.with_w(0.27), 2.);
        }
    }
    if p.hp > 0 {
        tags(c, g);
    }
    super::objectives::markers(c, g, ui);
    if local.hp > 0 {
        if p.guns.current() == Some(Gun::Polar) && g.view.aim > 0.96 {
            scope(c, g.view.scope_index);
        }
        feedback(c, g);
    }
    if let Some(s) = &g.rules.assault {
        if !g.wheel.open() {
            super::assault::notices(c, g, s);
        }
    } else {
        score(c, g);
        if g.rules.mode == Mode::Mega {
            super::mega::status(c, g);
        }
    }
    events(c, g);
    let key = ui.key_name(Action::Heal as usize);
    health(c, p, (local.hp > 0).then_some(key.as_str()));
    if local.hp > 0 {
        slots(c, g);
        if let Some(item) = g.aimed_drop() {
            let gun = item.gun.title();
            let action = match local.guns.at(item.gun.slot()) {
                Some(previous) => format!("Заменить {} на {gun}", previous.title()),
                None => format!("Подобрать {gun}"),
            };
            let key = ui.key_name(Action::Use as usize);
            c.plate([354., 389., 444., 36.], SHADE, 7.);
            c.plate([365., 394., 38., 26.], GOLD, 4.);
            c.text(&key, vec2(384., 413.), 15, INK, true, Mid);
            c.text(&action, vec2(594., 413.), 16, SNOW, true, Mid);
        }
    }
    equipment(c, g);
    if g.arena.map == snowstrike::arena::Map::Park {
        c.plate([20., 18., 142., 24.], SHADE, 7.);
        c.text(
            &format!("{speed:.1} м/с"),
            vec2(91., 35.),
            14,
            SOFT,
            false,
            Mid,
        );
    }
    if local.hp > 0 {
        sight(c, g);
        transit(c, g, ui);
    } else {
        spectating(c, g);
    }
    if g.rules.preparation > 0. && g.rules.mode != Mode::Assault {
        super::objectives::banner(
            c,
            "Подготовка",
            GOLD,
            Some(g.rules.preparation.ceil() as u32),
        );
    }
}

fn score(c: &mut Canvas, g: &Training) {
    c.plate([477., 15., 198., 36.], SHADE, 7.);
    c.plate([477., 15., 47., 36.], RED, 7.);
    c.plate([628., 15., 47., 36.], BLUE, 7.);
    c.text(
        &g.scores[0].to_string(),
        vec2(500., 41.),
        21,
        INK,
        true,
        Mid,
    );
    c.text(
        &g.scores[1].to_string(),
        vec2(652., 41.),
        21,
        INK,
        true,
        Mid,
    );
    let seconds = g.time.ceil() as u32;
    c.text(
        &format!("{:02}:{:02}", seconds / 60, seconds % 60),
        vec2(576., 40.),
        19,
        SNOW,
        true,
        Mid,
    );
}

fn transit(c: &mut Canvas, g: &Training, ui: &Overlay) {
    let p = g.viewer();
    if g.motion.transit.highlight.is_some() {
        let key = ui.key_name(Action::Use as usize);
        let width = (c.width(&key, 16, false) + 14.).max(28.);
        c.panel([576. - width * 0.5, 350., width, 26.], Tint::ONE);
        c.panel([578. - width * 0.5, 352., width - 4., 22.], INK);
        c.text(&key, vec2(576., 369.), 16, Tint::ONE, true, Mid);
    } else if g.motion.transit.ride.is_none() && g.arena.transit.near_line(p.position).is_some() {
        let key = ui.key_name(Action::Assist as usize);
        let width = c.width(&key, 14, true) + 16.;
        c.plate([1025. - width, 489., width, 25.], SNOW, 4.);
        c.text(&key, vec2(1025. - width * 0.5, 506.4), 14, INK, true, Mid);
        c.text("Зиплайн", vec2(1112., 508.), 16, SNOW, false, Right);
    }
}

fn spectating(c: &mut Canvas, g: &Training) {
    let p = g.viewer();
    let local = &g.players[0];
    let waiting = match g.rules.mode {
        Mode::Assault
            if local.team == 0 && g.rules.assault.as_ref().is_some_and(|s| s.lives == 0) =>
        {
            "Резерв исчерпан".to_owned()
        }
        Mode::Freeze => "Заморозка".to_owned(),
        Mode::League => "До нового раунда".to_owned(),
        Mode::Mega if local.wait <= 0. => "Вы выбыли".to_owned(),
        _ => format!("Возврат через {} с", local.wait.ceil() as u32),
    };
    if g.focus() == 0 {
        c.plate([457., 499., 238., 32.], SHADE, 7.);
        c.text(&waiting, vec2(576., 521.), 16, SNOW, false, Mid);
    } else {
        c.plate([328., 552., 496., 68.], SHADE, 7.);
        c.text("Наблюдение", vec2(349., 577.), 15, SOFT, false, Left);
        c.text(&p.nick, vec2(469., 577.), 17, GOLD, true, Left);
        c.text(&waiting, vec2(349., 605.), 15, SNOW, false, Left);
        if g.players
            .iter()
            .any(|o| o.id != p.id && o.hp > 0 && o.team == local.team)
        {
            for x in [604., 659.] {
                c.plate([x, 587., 50., 24.], SNOW, 4.);
                c.text(
                    if x == 604. { "ЛКМ" } else { "ПКМ" },
                    vec2(x + 25., 605.),
                    14,
                    INK,
                    true,
                    Mid,
                );
            }
            c.text("Сменить", vec2(717., 605.), 15, SNOW, false, Left);
        }
    }
}

pub fn wheel(c: &mut Canvas, g: &Training) {
    let p = &g.players[0];
    let kinds = g.wheel_kinds();
    let choice = g.wheel.choice(&kinds, p);
    wheel_ring(c, CENTER, 173., &kinds, choice, Some(p));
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

/// The equipment editor and HUD share sector boundaries and icon positions.
pub(super) fn wheel_ring(
    c: &mut Canvas,
    center: Vec2,
    radius: f32,
    kinds: &[Kind],
    choice: Option<Kind>,
    player: Option<&Player>,
) {
    let count = kinds.len();
    let step = TAU / count as f32;
    let gap = if count == 1 { 0. } else { 0.018 };
    let points = 120_usize.div_ceil(count);
    for (i, &kind) in kinds.iter().enumerate() {
        let angle = Wheel::angle(i, count);
        let selected = choice == Some(kind);
        let empty = player.is_some_and(|p| !p.hand.available(kind));
        let outer = radius + if selected { 4. } else { 0. };
        let inner = radius * 0.48;
        let range = [angle - step * 0.5 + gap, angle + step * 0.5 - gap];
        let fill = if player.is_none() {
            color(if selected { 0x4e4e4e } else { 0x606060 })
        } else {
            color(if empty { 0x272727 } else { 0x4e4e4e }).with_w(if selected {
                0.85
            } else {
                0.533
            })
        };
        c.arc(
            center,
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
            center,
            outer - 2.,
            range,
            points,
            border,
            if selected { 4. } else { 2. },
        );
        c.arc(
            center,
            inner + 1.,
            range,
            points,
            Tint::ONE.with_w(1. / 3.),
            2.,
        );
        let pos = center + Vec2::from_angle(angle) * radius * 0.735;
        let Some(p) = player else {
            c.icon(kind as usize, pos, Vec2::splat(37.), false);
            continue;
        };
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
}
