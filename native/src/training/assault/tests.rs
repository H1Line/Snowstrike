use super::*;
use crate::training::{Input, Mode, Practice};
use glam::Vec3;

// Tick only the rules as in Tests/assault.gd. Keep players at the specified
// places, with the same team assignments, even across a sector transition.
fn setup(seed: u64) -> Training {
    let mut g = Training::practice(
        &[],
        Practice {
            bots: 2,
            mode: Mode::Assault,
            ..Default::default()
        },
        seed,
    );
    for _ in 0..300 {
        g.step(Input::default());
    }
    assert_eq!(
        g.players.iter().map(|p| p.team).collect::<Vec<_>>(),
        [0, 1, 0]
    );
    g
}

fn step(g: &mut Training, count: usize) {
    for _ in 0..count {
        g.advance_assault();
    }
}

fn state(g: &Training) -> &Assault {
    g.rules.assault.as_ref().unwrap()
}

fn goals(g: &Training) -> [Vec3; 2] {
    let sector = g.arena.district.as_ref().unwrap().current();
    [sector.zones[0].center, sector.zones[1].center]
}

fn take_first(g: &mut Training) {
    let [a, b] = goals(g);
    g.players[0].position = a;
    g.players[2].position = b;
    step(g, 1500);
    assert_eq!(state(g).phase, Phase::Advance);
    assert_eq!(g.scores, [2, 0]);
    assert_eq!(state(g).lives, 19);
    for i in 0..3 {
        g.players[i].position = g.arena.spawn(g.players[i].team, i / 2).0;
    }
    step(g, 601);
    assert_eq!(state(g).phase, Phase::Normal);
}

#[test]
fn taking_speed_uses_living_advantage_and_caps_at_three() {
    for (counts, ticks) in [
        ([1, 0], 1200),
        ([2, 0], 960),
        ([4, 2], 960),
        ([3, 0], 800),
        ([5, 0], 800),
    ] {
        let mut s = Site {
            counts,
            ..Default::default()
        };
        for _ in 1..ticks {
            assert!(!s.step(0));
        }
        assert!(s.step(0));
        assert_eq!(s.progress, 1.);
        assert!(s.controlled);
    }
    let mut g = setup(19);
    for (i, p) in g.players.iter_mut().enumerate() {
        p.position = g.arena.district.as_ref().unwrap().current().zones[1].center
            + Vec3::Y * (i as f32 * 4.);
    }
    step(&mut g, 180);
    let s = state(&g).sites[1];
    assert_eq!(s.counts, [2, 1]);
    assert!((s.progress - 0.15).abs() < 1e-10);
    g.players[2].hp = 0;
    step(&mut g, 60);
    assert_eq!(state(&g).sites[1].progress, s.progress);
    assert_eq!(state(&g).sites[1].status, Status::Contested);
    g.players[0].position = goals(&g)[0];
    step(&mut g, 60);
    let s = state(&g).sites[1];
    assert!((s.progress - 0.125).abs() < 1e-10);
    g.players[1].position = g.arena.spawn(1, 0).0;
    step(&mut g, 1800);
    assert_eq!(state(&g).sites[1].progress, s.progress);
    assert_eq!(state(&g).sites[1].status, Status::Idle);
}

#[test]
fn tie_keeps_the_hold_reversal_pauses_it_and_full_loss_resets_it() {
    let mut g = setup(19);
    let [a, b] = goals(&g);
    g.players[0].position = a;
    g.players[2].position = b;
    step(&mut g, 1200);
    g.players[1].position = b;
    step(&mut g, 120);
    assert!((state(&g).hold - 2.).abs() < 1e-10);
    g.players[2].position = a;
    step(&mut g, 2399);
    assert!(state(&g).controls_sector() && state(&g).hold_paused());
    assert!((state(&g).hold - 2.).abs() < 1e-10);
    step(&mut g, 1);
    assert!(!state(&g).controls_sector());
    assert_eq!(state(&g).hold, 0.);
    g.players[1].position = g.arena.spawn(1, 0).0;
    g.players[2].position = b;
    step(&mut g, 1200);
    assert!(state(&g).controls_sector());
    assert_eq!(state(&g).hold, 0.);
    assert_eq!((g.scores, state(&g).lives), ([2, 0], 19));
}

