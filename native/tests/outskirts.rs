//! Offline equivalents of Tests/mega.gd and the original Outskirts grid.
use glam::{Mat3, Vec3, ivec2, vec3};
use snowstrike::{
    arena::{
        Arena, Map, Part,
        outskirts::{Outskirts, Storm},
    },
    bots::Grid,
    movement::{Motion, Movement},
    player::Player,
};

#[test]
fn the_four_quarters_keep_the_original_layout_and_walkable_area() {
    let map = Arena::new(Map::Outskirts);
    assert_eq!(map.map.extents(), ivec2(209, 209));
    assert_eq!(map.pieces.len(), 2555);
    assert_eq!(map.blocks.len(), 3477);
    assert_eq!(map.lights.len(), 339);
    assert_eq!(map.lights.iter().filter(|l| l.ground).count(), 8);
    assert_eq!(Outskirts::hills().iter().filter(|h| !h.distant).count(), 22);
    assert_eq!(Outskirts::hills().iter().filter(|h| h.distant).count(), 32);
    let mut grid = Grid::training(&map);
    let mut opened = [0; 4];
    for z in -209..=209 {
        for x in -209..=209 {
            if grid.clear(ivec2(x, z)) {
                opened[usize::from(x >= 0) + 2 * usize::from(z >= 0)] += 1;
            }
        }
    }
    assert_eq!(opened, [38180, 36219, 39161, 36862]);
    assert!(!grid.clear(ivec2(0, 0)));
    assert!(!grid.clear(ivec2(0, 210)));
    for side in 0..4 {
        let angle = side as f32 * std::f32::consts::FRAC_PI_2;
        let start = vec3(2.5, 0.12, 191.).rotate_y(angle);
        let path = grid.path(start, vec3(6., 0., 6.));
        assert!(!path.is_empty() && path.iter().all(|&p| grid.clear(p)));
        // Each quarter has a different building on the same flat summit.
        let hill = |x| vec3(x, 0., 61.).rotate_y(angle);
        let roof = [8.085, 8.53, 11.52, 11.245][side];
        for (x, height) in [(25., roof), (22., 5.12), (35., 2.936658)] {
            assert!((Outskirts::surface(&map, hill(x)).y - height).abs() < 0.001);
        }
        let slope = map.ray(hill(35.).with_y(15.), hill(35.), false).unwrap();
        assert!(slope.normal.y > 0.85 && slope.normal.y < 0.99);
    }
}

#[test]
fn ground_pads_have_clear_approaches_including_decorative_meshes() {
    let map = Arena::new(Map::Outskirts);
    for piece in map.pieces.iter().filter(|p| p.part != Part::Boost) {
        let (lo, size) = piece.part.bounds().unwrap();
        let center = piece.pose.transform_point3(lo + size * 0.5);
        let half = Mat3::from_mat4(piece.pose).abs() * (size * 0.5);
        for pad in map.transit.pads.iter().filter(|p| p.origin.y <= 1.) {
            let delta = (center - pad.origin - Vec3::Y).abs();
            assert!(
                delta.cmpge(half + vec3(1.7, 1., 1.7)).any(),
                "{:?} at {center} blocks {:?}",
                piece.part,
                pad.origin
            );
        }
    }
}

#[test]
fn every_outskirts_cable_carries_the_player_in_both_directions() {
    let map = Arena::new(Map::Outskirts);
    assert_eq!(map.transit.lines.len(), 36);
    for (i, line) in map.transit.lines.iter().enumerate() {
        for j in 0..2 {
            let mut p = Player::new(1, 0, line.ends[j] + Vec3::Y * 0.08, 0.);
            let mut m = Motion::default();
            for frame in 0..280 {
                m.tick(
                    &mut p,
                    &map,
                    Movement {
                        board: frame >= 9,
                        ..Movement::default()
                    },
                );
            }
            assert!(
                m.grounded && p.position.distance(line.ends[1 - j]) < 0.7,
                "line {i} from {j} ended at {}, wanted {}",
                p.position,
                line.ends[1 - j]
            );
        }
    }
}

