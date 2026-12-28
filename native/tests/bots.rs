use glam::{IVec2, Vec3, ivec2, vec3};
use snowstrike::{
    arena::{Arena, Block, Surface},
    bots::{Bot, Coach, Difficulty, Grid, Route, observe},
    player::{Player, Trigger},
    simulation::{Cloud, Simulation},
};

fn bot() -> Player {
    Player::new(-1, 0, Vec3::ZERO, 0.)
}

#[test]
fn previous_target_discount_and_healing_threshold() {
    let arena = Arena::default();
    let sim = Simulation::default();
    let mut group = [
        bot(),
        Player::new(1, 1, Vec3::X * 10., 0.),
        Player::new(-2, 1, Vec3::Z * 12., 0.),
        Player::new(-3, 0, Vec3::X, 0.),
    ];
    group[2].velocity = Vec3::X;
    let scan = |players: &[Player], previous, healing| {
        observe(&bot(), players, previous, healing, &arena, &sim)
    };
    assert_eq!(scan(&group, None, false).target.unwrap().id, 1);
    let held = scan(&group, Some(-2), false);
    assert_eq!(held.goal, group[2].position);
    let target = held.target.unwrap();
    assert_eq!(target.velocity, Vec3::X);
    assert_eq!(target.tracking, group[2].eye() - Vec3::Y * 0.38);
    group[2].position.z = 13.;
    assert_eq!(scan(&group, Some(-2), false).target.unwrap().id, 1);
    for (hp, id) in [(81, None), (80, Some(-3)), (0, None)] {
        group[3].hp = hp;
        assert_eq!(scan(&group, None, true).target.map(|p| p.id), id);
    }
}

#[test]
fn cover_smoke_and_range_block_shots_but_preserve_pursuit() {
    let mut arena = Arena::default();
    let mut sim = Simulation::default();
    let mut group = [
        Player::new(1, 1, Vec3::X * 15., 0.),
        Player::new(2, 1, Vec3::Z * 20., 0.),
    ];
    arena
        .blocks
        .push(Block::solid(Vec3::X * 7., Vec3::splat(4.), Surface::Soft));
    let visible = observe(&bot(), &group, None, false, &arena, &sim);
    assert_eq!(visible.goal, group[1].position);
    assert_eq!(visible.target.unwrap().id, 2);
    sim.clouds.push(Cloud {
        center: Vec3::Z * 10.,
        remaining: 1.,
    });
    let hidden = observe(&bot(), &group, None, false, &arena, &sim);
    assert_eq!(hidden.goal, group[0].position);
    assert!(hidden.target.is_none());
    group[0].hp = 0;
    sim.clouds.clear();
    group[1].position.z = 36.;
    assert!(
        observe(&bot(), &group, Some(2), false, &arena, &sim)
            .target
            .is_none()
    );
}

#[test]
fn follow_cells_then_brake_and_hold_until_displaced() {
    let mut p = bot();
    let mut route = Route::new(&p, 0);
    route.plan(Vec3::X, [IVec2::Y, IVec2::ONE]);
    let first = route.steer(&p, 1, true);
    assert!(first.run);
    assert_eq!(first.walk, Vec3::Z);
    p.position.z = 1.;
    let last = route.steer(&p, 2, true);
    assert!(!last.run);
    assert!((last.walk.x - 0.65 / 1.4).abs() < 1e-6);
    p.position.x = 1.;
    assert!(route.steer(&p, 3, true).walk.z < 0.);
    p.position = Vec3::X;
    assert_eq!(route.steer(&p, 4, true).walk, Vec3::ZERO);
    p.position.x = 0.1;
    assert_eq!(route.steer(&p, 5, true).walk, Vec3::ZERO);
    p.position.x = 0.;
    assert!(route.steer(&p, 6, true).walk.x > 0.);
}

#[test]
fn stuck_bot_commits_for_22_ticks_then_alternates_sides() {
    let p = bot();
    let mut route = Route::new(&p, 0);
    let goal = Vec3::X * 8.;
    route.plan(goal, []);
    assert_eq!(route.steer(&p, 35, true).walk, Vec3::X);
    let escape = route.steer(&p, 36, true);
    assert!(escape.jump && escape.walk.z < 0. && route.needs_plan(goal));
    route.plan(goal, []);
    assert_eq!(route.steer(&p, 57, true).walk, escape.walk);
    assert_eq!(route.steer(&p, 58, true).walk, Vec3::X);
    assert!(route.needs_plan(goal));
    let retry = route.steer(&p, 72, false);
    assert!(!retry.jump && retry.walk.z > 0.);
}

#[test]
fn park_grid_follows_blockers_and_searches_for_a_nearby_cell() {
    let mut grid = Grid::training(&Arena::training());
    let blocked = (-28..=28)
        .flat_map(|x| (-19..=19).map(move |z| (x, z)))
        .filter(|&(x, z)| grid.nearest(vec3(x as f32, 0., z as f32)) != ivec2(x, z))
        .count();
    assert_eq!(blocked, 128);
    // The shallow first step, inclined ramp and elevated walkway leave the grid open.
    for (x, z) in [(20, -13), (16, 13), (10, -13), (3, -13)] {
        assert_eq!(grid.nearest(vec3(x as f32, 0., z as f32)), ivec2(x, z));
    }
    assert_eq!(grid.nearest(vec3(-85., 10., 88.)), ivec2(-28, 19));
    assert_eq!(grid.nearest(vec3(0., 0., 11.)), ivec2(-1, 10));
    let route = grid.path(vec3(8., 0., 13.), vec3(12., 0., 13.));
    assert_eq!(route.last(), Some(&ivec2(12, 13)));
    assert!(
        route
            .iter()
            .any(|cell| cell.x == 10 && (cell.y - 13).abs() >= 3)
    );
    let across = grid.path(vec3(-23., 0., -5.), vec3(23., 0., -5.));
    assert_eq!(across, (-22..=23).map(|x| ivec2(x, -5)).collect::<Vec<_>>());
}

