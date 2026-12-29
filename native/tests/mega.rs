//! Offline equivalents of Tests/mega_rules.gd and the match cases in Tests/mega.gd.
use glam::{Vec3, vec3};
use snowstrike::{
    DT,
    arena::{Map, outskirts::Storm},
    bots::observe,
    training::{AUTO_TEAM, Input, MAX_PLAYERS, Message, Mode, Practice, Training},
};

fn start(bots: usize) -> Training {
    Training::practice(
        &[],
        Practice {
            bots,
            mode: Mode::Mega,
            ..Default::default()
        },
        19898,
    )
}

fn step(g: &mut Training, count: usize) {
    for _ in 0..count {
        g.step(Input::default());
    }
}

#[test]
fn mega_starts_without_warmup_and_places_ten_players_on_opposite_sides() {
    let mut g = start(usize::MAX);
    assert_eq!(g.arena.map, Map::Outskirts);
    assert_eq!(g.players.len(), MAX_PLAYERS);
    assert_eq!(g.players[19].nick, "Скат");
    assert_eq!(g.time, 0.);
    assert!(!g.rules.waiting());
    for side in [0, 1] {
        let team: Vec<_> = g.players.iter().filter(|p| p.team == side).collect();
        assert_eq!(team.len(), 10);
        for (rank, p) in team.into_iter().enumerate() {
            assert_eq!((p.position, p.yaw), g.arena.spawn(side, rank));
        }
    }
    let before = g.players[1].position;
    let obs = observe(&g.players[1], &g.players, None, false, &g.arena, &g.sim);
    assert_eq!(obs.goal, vec3(-5., 0., -5.));
    assert!(obs.target.is_none());
    step(&mut g, 60);
    assert!(g.players[1].position.distance(before) > 2.);
    assert_eq!(g.scores, [10, 10]);
    assert!((g.time - 1.).abs() < 1e-10);
    g.players[0].hp = 0;
    g.players[0].wait = -1.;
    g.select_ally(0);
    assert_eq!(g.focus(), 18);
    g.select_ally(-1);
    assert_eq!(g.focus(), 2);
    step(&mut g, 1);
    assert_eq!(g.scores, [9, 10]);
    assert!(!g.finished());
}

#[test]
fn new_match_draws_a_side_before_auto_team_and_resets_the_front() {
    let mut g = Training::practice(
        &[],
        Practice {
            team: AUTO_TEAM,
            bots: 0,
            mode: Mode::Mega,
            ..Default::default()
        },
        11,
    );
    let mut seen = [false; 4];
    let mut teams = [false; 2];
    for _ in 0..16 {
        let level = g.arena.outskirts.as_ref().unwrap();
        seen[level.side as usize] = true;
        teams[g.players[0].team as usize] = true;
        assert_eq!(level.storm, Storm::at(0.));
        assert_eq!(g.players[0].deaths, 0);
        g.time = 901.;
        step(&mut g, 1);
        assert!(g.time > 901. && !g.finished());
        assert_eq!(g.arena.outskirts.as_ref().unwrap().storm.phase, 4);
        g.restart();
    }
    assert_eq!(seen, [true; 4]);
    assert_eq!(teams, [true; 2]);
}

#[test]
fn the_clock_counts_up_and_pending_respawns_keep_the_team_alive() {
    let mut g = start(1);
    // Keep an opponent in play, away from the test lane.
    g.players[1].hp = 0;
    g.players[1].wait = 100.;
    g.time = 901.;
    for death in 1..=4 {
        let p = &mut g.players[0];
        p.position = vec3(0., 0.12, 189.);
        p.hp = 20;
        p.outside_ticks = 0;
        step(&mut g, 1);
        assert_eq!((g.players[0].hp, g.players[0].deaths), (0, death));
        assert_eq!(g.feed[0].message, Message::Lives { deaths: death });
        if death <= 3 {
            assert_eq!(g.players[0].wait, 3.);
            assert_eq!(g.scores, [1, 1]);
            assert!(!g.finished());
            step(&mut g, 180);
            assert!(g.players[0].wait > 0.);
            let level = g.arena.outskirts.as_ref().unwrap();
            let (at, yaw) = level.spawn(&g.arena, 0, 0, death);
            step(&mut g, 1);
            let p = &g.players[0];
            assert_eq!((p.position, p.yaw, p.hp), (at, yaw, 100));
            assert_eq!(p.outside_ticks, 0);
        }
    }
    assert_eq!(g.players[0].wait, -1.);
    assert_eq!(g.scores, [0, 1]);
    assert_eq!(g.winner(), Some(1));
    let time = g.time;
    step(&mut g, 20);
    assert_eq!(g.time, time);
    g.restart();
    assert_eq!(g.players[0].deaths, 0);
    assert_eq!(g.time, 0.);
    assert!(!g.finished());
}

