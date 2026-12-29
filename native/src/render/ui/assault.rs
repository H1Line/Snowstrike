//! UI/assault_hud.gd in the original 1152 × 648 virtual pixels.
use super::{
    BLUE, INK, RED, SHADE, SNOW,
    canvas::{Align::Mid, Canvas, Tint, color},
    objectives::banner,
};
use glam::{Vec2, Vec3, vec2};
use snowstrike::{
    training::{
        Training,
        assault::{Assault, HOLD_SECONDS, Phase, Site, Status},
    },
    view::{CENTER, Camera, VIEW},
};
use std::f32::consts::{PI, TAU};

const GOLD: Tint = color(0xffd573);
const WIDTH: f32 = 156.;
const GAP: f32 = 12.;

pub(super) fn notices(c: &mut Canvas, g: &Training, assault: &Assault) {
    let district = g.arena.district.as_ref().unwrap();
    let local = &g.players[0];
    if local.hp > 0 && district.outside(local.position) {
        banner(c, "Вернитесь в зону боевых действий", RED, None);
        return;
    }
    let letter = char::from(b'A' + district.active);
    let time = Some(assault.remaining.ceil() as u32);
    match assault.phase {
        Phase::Preparation => banner(
            c,
            "Подготовка",
            GOLD,
            Some(g.rules.preparation.ceil() as u32),
        ),
        Phase::Advance => banner(c, &format!("Переход в сектор {letter}"), GOLD, time),
        Phase::Retreat => banner(c, &format!("Отступление в сектор {letter}"), GOLD, time),
        Phase::Counter => {
            let text = if local.team == 0 {
                "Удерживайте позиции"
            } else {
                "Захватывайте позиции"
            };
            banner(c, text, BLUE, time);
        }
        _ => {}
    }
}

fn meter(c: &mut Canvas, x: f32, code: &str, site: &Site, inside: bool, taking: usize) {
    let team = [RED, BLUE][taking];
    let held = [BLUE, RED][taking];
    let stripe = if site.controlled { team } else { held };
    let edge = if inside {
        SNOW
    } else {
        color(0x9a9a9a).with_w(176. / 255.)
    };
    let progress = site.progress.clamp(0., 1.);
    c.plate(
        [x - 2., 13., WIDTH + 4., 44.],
        color(0x111111).with_w(0.6),
        8.,
    );
    c.plate([x, 14., WIDTH, 40.], edge, 8.);
    c.plate([x + 1., 15., WIDTH - 2., 38.], SHADE, 8.);
    c.plate([x + 3., 17., 45., 34.], stripe, 7.);
    c.text(code, vec2(x + 25., 41.), 19, INK, true, Mid);

    let left = x + 51.;
    c.text(
        &format!("{}%", (progress * 100.).floor() as u32),
        vec2(x + 120., 34.),
        16,
        SNOW,
        true,
        Mid,
    );
    c.panel([left, 39., 88., 7.], color(0x515151));
    if progress > 0. {
        let w = 88. * progress as f32;
        c.panel([left, 39., w, 7.], team);
        c.panel([left + (w - 2.).max(0.), 39., 2., 7.], SNOW);
    }
    for k in 1..4 {
        c.panel([left + 22. * k as f32, 39., 1., 7.], INK);
    }
    let at = vec2(left + 3., 27.);
    match site.status {
        Status::Done => c.symbol(&[at, at + vec2(5., 4.), at + vec2(13., -5.)], 3., team),
        Status::Contested => {
            for k in 0..3 {
                c.plate([left + k as f32 * 7., 22., 7., 10.], GOLD, 4.);
            }
        }
        Status::Taking | Status::Reversing => {
            let (dx, hue) = if site.status == Status::Taking {
                (3., team)
            } else {
                (-3., held)
            };
            for x in [4., 14.] {
                let p = at + Vec2::X * x;
                c.symbol(
                    &[p + vec2(-dx, -5.), p + vec2(dx, 0.), p + vec2(-dx, 5.)],
                    2.5,
                    hue,
                );
            }
        }
        Status::Idle => {
            let ring: [Vec2; 65] = std::array::from_fn(|i| {
                at + Vec2::X * 4. + Vec2::from_angle(TAU * (i % 64) as f32 / 64.) * 4.
            });
            c.symbol(&ring, 2., held);
        }
    }
    if inside {
        let tip = vec2(x + WIDTH * 0.5, 53.);
        c.triangle(
            [tip - Vec2::X * 8., tip + Vec2::X * 8., tip + Vec2::Y * 6.],
            SNOW,
        );
    }
}

fn reserves(c: &mut Canvas, lives: u8) {
    let hue = if lives > 5 { RED } else { GOLD };
    c.plate([489., 63., 174., 27.], color(0x111111).with_w(0.6), 6.);
    c.plate([490., 64., 172., 25.], color(0x9a9a9a), 6.);
    c.plate([491., 65., 170., 23.], SHADE, 6.);
    c.plate([618., 66., 41., 21.], hue, 5.);
    c.text(&lives.to_string(), vec2(638., 82.), 15, INK, true, Mid);
    c.text("Резерв атаки", vec2(568., 81.), 13, SNOW, false, Mid);
    let at = vec2(509., 76.);
    let arc: [Vec2; 18] =
        std::array::from_fn(|i| at + Vec2::from_angle(PI * (1.49 * i as f32 / 17. - 0.55)) * 6.);
    c.symbol(&arc, 2., hue);
    c.triangle([at - Vec2::X, at + vec2(-9., -1.), at + vec2(-6., 6.)], hue);
}

