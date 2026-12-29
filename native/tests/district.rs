//! Offline checks against Maps/Neighbourhood.tscn and Tests/district.gd.
use glam::{Vec3, Vec3Swizzles, ivec2, vec3};
use snowstrike::{
    arena::{Arena, Map},
    bots::Grid,
    movement::{Motion, Movement},
    player::Player,
};
use std::f32::consts::TAU;

fn advance(map: &Arena, p: &mut Player, m: &mut Motion, input: Movement, count: usize) {
    for _ in 0..count {
        let prior = p.position;
        m.tick(p, map, input);
        map.district.as_ref().unwrap().restrict(p, m, prior);
    }
}

#[test]
fn authored_scene_has_every_shape_marker_and_passage() {
    let map = Arena::new(Map::District);
    let district = map.district.as_ref().unwrap();
    assert_eq!(map.blocks.len(), 1490);
    assert_eq!(map.pieces.len(), 1044);
    assert_eq!(map.lights.len(), 118);
    let ground: Vec<_> = map
        .lights
        .iter()
        .filter(|l| l.ground)
        .map(|l| l.position.xz().as_ivec2().to_array())
        .collect();
    assert_eq!(
        ground,
        [
            [31, 29],
            [49, 29],
            [61, 41],
            [56, 63],
            [70, 60],
            [58, 72],
            [56, 91],
            [165, 72],
        ]
    );
    assert_eq!(district.gates.len(), 9);
    assert_eq!(district.signs.len(), 39);
    assert_eq!(map.transit.lines.len(), 13);
    assert_eq!(map.transit.pads.len(), 31);
    assert_eq!(map.transit.lines[0].ends[0], vec3(-134., 3.45, 19.));
    for s in &district.sections {
        assert_eq!(s.zones.len(), 2);
        for z in &s.zones {
            for x in [-0.42, 0.42] {
                for d in [-0.42, 0.42] {
                    let p = z.center + z.size * vec3(x, 0., d);
                    assert!(z.contains(p) && z.contains(p + Vec3::Y * 9.));
                    assert!(s.bounds.contains(p));
                    assert_eq!(s.zones.iter().filter(|other| other.contains(p)).count(), 1);
                }
            }
        }
        for starts in &s.starts {
            assert_eq!(starts.len(), 5);
            for &(at, _) in starts {
                assert!(s.bounds.contains(at));
                let floor = map.ray(at + Vec3::Y, at - Vec3::Y, false).unwrap();
                assert!(floor.point.y <= at.y);
                assert!(!s.zones.iter().any(|zone| zone.contains(at)));
                assert!(map.ray(at, at + Vec3::Y * 1.8, false).is_none());
            }
        }
    }
}

#[test]
fn all_sectors_and_transitions_keep_the_original_walkable_counts_and_routes() {
    let mut map = Arena::new(Map::District);
    let mut grid = Grid::training(&map);
    let reference = [6025, 7556, 9282, 7658, 13596, 16853, 16955];
    for k in 0..7 {
        let current = k % 4;
        let old = (k >= 4).then_some(current + 1);
        map.activate(current, old, None);
        grid.refresh(&map);
        let district = map.district.as_ref().unwrap();
        let mut count = 0;
        for z in -90..=90 {
            for x in -160..=160 {
                count += usize::from(grid.clear(ivec2(x, z)));
            }
        }
        assert_eq!(count, reference[k as usize]);
        assert_eq!(
            district.gates.iter().filter(|g| g.open).count(),
            if old.is_some() { 3 } else { 0 }
        );
        let s = district.current();
        for z in &s.zones {
            let at = grid.nearest(z.center);
            assert!(z.contains(vec3(at.x as f32, 0., at.y as f32)));
            for team in &s.starts {
                for &(start, _) in team {
                    assert!(
                        !grid.path(start, z.center).is_empty(),
                        "{} from {start}",
                        z.title
                    );
                }
            }
            if let Some(other) = old {
                let from = district.sections[other as usize].starts[0][0].0;
                assert!(!grid.path(from, z.center).is_empty());
            }
        }
    }
}

