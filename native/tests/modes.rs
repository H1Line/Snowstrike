//! Tests/match.gd scenarios, including 60 Hz boundary ticks from GameModes/rules.gd.
use glam::{Vec2, Vec3, vec3};
use snowstrike::{
    DT,
    arena::{Map, Surface},
    movement::Movement,
    player::Trigger,
    simulation::Cloud,
    throws::Kind,
    training::{Input, Message, Mode, Practice, Training},
    weapons::{Arsenal, Gadget, Slot},
};

fn start(mode: Mode, bots: usize) -> Training {
    Training::practice(
        &[Kind::Ice],
        Practice {
            mode,
            bots,
            ..Default::default()
        },
        19898,
    )
}

fn advance(g: &mut Training, ticks: usize) {
    for _ in 0..ticks {
        g.step(Input::default());
    }
}

fn fall(g: &mut Training, i: usize) {
    g.players[i].position.y = -7.;
    advance(g, 1);
    assert_eq!(g.players[i].hp, 0);
}

#[test]
fn steal_return_and_win_on_third_point_without_eliminations() {
    let mut g = start(Mode::Capture, 0);
    for score in 1..=3 {
        g.players[0].position = g.rules.bases[1];
        advance(&mut g, 1);
        assert_eq!(g.rules.flags, [None, Some(1)]);
        assert_eq!(
            g.feed[0].message,
            Message::Text("Иней забрал снеговика".into())
        );
        g.players[0].position = g.rules.bases[0];
        advance(&mut g, 1);
        assert_eq!(g.rules.flags, [None; 2]);
        assert_eq!(g.scores, [score, 0]);
        assert_eq!(g.finished(), score == 3);
    }
    assert_eq!(g.feed[0].count, 3);
    assert_eq!(g.winner(), Some(0));
    g.restart();
    assert_eq!(g.rules.mode, Mode::Capture);
    assert_eq!(g.scores, [0; 2]);
    assert!(g.feed.is_empty());
}

#[test]
fn a_stolen_home_snowman_blocks_scoring_until_its_carrier_is_eliminated() {
    let mut g = start(Mode::Capture, 2);
    g.players[0].position = g.rules.bases[1];
    g.players[1].position = g.rules.bases[0];
    advance(&mut g, 1);
    assert_eq!(g.rules.flags, [Some(-1), Some(1)]);
    g.players[0].position = g.rules.bases[0];
    fall(&mut g, 2);
    assert_eq!(g.scores, [0; 2]);
    assert_eq!(g.rules.flags, [Some(-1), Some(1)]);
    fall(&mut g, 1);
    assert_eq!(g.scores, [1, 0]);
    assert_eq!(g.rules.flags, [None; 2]);
    assert_eq!(g.players[1].wait, 3.);
    g.time = DT;
    advance(&mut g, 1);
    assert_eq!(g.winner(), Some(0));
}

#[test]
fn capture_is_a_spherical_trigger_and_bots_take_the_snowman_home() {
    let mut g = start(Mode::Capture, 1);
    g.players[0].position = g.rules.bases[1] + Vec3::Y * 2.4;
    advance(&mut g, 1);
    assert_eq!(g.rules.flags, [None; 2]);
    g.players[0].position = vec3(0., 0.1, -6.);
    // Suppress combat without changing the route, including the return leg.
    g.players[0].shield = 900.;
    let mut carried = false;
    for _ in 0..1800 {
        advance(&mut g, 1);
        carried |= g.rules.flags[0] == Some(-1);
        if g.scores[1] > 0 {
            break;
        }
    }
    assert!(carried);
    assert_eq!(g.scores, [0, 1]);
    assert_eq!(g.rules.flags[0], None);
}

