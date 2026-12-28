use glam::{Vec2, Vec3, vec3};
use snowstrike::{
    arena::{Arena, Block, Surface},
    movement::{
        Motion, Movement,
        transit::{Cable, Pad, Stage},
    },
    player::Player,
    training::{Input, Training},
};
use std::f32::consts::FRAC_PI_4;

// The first cable and jump pad in the residential yard, with both roofs.
fn yard() -> Arena {
    let mut map = Arena::default();
    let ends = [vec3(-134., 3.45, 19.), vec3(-104., 3.45, 49.)];
    for at in ends {
        map.blocks.push(Block::solid(
            at - Vec3::Y * 1.04,
            vec3(9., 2., 9.),
            Surface::Snow,
        ));
    }
    map.blocks.push(Block::solid(
        vec3(-119., -1., 34.),
        vec3(90., 2., 90.),
        Surface::Snow,
    ));
    map.transit.lines.push(Cable {
        section: 0,
        ends,
        wire: ends.map(|v| v + Vec3::Y * 4.45),
        speed: 22.,
    });
    map.transit.pads.push(Pad {
        section: 0,
        origin: vec3(-132., 0.04, 44.),
        landing: Some(vec3(-133., 3.41, 19.)),
    });
    map
}

fn face(p: &mut Player, at: Vec3) {
    let aim = (at - p.eye()).normalize();
    p.yaw = (-aim.x).atan2(-aim.z);
    p.pitch = aim.y.asin();
}

#[test]
fn post_boarding_matches_the_first_district_ride_and_needs_release() {
    let map = yard();
    let ends = map.transit.lines[0].ends;
    for start in 0..2 {
        let mut p = Player::new(1, 0, ends[start] + Vec3::Y * 0.08, 0.);
        let mut m = Motion::default();
        for _ in 0..9 {
            m.tick(&mut p, &map, Movement::default());
        }
        let board = Movement {
            board: true,
            ..Default::default()
        };
        for tick in 1..=205 {
            m.tick(&mut p, &map, board);
            if tick < 133 {
                let ride = m.transit.ride.unwrap();
                assert_eq!(ride.target, 1 - start);
                assert_eq!(
                    ride.stage,
                    match tick {
                        1..=9 => Stage::Board,
                        10..=124 => Stage::Cross,
                        _ => Stage::Lower,
                    }
                );
            } else {
                assert!(
                    m.transit.ride.is_none(),
                    "unwanted return ride on tick {tick}"
                );
            }
            if start == 0 {
                let at = match tick {
                    1 => vec3(-134., 3.77756, 19.),
                    40 => vec3(-125.9625, 6.7, 27.03747),
                    125 => vec3(-104.1624, 6.33457, 48.83761),
                    133 => vec3(-104.0132, 3.77020, 48.98679),
                    _ => continue,
                };
                assert!(p.position.distance(at) < 0.002, "{tick} {:?}", p.position);
            }
        }
        assert!(m.grounded && p.position.distance(ends[1 - start]) < 0.05);
        m.tick(&mut p, &map, Movement::default());
        m.tick(&mut p, &map, board);
        assert_eq!(m.transit.ride.unwrap().target, start);
    }
}

#[test]
fn midspan_mount_uses_eye_projection_and_facing_in_both_directions() {
    let map = yard();
    let line = map.transit.lines[0];
    let middle = line.wire[0].lerp(line.wire[1], 0.5);
    for end in 0..2 {
        let mut p = Player::new(1, 0, middle - Vec3::Y * 4., 0.);
        let mut m = Motion::default();
        face(&mut p, middle.lerp(line.wire[end], 0.22));
        m.tick(
            &mut p,
            &map,
            Movement {
                grab_pressed: true,
                jump: true,
                ..Default::default()
            },
        );
        let ride = m.transit.ride.unwrap();
        assert_eq!(ride.target, end);
        assert!((ride.fraction - 0.5).abs() < 0.0001);
        for _ in 0..150 {
            m.tick(&mut p, &map, Movement::default());
        }
        assert!(m.grounded && p.position.distance(line.ends[end]) < 0.1);
        assert!(m.transit.ride.is_none());
    }
}

#[test]
fn only_an_accessible_visible_wire_in_range_can_be_grabbed() {
    let mut map = yard();
    let line = map.transit.lines[0];
    let middle = line.wire[0].lerp(line.wire[1], 0.5);
    let sight = vec3(0., 1., -1.).normalize();
    let mut p = Player::new(1, 0, middle - sight * 15. - Vec3::Y * 1.57, 0.);
    p.pitch = FRAC_PI_4;
    let m = Motion::default();
    assert!(m.transit.aimed(&p, &map, true).is_none());
    p.position = middle - sight * 5. - Vec3::Y * 1.57;
    map.transit.section = 1;
    assert!(m.transit.aimed(&p, &map, false).is_none());
    map.transit.previous = Some(0);
    assert!(m.transit.aimed(&p, &map, false).is_some());
    map.blocks.push(Block::solid(
        middle - sight * 2.,
        vec3(4., 0.2, 3.),
        Surface::Snow,
    ));
    assert!(m.transit.aimed(&p, &map, true).is_none());
}