#[test]
fn every_cable_can_be_ridden_both_ways_from_either_a_post_or_midspan() {
    let mut map = Arena::new(Map::District);
    for (i, cable) in map.transit.lines.clone().into_iter().enumerate() {
        map.activate(cable.section, None, None);
        for dest in 0..=1 {
            for grab in [false, true] {
                let mut m = Motion::default();
                let mut p = Player::new(1, 0, cable.ends[1 - dest] + Vec3::Y * 0.08, 0.);
                let input = Movement {
                    board: !grab,
                    ..Default::default()
                };
                if grab {
                    let middle = cable.wire[0].lerp(cable.wire[1], 0.5);
                    p.position = middle - Vec3::Y * 4.;
                    let look = (middle.lerp(cable.wire[dest], 0.22) - p.eye()).normalize();
                    p.yaw = (-look.x).atan2(-look.z);
                    p.pitch = look.y.asin();
                    advance(
                        &map,
                        &mut p,
                        &mut m,
                        Movement {
                            grab_pressed: true,
                            ..input
                        },
                        1,
                    );
                } else {
                    advance(&map, &mut p, &mut m, Movement::default(), 9);
                    advance(&map, &mut p, &mut m, input, 2);
                }
                let ride = m.transit.ride.unwrap_or_else(|| {
                    panic!("missed line {i} to {dest} grab {grab} at {}", p.position)
                });
                assert_eq!((ride.index, ride.target), (i, dest));
                if grab {
                    assert!((ride.fraction - 0.5).abs() < 0.02);
                }
                advance(&map, &mut p, &mut m, input, if grab { 150 } else { 203 });
                assert!(
                    m.transit.ride.is_none()
                        && m.grounded
                        && p.position.distance(cable.ends[dest]) < 0.65,
                    "line {i} to {dest} grab {grab} at {} wanted {}",
                    p.position,
                    cable.ends[dest]
                );
            }
        }
    }
}

#[test]
fn all_pads_land_at_the_authored_target_from_the_center_and_eight_offsets() {
    let mut map = Arena::new(Map::District);
    for (i, pad) in map.transit.pads.clone().into_iter().enumerate() {
        map.activate(pad.section, None, None);
        let goal = pad.landing.unwrap();
        for j in 0..9 {
            let offset = if j == 0 {
                Vec3::ZERO
            } else {
                Vec3::NEG_X.rotate_y(j as f32 * TAU / 8.) * 1.18
            };
            let mut p = Player::new(1, 0, pad.origin + Vec3::Y * 0.08 + offset, 0.);
            let mut m = Motion::default();
            let input = Movement {
                run: true,
                wish: -offset.xz().normalize_or_zero(),
                ..Default::default()
            };
            let mut launched = false;
            for _ in 0..175 {
                advance(&map, &mut p, &mut m, input, 1);
                launched |= m.transit.flight > 0;
                if launched && m.grounded {
                    break;
                }
            }
            // Pad003 grazes Cover1004 before landing. In the source game
            // three approaches finish more than 65 cm from its marker.
            let (expected, tolerance) = if i == 2 {
                let (x, z) = [
                    (-121.5176, 49.36714),
                    (-121.4772, 49.27636),
                    (-121.4825, 49.35662),
                    (-121.4986, 49.44763),
                    (-121.5288, 49.52542),
                    (-121.5542, 49.4848),
                    (-121.5339, 49.35375),
                    (-121.5137, 49.27394),
                    (-121.4636, 49.22905),
                ][j];
                (vec3(x, 3.41089, z), 0.015)
            } else {
                (goal, 0.65)
            };
            assert!(
                launched
                    && m.grounded
                    && p.position.distance(expected) < tolerance
                    && map.district.as_ref().unwrap().within(p.position),
                "pad {i} offset {j} at {} wanted {expected}, launched {launched}",
                p.position
            );
        }
    }
}

#[test]
fn closing_gates_let_stragglers_out_without_readmitting_them() {
    let mut map = Arena::new(Map::District);
    map.activate(1, None, Some(0));
    let layout = map.district.as_ref().unwrap();
    let gate = &layout.gates[0];
    let b = map.blocks[gate.block];
    assert!(gate.open && b.surface.is_none());
    let sill = b.center.with_y(0.);
    let mut m = Motion::default();
    let mut p = Player::new(1, 0, sill + Vec3::X * 0.2, 0.);
    assert!(layout.needs_exit(p.position, &map.blocks));
    let prior = p.position;
    p.position -= Vec3::X * 0.5;
    p.velocity = Vec3::NEG_X;
    layout.restrict(&mut p, &mut m, prior);
    assert_eq!(p.position, prior);
    assert_eq!(p.velocity, Vec3::ZERO);
    let safe = sill + Vec3::X * 2.;
    assert!(!layout.needs_exit(safe, &map.blocks));
    assert!(
        map.ray(safe + Vec3::Y, safe + Vec3::Y - Vec3::X * 4., false)
            .is_none()
    );
    map.activate(1, None, None);
    assert!(
        map.ray(safe + Vec3::Y, safe + Vec3::Y - Vec3::X * 4., false)
            .is_some()
    );
}
