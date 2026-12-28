use glam::{Vec3, vec3};
use snowstrike::{
    DT,
    bots::Difficulty,
    player::Trigger,
    simulation::Event,
    throws::Kind,
    training::{Input, MAX_BOTS, Message, Mode, Practice, Training},
    weapons::Gun,
};

fn practice(bots: usize) -> Training {
    Training::practice(
        &[],
        Practice {
            bots,
            ..Practice::default()
        },
        19898,
    )
}

fn advance(game: &mut Training, ticks: u32) {
    for _ in 0..ticks {
        game.step(Input::default());
        game.update_view(DT as f32);
    }
}

#[test]
fn joined_balances_by_rank_and_uses_the_original_bot_kits() {
    assert_eq!(
        Practice::default(),
        Practice {
            bots: 3,
            team: 0,
            difficulty: Difficulty::Medium,
            map: snowstrike::arena::Map::Park,
            mode: Mode::Deathmatch,
        }
    );
    for team in 0..=1 {
        let g = Training::practice(
            &[],
            Practice {
                bots: MAX_BOTS,
                team,
                ..Practice::default()
            },
            42,
        );
        assert_eq!(g.players.len(), 10);
        assert_eq!(g.players[0].team, team);
        assert_eq!(g.players[1].team, 1 - team);
        assert_eq!(g.players[2].team, 0);
        assert_eq!(g.players[0].nick, "Иней");
        assert_eq!(g.players[1].nick, "Юла");
        assert_eq!(g.players[9].nick, "Шишка");
        assert_eq!(g.players[1].guns.primary, Some(Gun::Blizzard));
        assert_eq!(g.players[2].guns.primary, Some(Gun::Avalanche));
        assert_eq!(g.players[9].guns.backup, Some(Gun::Frost));
        let mut rank = [0; 2];
        for (i, p) in g.players.iter().enumerate() {
            let t = p.team as usize;
            let side = [-1., 1.][t];
            assert_eq!(p.id, if i == 0 { 1 } else { -(i as i32) });
            assert_eq!(
                p.position,
                vec3(23. * side, 0.12, [-5., 5., 0., 7., -7.][rank[t]])
            );
            assert!(p.direction().abs_diff_eq(-side * Vec3::X, 1e-6));
            assert_eq!(p.shield, 1.45);
            assert!(g.motion_for(i).is_some());
            rank[t] += 1;
        }
        assert_eq!(rank, [5, 5]);
    }
}

#[test]
fn bots_run_shoot_and_score_independently_of_rendering_and_pause() {
    let mut rendered = practice(3);
    let mut headless = practice(3);
    let start = rendered.players[1].position;
    advance(&mut rendered, 180);
    let at = rendered.players[1].position;
    assert!(at.distance(start) > 5.);
    let clock = rendered.time;
    rendered.pause(true);
    advance(&mut rendered, 120);
    assert_eq!(rendered.tick, 180);
    assert_eq!(rendered.time, clock);
    assert_eq!(rendered.players[1].position, at);
    rendered.pause(false);
    advance(&mut rendered, 1020);
    for _ in 0..1200 {
        headless.step(Input::default());
    }
    assert_eq!(rendered.tick, 1200);
    assert_eq!(rendered.scores, headless.scores);
    assert!(rendered.scores.iter().all(|&score| score > 0));
    for (p, other) in rendered.players.iter().zip(&headless.players) {
        assert_eq!(p.position, other.position);
        assert_eq!(p.hp, other.hp);
        assert_eq!(p.hand.shots, other.hand.shots);
        assert!(p.id > 0 || p.hand.shots > 0);
    }
    let total = rendered.scores.iter().sum::<u8>();
    assert_eq!(
        u16::from(total),
        rendered.players.iter().map(|p| p.kills).sum::<u16>()
    );
    assert_eq!(
        u16::from(total),
        rendered.players.iter().map(|p| p.deaths).sum::<u16>()
    );
}

#[test]
fn lethal_melee_starts_the_wait_before_the_victims_turn() {
    let mut g = practice(1);
    g.players[0].guns.slot = snowstrike::weapons::Slot::Blade;
    let spawn = g.players[1].position;
    g.players[1].position = g.players[0].position + Vec3::X * 1.7;
    g.players[1].shield = 0.;
    g.players[1].hp = 35;
    g.step(Input {
        fire: Trigger::Tap,
        ..Input::default()
    });
    assert!(matches!(
        g.sim.events.last(),
        Some(Event::Hurt {
            target: -1,
            owner: 1,
            lethal: true,
            ..
        })
    ));
    assert_eq!(g.players[1].wait, 3. - DT);
    assert_eq!(g.scores, [1, 0]);
    assert_eq!(g.players[0].kills, 1);
    assert_eq!(g.players[1].deaths, 1);
    assert_eq!(
        g.feed[0].message,
        Message::Elimination {
            owner: Some(0),
            victim: 1
        }
    );
    assert_eq!(g.eliminations, [(1, 0.)]);
    advance(&mut g, 179);
    assert_eq!(g.players[1].hp, 0);
    assert!(g.eliminations.is_empty() && g.feed.is_empty());
    advance(&mut g, 1);
    let p = &g.players[1];
    assert_eq!(p.position, spawn);
    assert_eq!((p.hp, p.deaths, p.shield), (100, 1, 1.45));
    assert_eq!(p.guns.primary, Some(Gun::Blizzard));
}

