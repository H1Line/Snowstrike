use std::f32::consts::FRAC_PI_2;

use glam::{Vec3, vec2, vec3};
use snowstrike::{
    DT,
    arena::Arena,
    movement::Motion,
    player::{Player, Trigger},
    throws::{Ball, Guide},
    view::{ArcGuide, CENTER, Camera, Hands, View},
};

#[test]
fn overhand_matches_the_original_winter_rig_at_sixty_hz() {
    // From Player/view.gd and Player/hands.gd in an offline staging of a
    // 48-tick charge. Hand.R bind in wrist coordinates, before finger curl.
    let palm = vec3(-0.00076, -0.02128, 0.07094);
    let mut p = Player::new(1, 0, vec3(-8., 0.055, 0.), -FRAC_PI_2);
    let mut m = Motion::default();
    m.grounded = true;
    let mut view = View::new(&p);
    for tick in 1..=107 {
        p.equip(false, None);
        p.throw_tick(if (31..=78).contains(&tick) {
            Trigger::Held
        } else {
            Trigger::Up
        });
        view.update(&p, &m, DT as f32, 77., true, true);
        let hands = Hands::overhand(&p, &m, view.pose, view.sway, view.run, palm);
        assert_eq!(hands.visible, !(79..=100).contains(&tick), "tick {tick}");
        let (wrist, ball) = match tick {
            30 => (
                vec3(0.435569, -0.333468, -0.832006),
                vec3(0.343160, -0.224449, -0.768240),
            ),
            36 => (
                vec3(0.503954, -0.031425, -0.624199),
                vec3(0.399207, -0.035877, -0.734951),
            ),
            51 => (
                vec3(0.528737, 0.067764, -0.555256),
                vec3(0.457675, 0.090117, -0.687643),
            ),
            78 => (
                vec3(0.553461, 0.126466, -0.518262),
                vec3(0.483746, 0.162030, -0.648457),
            ),
            79 => (
                vec3(0.548947, 0.122738, -0.530389),
                vec3(0.480087, 0.155925, -0.661662),
            ),
            _ => continue,
        };
        let right = hands.right.w_axis.truncate();
        let held = hands.ball.w_axis.truncate();
        assert!(
            right.distance(wrist) < 0.0001,
            "tick {tick}: wrist {right:?}"
        );
        assert!(held.distance(ball) < 0.0001, "tick {tick}: ball {held:?}");
    }
}

#[test]
fn guide_begins_at_six_ticks_and_is_anchored_to_the_hit() {
    let arena = Arena::training();
    let p = Player::new(1, 0, vec3(-8., 0.055, 0.), -FRAC_PI_2);
    let other = Player::new(2, 1, vec3(6., 0.055, 0.), FRAC_PI_2);
    let guide = Ball::from_hand(&p).preview(&arena, &[other]);
    assert!(guide.point.distance(vec3(5.55897, 1.604404, 0.000001)) < 0.0001);
    let mut camera = View::new(&p).camera;
    camera.fov = 77.;
    assert!(ArcGuide::project(camera, guide, 5).is_none());
    let arc = ArcGuide::project(camera, guide, 6).unwrap();
    assert!((arc.alpha - 0.104).abs() < 0.00001);
    assert_eq!(arc.path[0], vec2(817., 562.));
    assert!((arc.mark().unwrap() - vec2(576., 324.62)).length() < 0.01);
    assert_eq!(arc.mark(), camera.screen(guide.point));
    assert_eq!(arc.marker.unwrap().len(), 12);
    assert_eq!(ArcGuide::project(camera, guide, 10).unwrap().alpha, 1.);
}

#[test]
fn sky_arc_has_no_marker_and_clipped_paths_are_hidden() {
    let camera = Camera {
        eye: Vec3::ZERO,
        orientation: glam::Quat::IDENTITY,
        fov: 77.,
    };
    let project = |point| {
        ArcGuide::project(
            camera,
            Guide {
                point,
                normal: Vec3::ZERO,
            },
            48,
        )
    };
    assert!(project(Vec3::Z).is_none());
    assert!(project(vec3(20., 0., -1.)).is_none());
    let sky = project(Vec3::NEG_Z * 30.).unwrap();
    assert!(sky.mark().is_none());
    assert_eq!(sky.path[40], CENTER);
}