#[test]
fn freeze_requires_continuous_nearby_help_and_restores_the_original_position() {
    let mut g = start(Mode::Freeze, 2);
    fall(&mut g, 2);
    g.players[2].position = vec3(-22., 0.1, -5.);
    let at = g.players[2].position;
    g.players[2].hand.bag[1] = 4;
    g.players[0].shield = 900.;
    let help = Input {
        assist: true,
        ..Default::default()
    };
    for _ in 0..45 {
        g.step(help);
    }
    assert!((g.players[2].rescue - 0.75).abs() < 1e-10);
    advance(&mut g, 1);
    assert_eq!(g.players[2].rescue, 0.);
    g.players[0].position.z = -9.;
    g.step(help);
    assert_eq!(g.players[2].rescue, 0.);
    g.players[0].position.z = -5.;
    for _ in 0..90 {
        g.step(help);
    }
    assert_eq!((g.players[2].hp, g.players[2].wait), (0, -1.));
    g.step(help);
    let ally = &g.players[2];
    assert_eq!(ally.position, at);
    assert_eq!(ally.hp, 100);
    assert_eq!(ally.rescue, 0.);
    assert_eq!(ally.shield, 1.45);
    assert_eq!((ally.deaths, ally.hand.bag[1]), (1, 4));
    assert_eq!(g.feed[0].message, Message::Text("Кедр снова в игре".into()));
    fall(&mut g, 1);
    assert_eq!(g.scores, [0, 0]);
    assert_eq!(g.winner(), Some(0));
}

#[test]
fn freeze_bot_approaches_its_ally_and_returns_the_camera_after_thaw() {
    let mut g = start(Mode::Freeze, 2);
    fall(&mut g, 0);
    let at = vec3(-16., 0.1, 5.);
    g.players[0].position = at;
    assert_eq!(g.focus(), 2);
    for _ in 0..300 {
        advance(&mut g, 1);
        if g.players[0].hp != 0 {
            break;
        }
    }
    assert_eq!(g.players[0].hp, 100);
    assert_eq!(g.focus(), 0);
    assert_eq!(g.players[0].position, at);
    assert!(g.players[2].position.distance(at) < 2.6);
}

#[test]
fn freeze_uses_live_counts_and_waits_for_both_sides_before_elimination() {
    let mut solo = start(Mode::Freeze, 0);
    advance(&mut solo, 2);
    assert!(!solo.finished());
    solo.time = DT;
    advance(&mut solo, 1);
    assert_eq!(solo.winner(), Some(0));
    for n in [1, 2] {
        let mut g = start(Mode::Freeze, n);
        g.time = DT;
        advance(&mut g, 1);
        assert!(g.finished());
        assert_eq!(g.winner(), (n == 2).then_some(0));
    }
    let mut g = start(Mode::Freeze, 1);
    for p in &mut g.players {
        p.position.y = -7.;
    }
    advance(&mut g, 1);
    assert!(g.finished());
    assert_eq!(g.winner(), None);
}

#[test]
fn league_contested_center_stops_the_meter_and_a_full_capture_overrides_numbers() {
    let mut g = start(Mode::League, 3);
    for p in &mut g.players {
        p.shield = 900.;
    }
    g.players[0].position = Vec3::ZERO;
    g.players[2].position = Vec3::X;
    advance(&mut g, 1);
    assert!((g.rules.zone - DT / 12.).abs() < 1e-10);
    let progress = g.rules.zone;
    g.players[1].position = Vec3::NEG_X;
    advance(&mut g, 1);
    assert_eq!(g.rules.zone, progress);
    g.players[0].position.x = 6.;
    g.players[2].position.x = 7.;
    advance(&mut g, 1);
    assert!(g.rules.zone.abs() < 1e-12);
    g.rules.zone = -0.999;
    fall(&mut g, 3);
    assert_eq!(g.scores, [0, 1]);
    assert!(g.rules.waiting());
}

#[test]
fn league_matches_60hz_capture_intermission_and_preparation_boundaries() {
    let mut g = start(Mode::League, 1);
    g.players[0].position = Vec3::ZERO;
    g.players[0].shield = 900.;
    for _ in 0..720 {
        g.players[1].position = Vec3::X * 18.;
        advance(&mut g, 1);
    }
    assert!(!g.rules.waiting());
    assert!(g.rules.zone > 0.99999);
    advance(&mut g, 1);
    assert_eq!(g.scores, [1, 0]);
    assert!((g.time - 77.983333333334).abs() < 1e-10);
    assert_eq!(g.rules.intermission, 3.);
    let waiting = Input {
        fire: Trigger::Tap,
        movement: Movement {
            wish: Vec2::X,
            ..Default::default()
        },
        ..Default::default()
    };
    let at = g.players[0].position;
    let shots = g.players[0].hand.shots;
    for _ in 0..180 {
        g.step(waiting);
    }
    assert_eq!(g.rules.round, 1);
    assert_eq!(g.players[0].position, at);
    assert_eq!(g.players[0].hand.shots, shots);
    g.step(waiting);
    assert_eq!(g.rules.round, 2);
    assert_eq!((g.time, g.rules.preparation, g.rules.zone), (90., 5., 0.));
    let spawn = g.players[0].position;
    assert_ne!(spawn, at);
    for _ in 0..300 {
        g.step(waiting);
    }
    assert!(!g.rules.waiting());
    assert_eq!(g.time, 90.);
    assert_eq!(g.players[0].position, spawn);
    assert_eq!(g.players[0].hand.shots, shots);
    advance(&mut g, 1);
    assert!(g.time < 90.);
}

