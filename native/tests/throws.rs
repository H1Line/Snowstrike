use std::f32::consts::FRAC_PI_2;

use glam::{Vec3, vec3};
use snowstrike::{
    DT,
    arena::{Arena, Block, Surface},
    player::{Player, Trigger, WIND_MAX},
    throws::{Ball, Ballistics, Collider, Contact, Flight, Kind, Shot},
};

fn player(id: i32, pos: Vec3) -> Player {
    let mut p = Player::new(id, (id - 1) as u8, pos, 0.);
    p.shield = 0.;
    p
}

fn assert_close(actual: Vec3, expected: Vec3, label: &str) {
    assert!(
        actual.distance(expected) < 0.001,
        "{label}: {actual:?} != {expected:?}"
    );
}

// Recorded from Tests/throws.gd at be548ce. Columns contain the actual impact and
// the pre-launch preview, which intentionally does not lead a moving target.
#[test]
fn moving_lane_matches_all_reference_contacts() {
    let arena = Arena::training();
    let mut frames = Vec::new();
    let mut count = 0;
    let mut max_error = 0_f32;
    for row in include_str!("fixtures/throws.csv").lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let number = |i: usize| fields[i].parse::<f64>().unwrap();
        let point = |i: usize| vec3(number(i) as f32, number(i + 1) as f32, number(i + 2) as f32);
        let speed = number(0);
        let gravity = number(1);
        let mut a = player(1, vec3(-8., 0.055, 0.));
        a.yaw = (-std::f64::consts::FRAC_PI_2 - (number(3) * 0.9 / speed).atan()) as f32;
        let mut b = player(2, a.position + Vec3::X * number(2) as f32);
        let mut ball = Ball::with_ballistics(
            &a,
            Ballistics {
                speed: speed as f32,
                gravity,
            },
        );
        let guide = ball.preview(&arena, std::slice::from_ref(&b));
        assert_close(guide.point, point(10), row);
        assert_close(guide.normal, point(13), row);
        max_error = max_error.max(guide.point.distance(point(10)));
        for tick in 1..=100 {
            b.position.z = (f64::from(b.position.z) + number(3) * DT) as f32;
            b.record_pose();
            let flight = ball.step(&arena, std::slice::from_ref(&b));
            if let Flight::Impact(hit) = flight {
                assert_eq!(tick, number(4) as u32, "{row}");
                let expected = match fields[6] {
                    "glass" => Collider::Terrain(Surface::Ice),
                    "snow" => Collider::Terrain(Surface::Snow),
                    "hit" => Collider::Player {
                        id: 2,
                        head: fields[5] == "1",
                    },
                    other => panic!("unknown surface {other}"),
                };
                assert_eq!(hit.collider, expected, "{row}");
                assert_close(hit.point, point(7), row);
                max_error = max_error.max(hit.point.distance(point(7)));
                if speed == 190. {
                    frames.push(tick);
                }
                count += 1;
                break;
            }
        }
    }
    assert_eq!(count, 48);
    assert_eq!(frames, [3, 3, 5, 5, 7, 7, 9, 9]);
    println!("48 contacts and forecasts, maximum position error {max_error:.8} m");
}

#[test]
fn charge_uses_release_pose_and_cancels_without_firing() {
    let mut p = player(1, Vec3::ZERO);
    for ticks in [1, 6, 27, 48, 90] {
        p.hand.cooldown = 0.;
        p.yaw = 0.;
        for _ in 0..ticks {
            assert!(p.throw_tick(Trigger::Held).is_none());
        }
        assert_eq!(p.hand.wind, ticks.min(WIND_MAX));
        p.yaw = FRAC_PI_2;
        p.velocity = vec3(0., 10., 8.);
        let ball = p.throw_tick(Trigger::Up).unwrap();
        assert_eq!(
            ball.power,
            match ticks {
                1 | 6 => 18,
                27 => 27,
                _ => 36,
            }
        );
        assert_close(ball.velocity, vec3(-190., 0., 1.6), "release pose");
        assert_eq!(p.hand.wind, 0);
        assert!(p.throw_tick(Trigger::Tap).is_none());
    }
    p.hand.cooldown = 0.;
    p.throw_tick(Trigger::Held);
    assert!(p.throw_tick(Trigger::Cancel).is_none());
    assert!(p.throw_tick(Trigger::Up).is_none());
    assert_eq!(p.hand.shots, 5);
}

