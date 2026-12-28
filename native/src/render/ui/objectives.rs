//! World-space markers and inter-round countdown from UI/interface.gd.
use super::{
    BLUE, GOLD, INK, RED, SHADE, SNOW,
    canvas::{Align::Mid, Canvas, Tint},
};
use crate::interface::{Action, Overlay};
use glam::{Vec2, Vec3, vec2};
use snowstrike::training::{Mode, Training};

fn tag(c: &mut Canvas, at: Option<Vec2>, title: &str, tint: Tint, key: Option<&str>) {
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

pub(super) fn preparation(c: &mut Canvas, seconds: u32) {
    let fill = INK.with_w(0.89);
    let edge = INK.with_w(0.24);
    let a = vec2(576., 225.);
    let down = Vec2::Y * 49.;
    for x in [0., 1152.] {
        let b = vec2(x, a.y);
        c.gradient([a, b, b + down, a + down], [fill, edge, edge, fill]);
    }
    let tint = GOLD.lerp(SNOW, 0.32);
    let title = "Подготовка";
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
