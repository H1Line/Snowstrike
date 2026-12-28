use glam::{Vec3, vec3};
use snowstrike::{
    arena::{Arena, Block, Surface},
    bots::{Bot, Coach, Command, Difficulty, loadout},
    player::{Player, Trigger},
    simulation::Simulation,
    weapons::{Arsenal, Gun, Gun::*},
};

fn shooter(gun: Gun) -> Player {
    let mut p = Player::new(-1, 0, Vec3::ZERO, 0.);
    p.guns = Arsenal::new(gun, Frost);
    p.guns.slot = gun.slot();
    p
}

fn target(id: i32, pos: Vec3) -> Player {
    let mut p = Player::new(id, 1, pos, 0.);
    p.shield = 0.;
    p
}

#[test]
fn bot_kits_and_switch_distances_use_the_current_slot() {
    let map = Arena::default();
    for (i, (primary, backup)) in [
        (Blizzard, Frost),
        (Avalanche, Flurry),
        (Icicle, Frost),
        (Snowstorm, Flurry),
        (Lobber, Frost),
        (Polar, Flurry),
        (Blizzard, Frost),
    ]
    .into_iter()
    .enumerate()
    {
        let mut coach = Coach::new(&map, Difficulty::Medium, 0);
        let mut state = Bot::default();
        let mut players = [shooter(primary), target(1, Vec3::NEG_Z)];
        players[0].guns = loadout(i);
        let distances = if primary == Avalanche {
            [16., 16.1, 14., 13.]
        } else {
            [6., 5.9, 7., 8.]
        };
        for (tick, (d, expected)) in distances
            .into_iter()
            .zip([primary, backup, backup, primary])
            .enumerate()
        {
            players[1].position.z = -d;
            let cmd = coach.think(
                &mut state,
                0,
                &players,
                &map,
                &Simulation::default(),
                tick as u32,
            );
            assert_eq!(cmd.gun, Some(expected));
            cmd.equip(&mut players[0]);
            assert_eq!(players[0].guns.current(), Some(expected));
        }
    }
}

#[test]
fn normal_ammo_matches_original_volley_counts_and_timing() {
    // Tests/ttk.gd assumes every projectile connects. Start at the first launch.
    let mut coach = Coach::new(&Arena::default(), Difficulty::Expert, 31);
    for (gun, hits, ticks) in [
        (Frost, 7, 84),
        (Blizzard, 10, 72),
        (Flurry, 13, 60),
        (Avalanche, 2, 36),
        (Icicle, 3, 70),
        (Snowstorm, 12, 77),
        (Lobber, 3, 88),
        (Polar, 2, 63),
    ] {
        let mut p = shooter(gun);
        p.velocity.x = 14.;
        let mut sim = Simulation::default();
        let mut total = 0;
        let cmd = Command {
            gun: Some(gun),
            fire: Trigger::Held,
            ..Default::default()
        };
        for tick in 0..=ticks {
            cmd.equip(&mut p);
            coach.fire(&mut p, cmd.fire, &mut sim);
            for ball in sim.balls.drain(..) {
                assert_eq!(ball.launcher, snowstrike::throws::Launcher::Gun(gun));
                assert!((ball.velocity.length() - gun.stats().ballistics.speed).abs() < 0.001);
                total += u16::from(ball.power);
            }
            assert_eq!(total >= 100, tick == ticks, "{gun:?} at {tick}");
        }
        assert_eq!(p.hand.shots, hits);
        assert_eq!(p.guns.stock(gun), gun.stats().capacity - hits as u8);
        assert_eq!(p.shield, 0.);
    }
}

#[test]
fn empty_magazine_reloads_without_switching_and_respawn_keeps_stock() {
    let map = Arena::default();
    let mut coach = Coach::new(&map, Difficulty::Expert, 55);
    let mut p = shooter(Polar);
    let mut sim = Simulation::default();
    let cmd = Command {
        gun: Some(Polar),
        ..Default::default()
    };
    for _ in 0..4 {
        p.hand.cooldown = 0.;
        coach.fire(&mut p, Trigger::Held, &mut sim);
    }
    assert_eq!(p.guns.stock(Polar), 0);
    let mut state = Bot::default();
    let opponent = target(1, Vec3::NEG_Z * 3.);
    let select = |coach: &mut Coach, state: &mut Bot, p: &Player| {
        coach
            .think(state, 0, &[p.clone(), opponent.clone()], &map, &sim, 1)
            .gun
    };
    assert_eq!(select(&mut coach, &mut state, &p), Some(Frost));
    cmd.equip(&mut p);
    assert_eq!(p.guns.refill, 0.72 + 4. * 0.019);
    assert_eq!(select(&mut coach, &mut state, &p), Some(Polar));
    p.respawn(Vec3::ZERO, 0.);
    assert_eq!(
        (p.guns.stock(Polar), p.guns.refill, p.guns.current()),
        (0, 0., Some(Polar))
    );
    cmd.equip(&mut p);
    for _ in 0..47 {
        cmd.equip(&mut p);
        coach.fire(&mut p, Trigger::Held, &mut sim);
        assert_eq!(p.hand.shots, 4);
    }
    cmd.equip(&mut p);
    assert_eq!((p.guns.stock(Polar), p.guns.refill), (4, 0.));
}

#[test]
fn avalanche_uses_partial_contact_distance_and_a_seven_ball_fan() {
    let map = Arena::default();
    let mut coach = Coach::new(&map, Difficulty::Medium, 3);
    for (d, power) in [(3., 11), (6., 10), (8., 9), (10., 8)] {
        let mut players = [shooter(Avalanche), target(1, Vec3::NEG_Z * d)];
        let mut sim = Simulation::default();
        coach.fire(&mut players[0], Trigger::Held, &mut sim);
        assert_eq!(sim.balls.len(), 7);
        let mut center = sim.balls[0];
        assert_eq!(center.velocity, Vec3::NEG_Z * 260.);
        let sum: Vec3 = sim.balls[1..].iter().map(|b| b.velocity).sum();
        assert!(sum.x.abs() < 0.001 && sum.y.abs() < 0.001);
        for _ in 0..3 {
            if matches!(
                center.step(&map, &players),
                snowstrike::throws::Flight::Impact(_)
            ) {
                break;
            }
        }
        assert_eq!(center.power, power, "{d} m");
    }
}

#[test]
fn lobber_splash_excludes_the_direct_hit_allies_and_cover() {
    let mut map = Arena::default();
    let mut coach = Coach::new(&map, Difficulty::Medium, 7);
    let mut players = [
        shooter(Lobber),
        target(1, vec3(0., 0., -5.)),
        target(2, vec3(1., 0., -5.)),
        target(3, vec3(-2., 0., -5.)),
        target(4, vec3(0., 0., -7.)),
    ];
    players[4].team = 0;
    map.blocks.push(Block::solid(
        vec3(-1., 1., -5.),
        vec3(0.3, 3., 2.),
        Surface::Snow,
    ));
    let mut sim = Simulation::default();
    coach.fire(&mut players[0], Trigger::Held, &mut sim);
    for _ in 0..3 {
        sim.step(&mut map, &mut players);
    }
    assert_eq!(players[1].hp, 56);
    assert_eq!(players[2].hp, 69);
    assert_eq!(players[3].hp, 100);
    assert_eq!(players[4].hp, 100);
}