#[test]
fn league_round_clears_the_field_and_preserves_match_stock_until_three_wins() {
    let mut g = start(Mode::League, 1);
    g.players[0].guns = Arsenal::default().with_gadget(Some(Gadget::Turret));
    g.players[0].guns.slot = Slot::Gadget;
    g.players[0].pitch = -0.35;
    g.players[0].hand.bag[1] = 3;
    g.step(Input {
        fire: Trigger::Tap,
        ..Default::default()
    });
    advance(&mut g, 40);
    assert_eq!(g.arena.units.len(), 1);
    g.sim.clouds.push(Cloud {
        center: Vec3::ZERO,
        remaining: 3.,
    });
    for n in 1..=3 {
        fall(&mut g, 1);
        assert_eq!(g.players[1].wait, -1.);
        assert_eq!(g.scores, [n, 0]);
        if n == 3 {
            break;
        }
        advance(&mut g, 481);
        assert!(!g.rules.waiting());
        assert!(g.sim.clouds.is_empty() && g.sim.balls.is_empty() && g.arena.units.is_empty());
        assert!(
            g.arena
                .blocks
                .iter()
                .all(|block| !matches!(block.surface, Some(Surface::Placed(_))))
        );
        assert_eq!(g.players[1].hp, 100);
        assert_eq!(g.players[0].hand.bag[1], 3);
        assert_eq!(g.players[0].guns.charges, 1);
    }
    assert_eq!(g.winner(), Some(0));
    assert_eq!(g.players[1].deaths, 3);
    advance(&mut g, 540);
    assert_eq!(g.rules.mode, Mode::League);
    assert_eq!(g.scores, [0; 2]);
    assert_eq!(g.players[0].guns.charges, 2);
    assert_eq!(g.players[0].hand.bag[1], 16);
    assert_eq!(g.rules.round, 1);
}

#[test]
fn league_timeout_compares_living_players_plus_fractional_control() {
    for (bots, zone, score) in [(1, 0., [0, 0]), (1, -0.9, [0, 1]), (2, -0.9, [1, 0])] {
        let mut g = start(Mode::League, bots);
        g.time = DT;
        g.rules.zone = zone;
        advance(&mut g, 1);
        assert_eq!(g.scores, score);
        assert!(!g.finished());
        assert_eq!(g.rules.intermission, 3.);
    }
}

#[test]
fn idle_training_reaches_a_result_with_bots_playing_each_objective() {
    for map in Map::STANDARD {
        for mode in Mode::ALL.into_iter().filter(|&m| m.map_for(map) == map) {
            let setup = Practice {
                map,
                mode,
                bots: 3,
                ..Default::default()
            };
            let mut g = Training::practice(&[], setup, 19898);
            for _ in 0..=54001 {
                g.step(Input::default());
                if g.finished() {
                    break;
                }
            }
            assert!(g.finished(), "{setup:?} {:?}", g.scores);
            assert!(g.players.iter().all(|p| p.position.is_finite()));
            match mode {
                Mode::Freeze => {
                    assert!(g.time > 0.);
                    assert!(g.players.iter().any(|p| p.hp == 0));
                }
                Mode::Deathmatch => assert_eq!(g.scores[g.winner().unwrap()], 25, "{map:?}"),
                _ => assert_eq!(g.scores[g.winner().unwrap()], 3, "{map:?} {mode:?}"),
            }
        }
    }
}