#[test]
fn tap_cadence_ammo_and_shield() {
    let mut p = Player::new(1, 0, Vec3::ZERO, 0.);
    p.hand.bag[1] = 1;
    p.equip(false, Some(Kind::Ice));
    let ball = p.throw_tick(Trigger::Tap).unwrap();
    assert_eq!(ball.shot.kind.damage(ball.power, 100), 22);
    assert_eq!(p.shield, 0.);
    assert_eq!(p.hand.bag[1], 0);
    assert!((p.hand.cooldown - 0.37).abs() < 1e-8);
    for _ in 0..22 {
        p.equip(false, None);
        assert!(p.throw_tick(Trigger::Tap).is_none());
    }
    p.equip(false, None);
    assert_eq!(p.throw_tick(Trigger::Tap).unwrap().shot.kind, Kind::Snow);
}

#[test]
fn crossing_capsule_grazing_and_respawn() {
    let mut b = player(2, vec3(-0.5, 20., -0.5));
    let arena = Arena::default();
    let shot = Shot {
        owner: 1,
        team: 0,
        kind: Kind::Snow,
    };
    let check = |b: &Player, age| {
        let origin = vec3(0., 21., 0.);
        shot.contact(
            &arena,
            std::slice::from_ref(b),
            origin,
            origin - Vec3::Z,
            age,
        )
    };
    b.record_pose();
    b.position.x = 0.5;
    b.record_pose();
    assert!(check(&b, Some(0)).is_some());
    assert!(check(&b, None).is_none());
    b.position.x = 0.43;
    assert!(check(&b, None).is_some());
    b.respawn(vec3(4., 20., -0.5), 0.);
    assert!(check(&b, Some(1)).is_none());
}

#[test]
fn rewind_caps_and_only_catches_up_once() {
    let arena = Arena::default();
    let mut p = player(1, Vec3::ZERO);
    p.ping_ms = 400;
    let mut ball = p.throw_tick(Trigger::Tap).unwrap();
    assert_eq!(ball.rewind, 5);
    for n in [6., 7.] {
        assert_eq!(ball.step(&arena, &[]), Flight::Flying);
        assert!((ball.position.z + 190. * n / 60.).abs() < 0.0001);
    }
    p.view_age = 18;
    let mut ball = Ball::from_hand(&p);
    assert_eq!(ball.rewind, 9);
    let mut b = player(2, vec3(0., 0., -1.7));
    for _ in 0..10 {
        b.record_pose();
        b.position.x += 0.15;
    }
    assert_eq!(
        ball.preview(&arena, std::slice::from_ref(&b)).normal,
        Vec3::ZERO
    );
    assert!(matches!(
        ball.step(&arena, &[b]),
        Flight::Impact(Contact {
            collider: Collider::Player { id: 2, .. },
            ..
        })
    ));
}

#[test]
fn soft_cover_filters_preview_and_live_shots_identically() {
    let mut arena = Arena::default();
    for z in [-2., -2.6] {
        arena.blocks.push(Block::solid(
            vec3(0., 1., z),
            vec3(3., 2., 0.3),
            Surface::Soft,
        ));
    }
    let mut a = player(1, Vec3::ZERO);
    let b = player(2, vec3(0., 0., -4.));
    for kind in [Kind::Snow, Kind::Ice, Kind::Smoke] {
        a.hand.kind = kind;
        let mut ball = Ball::from_hand(&a);
        let guide = ball.preview(&arena, std::slice::from_ref(&b));
        assert_eq!(a.hand.shots, 0);
        let expected = if kind == Kind::Ice {
            Collider::Player { id: 2, head: true }
        } else {
            Collider::Terrain(Surface::Soft)
        };
        let hit = (0..10)
            .find_map(|_| match ball.step(&arena, std::slice::from_ref(&b)) {
                Flight::Impact(c) => Some(c),
                _ => None,
            })
            .unwrap();
        assert_eq!(hit.collider, expected);
        assert_close(hit.point, guide.point, "first contact");
    }
}

#[test]
fn sight_skips_allies_except_for_friendly_kinds_and_omits_sky_marker() {
    // Tests/physics.gd uses a flat 80 m floor, away from the training stairs.
    let mut arena = Arena::default();
    arena.blocks.push(Block::solid(
        vec3(0., -1., 0.),
        vec3(80., 2., 80.),
        Surface::Snow,
    ));
    let mut p = player(1, vec3(-20., 0.02, -2.8));
    let mut mate = player(2, vec3(-20., 0.02, -4.));
    mate.team = 0;
    p.pitch = -0.11;
    let floor = Ball::from_hand(&p).preview(&arena, std::slice::from_ref(&mate));
    assert!(floor.point.z < -5. && floor.point.y.abs() < 0.001);
    p.hand.kind = Kind::Healing;
    let ally = Ball::from_hand(&p).preview(&arena, &[p.clone(), mate]);
    assert!(ally.point.z > -4. && ally.point.z < -3.);
    p.pitch = 1.2;
    assert_eq!(Ball::from_hand(&p).preview(&arena, &[]).normal, Vec3::ZERO);
}