#[test]
fn jump_pads_land_at_the_markers_and_trampolines_launch_gliders() {
    let map = Arena::new(Map::Outskirts);
    assert_eq!(map.transit.pads.len(), 65);
    let mut gliders = 0;
    for (i, pad) in map.transit.pads.iter().enumerate() {
        let mut p = Player::new(1, 0, pad.origin + Vec3::Y * 0.08, 0.);
        let mut m = Motion::default();
        if let Some(target) = pad.landing {
            let mut launched = false;
            for _ in 0..245 {
                m.tick(&mut p, &map, Movement::default());
                launched |= m.transit.flight > 0;
                if launched && m.grounded {
                    break;
                }
            }
            assert!(
                launched && m.grounded && p.position.distance(target) < 0.7,
                "pad {i} at {} went to {} wanted {target}",
                pad.origin,
                p.position
            );
        } else {
            for _ in 0..125 {
                m.tick(&mut p, &map, Movement::default());
            }
            assert!(
                m.transit.gliding && p.position.y > 38.,
                "trampoline {i} at {} went to {}",
                pad.origin,
                p.position
            );
            gliders += 1;
        }
    }
    assert_eq!(gliders, 16);
}

#[test]
fn square_storm_stops_and_respawns_follow_each_lane_on_all_four_sides() {
    let map = Arena::new(Map::Outskirts);
    for (seconds, phase, radius, countdown, moving) in [
        (0., 0, 210., 100, false),
        (100., 1, 210., 30, true),
        (115., 1, 186., 15, true),
        (130., 1, 162., 80, false),
        (210., 2, 162., 30, true),
        (239., 2, 101.1, 1, true),
        (240., 2, 99., 60, false),
        (300., 3, 99., 30, true),
        (324., 3, 59., 6, true),
        (330., 3, 49., 45, false),
        (375., 4, 49., 30, true),
        (405., 4, 20., 0, false),
        (901., 4, 20., 0, false),
    ] {
        let storm = Storm::at(seconds);
        assert_eq!(
            (storm.phase, storm.countdown, storm.moving),
            (phase, countdown, moving)
        );
        assert!((storm.radius - radius).abs() < 1e-6);
        assert_eq!(storm.damage(), [0, 4, 8, 13, 20][phase]);
        assert_eq!(storm.outside(vec3(209., 0., 0.)), seconds > 100.);
        assert!(!storm.outside(vec3(19.99, 90., -19.99)));
        for side in 0..4 {
            let level = Outskirts {
                side,
                storm,
                ..Default::default()
            };
            for team in 0..2 {
                for rank in 0..10 {
                    for deaths in 0..=3 {
                        let (at, yaw) = level.spawn(&map, team, rank, deaths);
                        assert!(
                            !storm.outside(at) && at.y > 0. && yaw.is_finite(),
                            "{at} outside {radius}"
                        );
                        assert_eq!(
                            (at, yaw),
                            level.spawn(&map, team, (rank + 3 * usize::from(deaths)) % 10, 0)
                        );
                    }
                }
            }
        }
    }
    assert_eq!(
        Outskirts::restrict(vec3(-410., 150., 410.)),
        vec3(-209.6, 100., 209.6)
    );
}

#[test]
fn respawns_on_the_edge_of_rotated_ice_match_the_original_surface_rays() {
    let map = Arena::new(Map::Outskirts);
    for (time, side, team, y) in [
        (315., 3, 1, 0.12),
        (316., 0, 1, 0.145),
        (316., 2, 0, 0.145),
        (317., 1, 0, 0.12),
        (318., 1, 0, 0.12),
        (319., 1, 0, 0.145),
        (321., 3, 0, 0.12),
    ] {
        let level = Outskirts {
            side,
            storm: Storm::at(time),
            ..Default::default()
        };
        let (position, _) = level.spawn(&map, team, 7, 0);
        assert!(
            (position.y - y).abs() < 0.0001,
            "{side}/{team} at {time}: {position}"
        );
    }
}
