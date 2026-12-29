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
