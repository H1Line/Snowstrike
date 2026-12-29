//! World-space markers and inter-round countdown from UI/interface.gd.
use super::{
    BLUE, GOLD, INK, RED, SHADE, SNOW,
    canvas::{Align::Mid, Canvas, Tint},
};
use crate::interface::{Action, Overlay};
use glam::{Vec2, Vec3, vec2};
use snowstrike::{
    training::{Mode, Training},
    view::smooth,
};

pub(super) fn tag(c: &mut Canvas, at: Option<Vec2>, title: &str, tint: Tint, key: Option<&str>) {
    let Some(at) = at else { return };
    if !(20. ..=1132.).contains(&at.x) || !(64. ..=550.).contains(&at.y) {
        return;
    }
    let hint = key.map_or(0., |text| c.width(text, 13, true) + 14.);
    let w = c.width(title, 14, false) + 14. + hint;
    c.plate([at.x - w * 0.5 - 3., at.y - 15., w + 6., 21.], SHADE, 4.);
    c.text(title, at + vec2(-hint * 0.5, 1.), 14, tint, false, Mid);
    if let Some(key) = key {
        let x = at.x + w * 0.5 - hint;
        c.plate([x, at.y - 14., hint, 19.], tint, 4.);
        c.text(key, vec2(x + hint * 0.5, at.y + 0.05), 13, INK, true, Mid);
    }
}

pub(super) fn markers(c: &mut Canvas, g: &Training, ui: &Overlay) {
    let rules = &g.rules;
    let cam = g.view.camera;
    let viewer = g.viewer();
    match rules.mode {
        Mode::Capture => {
            if rules.flags.contains(&Some(viewer.id)) {
                c.plate([34., 481., 147., 24.], SHADE, 7.);
                c.text(
                    "СНЕГОВИК",
                    vec2(46., 499.),
                    15,
                    GOLD,
                    true,
                    super::canvas::Align::Left,
                );
            }
            for (i, team) in [RED, BLUE].into_iter().enumerate() {
                let position = rules
                    .carrier(i, &g.players)
                    .map_or(rules.bases[i] + Vec3::Y * 2.3, |p| p.eye() + Vec3::Y * 1.16);
                tag(c, cam.screen(position), "СНЕГОВИК", team, None);
            }
        }
        Mode::Freeze => {
            let key = ui.key_name(Action::Assist as usize);
            for p in &g.players {
                if p.id == viewer.id || p.team != viewer.team || p.hp > 0 {
                    continue;
                }
                let pct = format!("{}%", (p.rescue * 66.) as u32);
                tag(
                    c,
                    cam.screen(p.position + Vec3::Y * 2.26),
                    &pct,
                    [RED, BLUE][p.team as usize],
                    Some(&key),
                );
            }
        }
        Mode::League if rules.preparation <= 0. => {
            tag(c, cam.screen(Vec3::Y * 2.), "ЦЕНТР", GOLD, None);
            c.panel([479., 68., 192., 9.], INK);
            let tint = if rules.zone > 0. { RED } else { BLUE };
            c.panel([479., 68., 192. * rules.zone.abs() as f32, 9.], tint);
        }
        _ => {}
    }
}

pub(super) fn banner(c: &mut Canvas, title: &str, color: Tint, seconds: Option<u32>) {
    let fill = INK.with_w(0.89);
    let edge = INK.with_w(0.24);
    let a = vec2(576., 225.);
    let down = Vec2::Y * 49.;
    for x in [0., 1152.] {
        let b = vec2(x, a.y);
        c.gradient([a, b, b + down, a + down], [fill, edge, edge, fill]);
    }
    let tint = color.lerp(SNOW, 0.32);
    let Some(seconds) = seconds else {
        c.text(title, vec2(576., 259.), 26, tint, true, Mid);
        return;
    };
    let timer = format!("{seconds} с");
    let w = c.width(&timer, 18, true) + 24.;
    let right = 576. + (c.width(title, 26, true) + w + 16.) * 0.5;
    c.plate([right - w, 234., w, 32.], tint, 6.);
    c.text(&timer, vec2(right - w * 0.5, 256.), 18, INK, true, Mid);
    c.text(
        title,
        vec2(576. - (w + 16.) * 0.5, 259.),
        26,
        tint,
        true,
        Mid,
    );
}

// UI/match_events.gd gives a major notice a separate animated lane.
pub(super) fn notice(c: &mut Canvas, title: &str, tint: Tint, age: f32, offset: f32, fx: bool) {
    let enter = 1. - (1. - (age / 0.16).min(1.)).powi(3);
    let exit = 1. - smooth(0., 0.21, 1.98 - age);
    let alpha = enter * (1. - exit);
    if alpha <= 0. {
        return;
    }
    let half = 576. * enter * (1. - smooth(0.16, 0.88, exit));
    let fill = INK.with_w(0.89 * alpha);
    let edge = INK.with_w(0.24 * alpha);
    let top = (167. - offset).round();
    let a = vec2(576., top + 24. * exit);
    let down = Vec2::Y * 49. * (1. - exit);
    for side in [-1., 1.] {
        let b = a + Vec2::X * (half * side);
        if half > 1. {
            c.gradient([a, b, b + down, a + down], [fill, edge, edge, fill]);
        }
        if !fx {
            continue;
        }
        if age < 0.17 {
            let trail = a.lerp(b, 0.6);
            let clear = tint.with_w(0.);
            let flash = SNOW.with_w(1. - age / 0.17);
            c.gradient(
                [trail, b, b + down, trail + down],
                [clear, flash, flash, clear],
            );
        }
        if exit > 0. {
            for i in 0..23 {
                let x = 576. + side * (i as f32 * 10. + (65. + (i % 5) as f32 * 37.) * exit);
                let y = top + 23. + (i as f32 * 18.).sin() * (11. + exit * 47.) - 13. * exit;
                let size = (2. + (i % 4) as f32) * (1. - exit);
                let color = if i % 3 == 0 { tint } else { SNOW };
                c.panel(
                    [x, y, size, size],
                    color.with_w((std::f32::consts::PI * exit).sin()),
                );
            }
        }
    }
    let zoom = 1. - 0.35 * (-age * 23.).exp() * (age * 34.).cos();
    let scale = vec2(1. + exit * 0.18, 1. - exit) * zoom;
    let pivot = vec2(576., top + 25. - 12. * exit);
    let tint = tint.lerp(SNOW, 0.32).with_w(alpha);
    c.scaled(pivot, scale, |c| {
        c.text(title, pivot + Vec2::Y * 9., 26, tint, true, Mid);
    });
}