#[test]
fn equally_short_routes_follow_the_original_side_of_the_wall() {
    let mut grid = Grid::training(&Arena::training());
    for (from, to, expected) in [
        (
            (0, 9),
            (0, 13),
            &[
                (-1, 10),
                (-2, 10),
                (-3, 10),
                (-4, 10),
                (-5, 10),
                (-5, 11),
                (-5, 12),
                (-4, 12),
                (-3, 12),
                (-2, 12),
                (-1, 13),
                (0, 13),
            ][..],
        ),
        (
            (8, 13),
            (12, 13),
            &[
                (9, 14),
                (9, 15),
                (9, 16),
                (10, 16),
                (11, 16),
                (11, 15),
                (12, 14),
                (12, 13),
            ],
        ),
        (
            (5, 11),
            (0, 15),
            &[
                (5, 12),
                (4, 12),
                (3, 12),
                (2, 13),
                (1, 13),
                (0, 14),
                (-1, 14),
            ],
        ),
    ] {
        let world = |(x, z)| vec3(x as f32, 0., z as f32);
        let path = grid.path(world(from), world(to));
        assert_eq!(
            path,
            expected
                .iter()
                .map(|&(x, z)| ivec2(x, z))
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn path_cannot_clip_a_corner_or_cross_a_closed_wall() {
    let mut map = Arena::default();
    map.blocks
        .push(Block::solid(Vec3::X, vec3(0.5, 2., 0.5), Surface::Snow));
    let mut grid = Grid::training(&map);
    assert_eq!(grid.path(Vec3::ZERO, Vec3::ONE), [IVec2::Y, IVec2::ONE]);
    map.blocks[0].size.z = 40.;
    let mut grid = Grid::training(&map);
    assert!(grid.path(Vec3::ZERO, Vec3::X * 5.).is_empty());
}

// Tests/bot_aim.gd on the original project, 4.6.1, 120 throws per row.
#[test]
fn seeded_hand_accuracy_and_reaction_match_the_original() {
    let mut map = Arena::default();
    for (level, counts, reaction) in [
        (Difficulty::Easy, [16, 11, 1], 36),
        (Difficulty::Medium, [30, 24, 4], 24),
        (Difficulty::Expert, [55, 42, 15], 16),
    ] {
        for ((distance, extra), expected) in [(4, 4), (10, 0), (20, 1)].into_iter().zip(counts) {
            let mut coach = Coach::new(&map, level, 3798 + distance);
            let mut state = Bot::default();
            let mut players = [
                Player::new(
                    1,
                    1,
                    vec3(0., 30., -(distance as f32)),
                    std::f32::consts::PI,
                ),
                Player::new(-1, 0, vec3(0., 30., 0.), 0.),
            ];
            players[0].shield = 0.;
            let mut sim = Simulation::default();
            let mut first = None;
            let mut hits = 0;
            for tick in 0..18000 {
                let cmd = coach.think(&mut state, 1, &players, &map, &sim, tick);
                cmd.equip(&mut players[1]);
                if cmd.fire == Trigger::Held {
                    first.get_or_insert(tick);
                }
                if players[1].hand.shots < 120 {
                    coach.fire(&mut players[1], cmd.fire, &mut sim);
                }
                sim.step(&mut map, &mut players);
                if players[0].hp < 100 {
                    hits += 1;
                    players[0].hp = 100;
                }
                if players[1].hand.shots == 120 && sim.balls.is_empty() {
                    break;
                }
            }
            assert_eq!(players[1].hand.shots, 120);
            assert_eq!(first, Some(reaction + extra));
            assert_eq!(hits, expected, "{level:?} at {distance} m");
        }
    }
}

#[test]
fn smoke_or_a_dead_target_cancels_the_release_before_the_next_scan() {
    let map = Arena::default();
    for smoke in [false, true] {
        let mut coach = Coach::new(&map, Difficulty::Easy, 3808);
        let mut state = Bot::default();
        let mut players = [bot(), Player::new(1, 1, Vec3::NEG_Z * 10., 0.)];
        let mut sim = Simulation::default();
        for tick in 1..=47 {
            if tick == 47 {
                assert_eq!(players[0].hand.wind, 10);
                if smoke {
                    sim.clouds.push(Cloud {
                        center: Vec3::NEG_Z * 5.,
                        remaining: 3.2,
                    });
                } else {
                    players[1].hp = 0;
                }
            }
            let cmd = coach.think(&mut state, 0, &players, &map, &sim, tick);
            cmd.equip(&mut players[0]);
            coach.fire(&mut players[0], cmd.fire, &mut sim);
            if tick == 47 {
                assert_eq!(cmd.fire, Trigger::Cancel);
            }
        }
        assert_eq!((players[0].hand.shots, players[0].hand.wind), (0, 0));
        assert!(sim.balls.is_empty());
    }
}
