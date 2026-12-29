//! Offline geometry and navigation fixtures measured in Maps/arena.gd.
use glam::{IVec2, Vec3, ivec2, vec3};
use snowstrike::{
    arena::{Arena, Map, Surface},
    bots::Grid,
    movement::{Motion, Movement},
    player::Player,
    training::{Input, Mode, Practice, Training},
};

#[test]
fn blockers_and_routes_match_the_original_one_metre_grid() {
    // Compressed A* results from team zero's first spawn to the enemy snowman.
    // Keep the turning points, including ties on either side of obstacles.
    let turns: [&[(i32, i32)]; 4] = [
        &[
            (-29, -5),
            (-16, -5),
            (-15, -6),
            (18, -6),
            (19, -5),
            (21, -5),
            (22, -4),
            (25, -4),
            (28, -1),
            (29, -1),
            (30, 0),
            (31, 0),
        ],
        &[(-22, -5), (13, -5), (17, -1), (22, -1), (23, 0), (24, 0)],
        &[(-22, -4), (-21, -3), (-21, -1), (4, -1), (5, 0), (24, 0)],
        &[
            (-22, -5),
            (4, -5),
            (7, -2),
            (20, -2),
            (21, -1),
            (22, -1),
            (23, 0),
            (24, 0),
        ],
    ];
    for (i, map) in Map::STANDARD.into_iter().enumerate() {
        let arena = Arena::new(map);
        assert_eq!(arena.blocks.len(), [62, 78, 80, 42][i]);
        assert_eq!(arena.lights.len(), [9, 4, 4, 0][i]);
        assert!(
            arena
                .decorations
                .iter()
                .all(|block| block.surface.is_none())
        );
        let mut grid = Grid::training(&arena);
        let edge = map.extents() - IVec2::ONE;
        let mut count = 0;
        for z in -edge.y..=edge.y {
            for x in -edge.x..=edge.x {
                if grid.nearest(vec3(x as f32, 0., z as f32)) != ivec2(x, z) {
                    count += 1;
                }
            }
        }
        assert_eq!(count, [509, 654, 451, 128][i], "{map:?}");
        let path = grid.path(map.start(0, 0).0, map.bases()[1]);
        assert_eq!(path.len(), [61, 47, 49, 47][i], "{map:?}");
        let key: Vec<_> = path
            .iter()
            .enumerate()
            .filter(|&(j, _)| {
                j == 0 || j + 1 == path.len() || path[j + 1] - path[j] != path[j] - path[j - 1]
            })
            .map(|(_, p)| (p.x, p.y))
            .collect();
        assert_eq!(key, turns[i], "{map:?}");
    }
}

#[test]
fn courtyard_keeps_the_arch_open_and_its_berms_pierceable() {
    let arena = Arena::new(Map::Courtyard);
    let arch = |x, y| arena.ray(vec3(x, y, -20.), vec3(x, y, -12.), false);
    assert!(arch(0., 1.5).is_none());
    assert!(arch(2.7, 1.5).is_some());
    assert!(arch(0., 2.8).is_some());
    let from = vec3(16., 1., -7.);
    let to = vec3(16., 1., -11.);
    assert_eq!(arena.ray(from, to, false).unwrap().surface, Surface::Soft);
    assert!(arena.ray(from, to, true).is_none());
    for (x, z, kind) in [(25., -16., Surface::Snow), (6., 14., Surface::Ice)] {
        let hit = arena.ray(vec3(x, 4., z), vec3(x, 0., z), false).unwrap();
        assert_eq!(hit.surface, kind);
        assert!(hit.normal.x > 0.25 && hit.normal.y > 0.95);
    }
    let rink = arena.ray(Vec3::Y, Vec3::NEG_Y, false).unwrap();
    assert_eq!(rink.surface, Surface::Ice);
    assert!((rink.point.y - 0.035).abs() < 0.00001);
}

#[test]
fn ramps_slope_along_z_in_both_directions_and_cover_turns_sideways() {
    for (map, x, slope) in [(Map::Station, 4., 1.), (Map::Fortress, 12., -1.)] {
        let arena = Arena::new(map);
        for s in [-1., 1.] {
            let at = vec3(x, 0., 12. * s);
            let hit = arena.ray(at + Vec3::Y * 5., at, false).unwrap();
            assert_eq!(hit.surface, Surface::Ice);
            let sign = s * slope;
            assert!(hit.normal.z * sign > 0.35 && hit.normal.x.abs() < 0.0001);
            let mut p = Player::new(1, 0, hit.point + Vec3::Y * 0.1, 0.);
            let mut motion = Motion::default();
            for _ in 0..18 {
                motion.tick(&mut p, &arena, Movement::default());
            }
            assert!(
                motion.grounded && motion.ice,
                "{map:?} {s} {:?}",
                p.position
            );
            assert!(motion.slope.z * sign > 0.35 && p.velocity.z * sign > 0.);
            assert!((p.position.x - x).abs() < 0.0001);
        }
        let from = vec3(11., 1.48, 9.5);
        let to = vec3(13.4, 1.48, 9.5);
        let hit = arena.ray(from, to, false).unwrap();
        assert_eq!(hit.surface, Surface::Soft);
        assert!((hit.point.x - 12.41).abs() < 0.0001);
        assert!(arena.ray(from, to, true).is_none());
    }
}

#[test]
fn map_selection_sets_home_bases_and_survives_respawn_and_restart() {
    for map in Map::STANDARD {
        let setup = Practice {
            map,
            mode: Mode::Capture,
            team: 1,
            bots: 9,
            ..Default::default()
        };
        let mut game = Training::practice(&[], setup, 19898);
        let x = if map == Map::Courtyard { 30. } else { 23. };
        let spawn = vec3(x, 0.12, -5.);
        assert_eq!(game.players[0].position, spawn);
        assert_eq!(game.players[8].position, vec3(-x, 0.12, -7.));
        assert_eq!(
            game.rules.bases,
            [Vec3::NEG_X * (x + 1.), Vec3::X * (x + 1.)]
        );
        game.players[0].position.y = -6.;
        game.step(Input::default());
        assert_eq!(game.players[0].hp, 0);
        game.players[0].wait = snowstrike::DT;
        game.step(Input::default());
        assert_eq!(game.players[0].position, spawn);
        game.restart();
        assert_eq!(game.arena.map, map);
        assert_eq!(game.players[0].position, spawn);
        assert_eq!(game.rules.bases, map.bases());
    }
}