#[test]
fn only_one_roll_per_majority_wave_and_timeout_restores_the_original_hold() {
    // The global PCG stream for seed 1 gives .422, then .159 (threshold .35).
    let mut g = setup(1);
    take_first(&mut g);
    let [a, b] = goals(&g);
    g.players[0].position = a;
    g.players[2].position = b;
    step(&mut g, 1260);
    g.players[0].hp = 0;
    step(&mut g, 1);
    assert!(!state(&g).wave_checked);
    g.players[2].hp = 0;
    g.players[1].position = a;
    step(&mut g, 60);
    assert!(state(&g).wave_checked);
    assert_eq!(state(&g).phase, Phase::Normal);
    g.players[0].hp = 100;
    step(&mut g, 1);
    g.players[0].hp = 0;
    let before = state(&g).sites;
    let hold = state(&g).hold;
    assert!((hold - 62. * DT).abs() < 1e-10);
    step(&mut g, 1);
    assert_eq!(state(&g).phase, Phase::Counter);
    assert!(state(&g).counter_used);
    assert_eq!(state(&g).sites[0].status, Status::Taking);
    assert_eq!(state(&g).sites[1].progress, 0.);
    assert!(matches!(g.sim.events.last(), Some(Event::Horn)));
    assert_eq!(g.feed[0].message, Message::Horn);
    assert!(state(&g).remaining < 90.);
    // The original f64 countdown has a positive residue after 5400 ticks.
    step(&mut g, 5399);
    assert_eq!(state(&g).phase, Phase::Counter);
    step(&mut g, 1);
    assert_eq!(state(&g).phase, Phase::Normal);
    assert_eq!(state(&g).hold, hold);
    for (actual, expected) in state(&g).sites.iter().zip(before) {
        assert_eq!(actual.progress, expected.progress);
        assert_eq!(actual.status, expected.status);
        assert!(actual.controlled);
    }
    assert_eq!(
        g.feed[0].message,
        Message::Text("Перелом остановлен".into())
    );
    assert_eq!((g.scores, state(&g).lives), ([4, 0], 23));
}

#[test]
fn successful_counter_opens_the_return_gates_without_changing_teams_or_paying_again() {
    let mut g = setup(0);
    take_first(&mut g);
    let [a, b] = goals(&g);
    g.players[0].hp = 0;
    g.players[2].hp = 0;
    g.players[1].position = b;
    step(&mut g, 1200);
    g.players[1].position = a;
    step(&mut g, 1500);
    assert_eq!(state(&g).phase, Phase::Retreat);
    let district = g.arena.district.as_ref().unwrap();
    assert_eq!((district.active, district.previous), (0, Some(1)));
    assert_eq!(
        g.feed[0].message,
        Message::Text("Перелом удался. Отступление".into())
    );
    assert_eq!(g.players[1].team, 1);
    assert_eq!(state(&g).lives, 19);
    g.players[1].position = g.arena.spawn(1, 0).0;
    g.players[0].hp = 100;
    g.players[2].hp = 100;
    step(&mut g, 601);
    take_first(&mut g);
    assert!(state(&g).counter_used);
    assert_eq!((g.scores, state(&g).lives), ([2, 0], 19));
}

#[test]
fn both_teams_reach_both_sites_and_fight_in_every_sector() {
    // Tests/district_bots.gd, with the local player's seat left idle.
    let mut moves = [0; 5];
    for sector in 0..4 {
        let mut g = Training::practice(
            &[],
            Practice {
                bots: 9,
                mode: Mode::Assault,
                ..Default::default()
            },
            1998,
        );
        g.arena.activate(sector, None, None);
        g.teams.as_mut().unwrap().coach.grid.refresh(&g.arena);
        for i in 0..g.players.len() {
            g.spawn(i);
        }
        for _ in 0..300 {
            g.step(Input::default());
        }
        let mut visited = [[false; 2]; 2];
        let (mut alive, mut moving) = (0, 0);
        for _ in 0..1080 {
            g.step(Input::default());
            let map = g.arena.district.as_ref().unwrap();
            if map.active != sector {
                break;
            }
            for (i, p) in g.players.iter().enumerate().skip(1) {
                if p.hp == 0 {
                    continue;
                }
                assert!(
                    map.within(p.position),
                    "sector {sector}, {} at {}",
                    p.id,
                    p.position
                );
                for (j, z) in map.current().zones.iter().enumerate() {
                    visited[p.team as usize][j] |= z.contains(p.position);
                }
                let m = g.motion_for(i).unwrap();
                for (n, used) in moves.iter_mut().zip([
                    m.dash_ticks > 0,
                    m.slide > 0.,
                    m.jumped,
                    m.transit.flight > 0,
                    m.transit.ride.is_some(),
                ]) {
                    *n += i32::from(used);
                }
                alive += 1;
                moving += i32::from(p.velocity.length() > 1.);
            }
        }
        let shots = g.players.iter().map(|p| p.hand.shots).sum::<u32>();
        eprintln!(
            "sector {sector}, {visited:?}, {shots} shots, {moving}/{alive} moving, moves {moves:?}"
        );
        assert_eq!(visited, [[true; 2]; 2]);
        assert!(shots > 0 && moving * 100 > alive * 55);
    }
    assert!(moves.iter().all(|&n| n > 0));
}