#[test]
fn spectator_cycles_living_allies_by_id_and_returns_on_respawn() {
    let mut g = practice(9);
    let spawn = g.players[0].position;
    g.players[0].hp = 3;
    g.players[0].lemon = 1.1;
    g.players[0].lemon_owner = -1;
    advance(&mut g, 60);
    assert_eq!(g.scores, [0, 1]);
    assert_eq!((g.players[0].hp, g.players[0].wait), (0, 3.));
    assert_eq!(g.players[1].kills, 1);
    assert_eq!(g.focus(), 8);
    assert!(g.view.camera.eye.distance(g.viewer().eye()) < 0.1);
    g.select_ally(-1);
    assert_eq!(g.focus(), 2);
    g.players[8].hp = 0;
    g.select_ally(1);
    assert_eq!(g.focus(), 6);
    g.players[6].hp = 0;
    g.select_ally(0);
    assert_eq!(g.focus(), 4);
    advance(&mut g, 181);
    assert_eq!(g.focus(), 0);
    assert_eq!(g.viewer().hp, 100);
    assert_eq!(g.viewer().position, spawn);
    assert_eq!(g.viewer().deaths, 1);
    assert!(g.view.camera.eye.distance(g.viewer().eye()) < 0.1);
}

#[test]
fn no_ally_keeps_the_camera_above_the_local_player() {
    for n in 0..=1 {
        let mut g = practice(n);
        g.players[0].position.y = -7.;
        advance(&mut g, 1);
        assert!(matches!(
            g.feed[0].message,
            Message::Elimination { owner: None, .. }
        ));
        assert_eq!(g.scores, [0, 1]);
        g.select_ally(1);
        assert_eq!(g.focus(), 0);
        assert_eq!(g.view.camera.eye.y, g.players[0].position.y + 2.35);
        assert!(g.players.iter().all(|p| p.kills == 0));
    }
}

#[test]
fn final_score_uses_the_entire_tick_and_restart_restores_the_kit() {
    let setup = Practice {
        bots: 1,
        team: 1,
        difficulty: Difficulty::Expert,
        ..Default::default()
    };
    let mut g = Training::practice(&[Kind::Stone], setup, 42);
    g.players[0].nick = "Снег".into();
    g.players[0].hand.bag[Kind::Stone as usize] = 0;
    g.settings.volume = 13;
    g.scores = [24, 24];
    for p in &mut g.players {
        p.position.y = -7.;
    }
    advance(&mut g, 1);
    assert_eq!(g.scores, [25, 25]);
    assert!(g.finished());
    assert_eq!(g.winner(), None);
    let clock = g.time;
    advance(&mut g, 539);
    assert_eq!(g.time, clock);
    assert_eq!(g.tick, 1);
    advance(&mut g, 1);
    assert!(!g.finished());
    assert_eq!(g.time, 900.);
    assert_eq!(g.scores, [0, 0]);
    assert_eq!(g.players.len(), 2);
    assert_eq!(g.players[0].team, 1);
    assert_eq!(g.players[0].nick, "Снег");
    assert_eq!(g.players[0].hand.bag[Kind::Stone as usize], 2);
    assert_eq!(g.settings.volume, 13);
    assert!(g.feed.is_empty());
}

#[test]
fn timer_or_either_team_reaching_25_decides_the_match() {
    for (scores, time, winner) in [
        ([25, 21], 300., Some(0)),
        ([22, 25], 300., Some(1)),
        ([3, 1], DT, Some(0)),
        ([1, 3], DT, Some(1)),
        ([0, 0], DT, None),
    ] {
        let mut g = practice(0);
        g.scores = scores;
        g.time = time;
        advance(&mut g, 1);
        assert!(g.finished());
        assert_eq!(g.winner(), winner);
    }
}

#[test]
fn idle_training_reaches_the_score_limit_at_every_difficulty() {
    for difficulty in [Difficulty::Easy, Difficulty::Medium, Difficulty::Expert] {
        for bots in [1, 3, MAX_BOTS] {
            let setup = Practice {
                bots,
                difficulty,
                team: 0,
                ..Default::default()
            };
            let mut g = Training::practice(&[], setup, 19898);
            while !g.finished() && g.tick <= 54000 {
                g.step(Input::default());
                for p in &g.players {
                    assert!(p.position.is_finite() && p.velocity.is_finite());
                    assert!(p.position.x.abs() <= 30. && p.position.z.abs() <= 21.);
                }
            }
            assert!(g.finished() && g.time > 0., "{setup:?} {:?}", g.scores);
            for team in 0..=1 {
                let side = || g.players.iter().filter(|p| p.team as usize == team);
                assert_eq!(
                    side().map(|p| p.kills).sum::<u16>(),
                    u16::from(g.scores[team])
                );
                assert_eq!(
                    side().map(|p| p.deaths).sum::<u16>(),
                    u16::from(g.scores[1 - team])
                );
            }
        }
    }
}