#[test]
fn last_player_leaving_and_simultaneous_final_deaths_are_decided_after_the_tick() {
    let mut g = start(1);
    step(&mut g, 1);
    g.players.pop();
    step(&mut g, 1);
    assert_eq!(g.winner(), Some(0));
    g.restart();
    g.time = 405.;
    for p in &mut g.players {
        p.deaths = 3;
        p.hp = 20;
    }
    step(&mut g, 1);
    assert_eq!(g.scores, [0, 0]);
    assert!(g.finished());
    assert_eq!(g.winner(), None);
}

#[test]
fn storm_pulses_on_entry_and_every_second_even_during_spawn_protection() {
    let mut g = start(0);
    let exposed = vec3(0., 0.12, 189.);
    g.players[0].position = exposed;
    g.time = 129.5;
    step(&mut g, 1);
    assert_eq!(g.players[0].hp, 96);
    assert!(g.players[0].shield > 0.);
    assert_eq!(g.feed[0].message, Message::Storm { moving: true });
    step(&mut g, 59);
    assert_eq!(g.players[0].hp, 96);
    assert_eq!(g.feed[0].message, Message::Storm { moving: false });
    step(&mut g, 1);
    assert_eq!(g.players[0].hp, 92);
    for (time, damage) in [(240., 8), (330., 13), (405., 20)] {
        g.time = time;
        g.players[0].position = vec3(0., 0.1, 8.);
        step(&mut g, 1);
        assert_eq!(g.players[0].outside_ticks, 0);
        let hp = g.players[0].hp;
        g.players[0].position = exposed;
        step(&mut g, 1);
        assert_eq!(g.players[0].hp, hp - damage);
        assert!((g.time - (time + 2. * DT)).abs() < 1e-9);
    }
    g.players[0].position = vec3(225., 101., -225.);
    step(&mut g, 1);
    assert_eq!(g.players[0].position, vec3(209.6, 100., -209.6));
}

#[test]
fn unassisted_falls_use_landing_speed_and_the_glider_prevents_damage() {
    let mut g = start(0);
    for h in [4., 11., 26.] {
        g.players[0].respawn(vec3(0., h, 189.), 0.);
        g.motion = Default::default();
        for _ in 0..120 {
            step(&mut g, 1);
            if g.motion.landed {
                break;
            }
        }
        let speed = f64::from(g.motion.landing_speed);
        assert!(speed > 0.);
        let loss = ((speed * speed / 46. - 6.) * 7.).ceil() as u8;
        assert_eq!(g.players[0].hp, 100u8.saturating_sub(loss));
    }
    assert_eq!(g.players[0].hp, 0);
    assert!(
        g.feed
            .iter()
            .any(|n| n.message == Message::Fall { victim: 0 })
    );
    g.restart();
    g.players[0].position = vec3(0., 0.1, 160.);
    step(&mut g, 136);
    assert!(g.motion.transit.gliding && g.players[0].position.y > 35.);
    for _ in 0..1600 {
        g.step(Input {
            movement: snowstrike::movement::Movement {
                wish: glam::Vec2::X,
                ..Default::default()
            },
            ..Default::default()
        });
        if g.motion.grounded {
            break;
        }
    }
    assert!(g.motion.grounded);
    assert_eq!(g.players[0].hp, 100);
    assert_ne!(g.players[0].position, Vec3::ZERO);
}
