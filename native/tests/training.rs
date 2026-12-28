use glam::{Vec3, vec2};
use snowstrike::{
    DT,
    player::Trigger,
    throws::Kind,
    training::{Input, SPECIAL, Training, Wheel},
};

#[test]
fn the_staged_throw_hits_once_on_tick_83() {
    let wind = Training::staged(78);
    assert_eq!(wind.players[0].hand.wind, 48);
    assert!(wind.arc().unwrap().mark().is_some());
    assert_eq!(wind.players[0].hand.shots, 0);
    let release = Training::staged(79);
    assert!(release.arc().is_none());
    assert_eq!(release.sim.balls[0].power, 36);
    assert_eq!(Training::staged(82).players[1].hp, 100);
    let hit = Training::staged(83);
    assert_eq!(hit.players[1].hp, 64);
    assert!(hit.hit_left > 0. && hit.sim.balls.is_empty());
    assert_eq!(Training::staged(110).players[1].hp, 64);
}

#[test]
fn pause_freezes_time_and_cancels_the_held_throw() {
    let mut game = Training::new(&[], true);
    let held = Input {
        fire: Trigger::Held,
        ..Input::default()
    };
    for _ in 0..10 {
        game.step(held);
    }
    assert!(game.arc().is_some());
    let position = game.players[1].position;
    let clock = game.time;
    game.pause(true);
    for _ in 0..90 {
        game.step(Input::default());
        game.update_view(DT as f32);
    }
    assert!(game.arc().is_none());
    assert_eq!(game.players[1].position, position);
    assert_eq!(game.time, clock);
    game.pause(false);
    game.step(Input::default());
    assert_eq!(game.players[0].hand.shots, 0);
    assert_ne!(game.players[1].position, position);
}

#[test]
fn wheel_dead_zone_capacity_and_empty_selection() {
    let mut game = Training::new(&SPECIAL, false);
    assert_eq!(game.kinds.len(), 6);
    game.wheel.down = true;
    for _ in 0..14 {
        game.step(Input::default());
    }
    assert!(!game.wheel.open());
    game.step(Input::default());
    assert!(game.wheel.open());
    let pick = |g: &Training| g.wheel.choice(&g.kinds, &g.players[0]);
    game.wheel.cursor = vec2(0., -16.);
    assert_eq!(pick(&game), None);
    for i in 0..6 {
        game.wheel.cursor = glam::Vec2::from_angle(Wheel::angle(i, 6)) * 60.;
        assert_eq!(pick(&game), Some(game.kinds[i]));
    }
    game.players[0].hand.bag[game.kinds[5] as usize] = 0;
    assert_eq!(pick(&game), None);
}

#[test]
fn slot_four_has_range_cooldown_and_no_projectile() {
    let mut game = Training::new(&[], false);
    game.players[1].position = game.players[0].position + Vec3::X * 1.7;
    game.players[1].shield = 0.;
    let melee = Input {
        slot: Some(snowstrike::weapons::Slot::Blade),
        fire: Trigger::Held,
        ..Input::default()
    };
    for _ in 0..14 {
        game.step(melee);
    }
    assert_eq!(game.players[1].hp, 100);
    game.step(melee);
    assert_eq!(game.players[1].hp, 65);
    assert!(game.sim.balls.is_empty());
    game.step(melee);
    assert_eq!(game.players[1].hp, 65);
    game.players[1].position.x += 2.;
    for _ in 0..35 {
        game.step(melee);
    }
    assert_eq!(game.players[1].hp, 65);
}

#[test]
fn elimination_respawn_and_restart_keep_the_kit_rules() {
    let mut game = Training::new(&[Kind::Stone], false);
    game.players[1].shield = 0.;
    game.step(Input {
        ammo: Some(Kind::Stone),
        fire: Trigger::Tap,
        ..Input::default()
    });
    for _ in 0..4 {
        game.step(Input::default());
    }
    assert_eq!((game.scores, game.players[1].hp), ([1, 0], 0));
    assert_eq!(game.players[0].hand.bag[7], 1);
    for _ in 0..181 {
        game.step(Input::default());
    }
    assert_eq!(game.players[1].hp, 100);
    assert!(game.players[1].shield > 0.);
    game.restart();
    assert_eq!(game.players[0].hand.bag[7], 2);
    assert_eq!(game.scores, [0, 0]);
    assert_eq!(game.time, 900.);
}