#[test]
fn early_tap_grabs_on_crossing_and_jump_exits_with_momentum() {
    let mut g = Training::new(&[], false);
    g.arena = yard();
    let line = g.arena.transit.lines[0];
    g.players[0].position = line.ends[0] + vec3(2.95, 0.1, -0.7);
    g.players[0].pitch = -0.6;
    let tap = Input {
        movement: Movement {
            grab_pressed: true,
            ..Default::default()
        },
        ..Default::default()
    };
    g.step(tap);
    g.step(Input::default());
    assert!(g.motion.transit.ride.is_none());
    face(&mut g.players[0], line.wire[0].lerp(line.wire[1], 0.13));
    g.update_view(1. / 60.);
    assert_eq!(g.motion.transit.highlight, Some(0));
    g.step(Input::default());
    assert_eq!(g.motion.transit.ride.unwrap().index, 0);
    assert!(g.motion.transit.highlight.is_none());
    for _ in 0..24 {
        g.step(Input::default());
    }
    g.step(Input {
        movement: Movement {
            jump_pressed: true,
            ..Default::default()
        },
        ..Default::default()
    });
    assert!(g.motion.transit.ride.is_none());
    assert!((g.players[0].velocity.y - 8.116667).abs() < 0.0001);
    assert!((g.players[0].velocity.with_y(0.).length() - 8.8).abs() < 0.001);
    for _ in 0..10 {
        g.step(tap);
        assert!(g.motion.transit.ride.is_none());
    }
}

#[test]
fn launch_matches_the_district_trajectory_and_ignores_air_steering_until_landing() {
    let map = yard();
    let pad = map.transit.pads[0];
    // Recorded after settling on the floor, just before the pad triggers.
    let mut p = Player::new(1, 0, pad.origin.with_y(0.000469), 0.);
    let mut m = Motion::default();
    m.grounded = true;
    for tick in 2..=100 {
        m.tick(
            &mut p,
            &map,
            Movement {
                run: true,
                wish: Vec2::X,
                ..Default::default()
            },
        );
        if m.grounded {
            assert!(p.position.distance(pad.landing.unwrap()) < 0.35);
            assert_eq!(m.transit.flight, 0);
            assert_eq!(m.landing_speed, 0.);
            return;
        }
        let at = match tick {
            5 => vec3(-132.0488, 1.16368, 42.78025),
            20 => vec3(-132.2317, 4.61446, 38.20708),
            40 => vec3(-132.4755, 6.97939, 32.10952),
            80 => vec3(-132.9632, 4.04258, 19.91439),
            _ => continue,
        };
        assert_eq!(m.transit.flight, 101 - tick);
        assert!(p.position.distance(at) < 0.002, "{tick} {:?}", p.position);
    }
    panic!("missed the roof");
}

#[test]
fn dash_cancels_the_pad_trajectory_but_not_a_glider() {
    let mut map = yard();
    for glider in [false, true] {
        let pad = &mut map.transit.pads[0];
        if glider {
            pad.landing = None;
        }
        let mut p = Player::new(1, 0, pad.origin.with_y(0.), 0.);
        let mut m = Motion::default();
        m.tick(&mut p, &map, Movement::default());
        m.tick(&mut p, &map, Movement::default());
        assert_eq!(m.transit.gliding, glider);
        m.tick(
            &mut p,
            &map,
            Movement {
                dash_pressed: true,
                ..Default::default()
            },
        );
        assert_eq!(m.transit.flight, 0);
        assert_eq!(m.dash_ticks, if glider { 0 } else { 12 });
        if glider {
            for _ in 0..140 {
                m.tick(&mut p, &map, Movement::default());
            }
            assert_eq!(p.velocity.y, -2.);
            for _ in 0..30 {
                m.tick(
                    &mut p,
                    &map,
                    Movement {
                        duck: true,
                        ..Default::default()
                    },
                );
            }
            assert_eq!(p.velocity.y, -11.);
            for _ in 0..280 {
                m.tick(
                    &mut p,
                    &map,
                    Movement {
                        duck: true,
                        ..Default::default()
                    },
                );
            }
            assert!(!m.transit.gliding && m.grounded);
            assert_eq!(m.landing_speed, 0.);
        }
    }
}