fn hold(c: &mut Canvas, s: &Assault, team: usize) {
    let title = if s.hold_paused() {
        "Удержание на паузе"
    } else if team == s.taking() {
        "Удержите позиции"
    } else {
        "Отбейте точку"
    };
    c.plate([437., 96., 278., 27.], SHADE, 6.);
    c.text(title, vec2(554., 114.), 14, SNOW, true, Mid);
    c.text(
        &format!("{} с", (HOLD_SECONDS - s.hold).ceil() as u32),
        vec2(680., 114.),
        15,
        GOLD,
        true,
        Mid,
    );
    let width = (270. * s.hold / HOLD_SECONDS).max(2.) as f32;
    c.plate([438., 120., width, 3.], GOLD, 1.);
}

// Return both the edge marker and the direction of its triangular tip.
// Keep the original marker order, avoiding the crosshair, banners and one another.
fn marker(camera: Camera, target: Vec3, notice: bool, previous: Option<Vec2>) -> (Vec2, Vec2) {
    let projected = camera.project(target, 0.1).unwrap_or_else(|| {
        let eye = camera.orientation.inverse() * (target - camera.eye);
        vec2(if eye.x < 0. { -1. } else { VIEW.x + 1. }, CENTER.y)
    });
    let dir = if projected.x < 38. {
        Vec2::NEG_X
    } else if projected.x > VIEW.x - 38. {
        Vec2::X
    } else {
        Vec2::Y
    };
    let origin = projected
        .clamp(vec2(38., 136.), VIEW - vec2(38., 148.))
        .round();
    for offset in [0., -54., 54., -108., 108., -162., 162., -216., 216.] {
        let point = origin + Vec2::Y * offset;
        let delta = point - CENTER;
        if !(136. ..=500.).contains(&point.y)
            || delta.length() < 62.
            || (notice && delta.x.abs() < 244. && delta.y > -124. && delta.y < -40.)
            || previous.is_some_and(|p| (p - point).abs().cmplt(vec2(72., 51.)).all())
        {
            continue;
        }
        return (point, dir);
    }
    (origin, dir)
}

fn pointer(c: &mut Canvas, at: Vec2, dir: Vec2, code: &str, hue: Tint) {
    c.plate([at.x - 23., at.y - 14., 46., 28.], hue, 5.);
    c.plate([at.x - 21., at.y - 12., 42., 24.], SHADE, 4.);
    c.text(code, at + Vec2::Y * 6., 15, SNOW, true, Mid);
    let tip = at + dir * if dir.x != 0. { 32. } else { 22. };
    let base = tip - dir * 7.;
    c.triangle([tip, base + dir.perp() * 6., base - dir.perp() * 6.], hue);
}

pub(super) fn panel(c: &mut Canvas, g: &Training, s: &Assault) {
    let district = g.arena.district.as_ref().unwrap();
    let viewer = g.viewer();
    let local = &g.players[0];
    let outside = local.hp > 0 && district.outside(local.position);
    let notice = outside || s.phase != Phase::Normal;
    let letter = char::from(b'A' + district.active);
    let mut previous = None;
    for (i, site) in s.sites.iter().enumerate() {
        let zone = district.current().zones[i];
        let inside = viewer.hp > 0 && zone.contains(viewer.position);
        let x = CENTER.x - WIDTH - GAP * 0.5 + i as f32 * (WIDTH + GAP);
        let code = format!("{letter}{}", i + 1);
        meter(c, x, &code, site, inside, s.taking());
        if viewer.hp > 0 && !inside && !g.wheel.open() && g.view.aim < 0.9 {
            let target = zone.center + Vec3::Y * 5.;
            let (point, dir) = marker(g.view.camera, target, notice, previous);
            let hue = [RED, BLUE][s.owner(i)];
            pointer(c, point, dir, &code, hue);
            previous = Some(point);
        }
    }
    reserves(c, s.lives);
    if matches!(s.phase, Phase::Normal | Phase::Counter) && s.controls_sector() {
        hold(c, s, local.team as usize);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAMERA: Camera = Camera {
        eye: Vec3::ZERO,
        orientation: glam::Quat::IDENTITY,
        fov: 77.,
    };

    #[test]
    fn markers_clear_the_crosshair_the_banner_and_each_other() {
        let target = Vec3::NEG_Z * 5.;
        let first = marker(CAMERA, target, false, None);
        assert_eq!(first, (vec2(576., 216.), Vec2::Y));
        let other = marker(CAMERA, target, false, Some(first.0));
        assert_eq!(other, (vec2(576., 432.), Vec2::Y));
        assert_eq!(marker(CAMERA, target, true, None), other);
    }

    #[test]
    fn markers_stay_on_the_correct_edge_for_targets_behind_the_camera() {
        for depth in [-1., -0.05, 2.] {
            let point = Vec3::new(8., 0., depth);
            assert_eq!(
                marker(CAMERA, point, false, None),
                (vec2(1114., 324.), Vec2::X)
            );
            let left = point.with_x(-8.);
            assert_eq!(
                marker(CAMERA, left, false, None),
                (vec2(38., 324.), Vec2::NEG_X)
            );
        }
    }
}
