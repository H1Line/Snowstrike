use super::*;
use crate::{arena::Map, net::command::Command, player::Trigger, weapons::Slot};
use glam::{Vec2, vec2, vec3};
use std::f32::consts::PI;

fn pair(mode: Mode, bots: usize) -> Room {
    let mut room = Room::new(
        Practice {
            mode,
            bots,
            ..Default::default()
        },
        781,
    );
    for id in [42, 88] {
        room.join(
            id,
            Registration {
                team: u8::from(id == 88),
                nick: format!("Иней {id}"),
                guns: vec![Gun::Guided, Gun::Icicle, Gun::Polar],
                gadget: Some(Gadget::Turret),
                ammo: vec![
                    Kind::Frag,
                    Kind::Stone,
                    Kind::Healing,
                    Kind::Shard,
                    Kind::Frag,
                ],
            },
            true,
        )
        .unwrap();
    }
    room
}

fn step(room: &mut Room, n: usize) {
    for _ in 0..n {
        room.step();
    }
}

fn command(r: &mut Room, id: i32, input: Input) {
    let p = r
        .game()
        .unwrap()
        .players
        .iter()
        .find(|p| p.id == id)
        .unwrap();
    let c = Command::capture(p, input, r.ack(id).unwrap() + 1, r.tick);
    r.submit(id, &c.encode());
}

#[test]
fn leader_starts_the_current_lobby_only_and_the_match_returns_to_warmup() {
    let mut r = pair(Mode::Deathmatch, 9);
    assert_eq!(r.stage(), Stage::Lobby);
    assert_eq!(r.leader, Some(42));
    assert_eq!(r.game().unwrap().players.len(), 2);
    assert_eq!(
        r.registration(42).unwrap().ammo,
        [Kind::Snow, Kind::Frag, Kind::Stone]
    );
    assert_eq!(r.registration(42).unwrap().guns, [Gun::Icicle, Gun::Guided]);
    assert!(r.join(42, Registration::default(), true).is_err());
    assert!(r.join(-1, Registration::default(), true).is_err());
    assert!(!r.start(88, 0));
    assert!(!r.start(42, 1));
    assert!(r.start(42, 0));
    assert!(!r.start(42, 0));
    assert_eq!(r.serial, 1);
    let g = r.game().unwrap();
    assert_eq!(g.players.len(), 10);
    assert_eq!(totals(&g.players), [5, 5]);
    assert_eq!(g.players[2].id, -1);
    let spot = g.players[1].position;
    for _ in 0..210 {
        command(
            &mut r,
            88,
            Input {
                movement: crate::movement::Movement {
                    wish: Vec2::NEG_Y,
                    ..Default::default()
                },
                ..Default::default()
            },
        );
        r.step();
    }
    let g = r.game().unwrap();
    assert_eq!(g.players[1].position, spot);
    assert_eq!(g.time, 900.);
    assert_eq!(g.rules.preparation, 0.);
    assert_eq!(r.ack(88), Some(210));
    r.step();
    assert!(r.game().unwrap().players[1].position.x < spot.x);
    r.game.as_mut().unwrap().time = DT;
    r.step();
    assert_eq!(r.stage(), Stage::End);
    assert!(!r.warmup(42, 1));
    step(&mut r, 541);
    assert_eq!(r.stage(), Stage::Lobby);
    assert_eq!(r.game().unwrap().players.len(), 2);
    assert!(!r.start(42, 0));
    assert!(r.start(42, 1));
    assert_eq!(r.serial, 2);
    assert!(!r.warmup(42, 1));
    assert!(!r.warmup(88, 2));
    assert!(r.warmup(42, 2));
}

#[test]
fn independent_human_input_and_lobby_deaths_never_count_toward_progress() {
    let mut r = pair(Mode::Deathmatch, 0);
    let g = r.game.as_mut().unwrap();
    for (i, p) in g.players.iter_mut().enumerate() {
        p.position = vec3(3., 0., if i == 0 { -1. } else { 1. });
        p.yaw = if i == 0 { PI } else { 0. };
        p.shield = 0.;
    }
    g.players[0].hp = 10;
    g.players[0].hand.bag[10] = 0;
    for m in &mut r.members {
        m.commands
            .reset(g.players.iter().find(|p| p.id == m.id).unwrap());
    }
    command(
        &mut r,
        88,
        Input {
            fire: Trigger::Tap,
            ..Default::default()
        },
    );
    r.step();
    let g = r.game().unwrap();
    assert_eq!(g.players[1].hand.shots, 1);
    assert_eq!(g.players[0].hp, 0);
    assert_eq!(g.players[0].wait, 2.);
    assert_eq!(g.scores, [0, 0]);
    assert_eq!(g.players[0].deaths, 0);
    assert_eq!(g.players[1].kills, 0);
    step(&mut r, 121);
    let g = r.game().unwrap();
    assert_eq!(g.time, 900.);
    assert_eq!(g.players[0].hp, 100);
    assert_eq!(g.players[0].hand.bag[10], SUPPLY[10]);
    command(
        &mut r,
        88,
        Input {
            slot: Some(Slot::Primary),
            ..Default::default()
        },
    );
    r.step();
    let g = r.game().unwrap();
    assert_eq!(g.players[1].guns.slot, Slot::Primary);
    assert_eq!(g.players[0].guns.slot, Slot::Hands);
    assert!(r.start(42, 0));
    assert_eq!(r.game().unwrap().players[1].guns.slot, Slot::Hands);
}

#[test]
fn player_join_replaces_a_bot_releases_the_flag_and_elects_an_eligible_leader() {
    let mut r = pair(Mode::Capture, 9);
    assert!(r.start(42, 0));
    step(&mut r, 211);
    r.game.as_mut().unwrap().rules.flags[1] = Some(42);
    r.join(129, Registration::default(), false).unwrap();
    let g = r.game().unwrap();
    assert_eq!(g.players.len(), 10);
    assert!(!g.players.iter().any(|p| p.id == -1));
    assert_eq!(totals(&g.players), [5, 5]);
    command(
        &mut r,
        129,
        Input {
            movement: crate::movement::Movement {
                wish: vec2(0., -1.),
                jump_pressed: true,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    r.step();
    assert_eq!(r.ack(129), Some(1));
    assert!(r.leave(42));
    assert_eq!(r.game().unwrap().rules.flags, [None, None]);
    assert_eq!(r.leader, Some(88));
    assert!(r.leave(88));
    assert_eq!(r.leader, None);
    assert_eq!(r.game().unwrap().players[0].id, 129);
    assert!(!r.warmup(129, 1));
    r.join(191, Registration::default(), true).unwrap();
    assert_eq!(r.leader, Some(191));
    step(&mut r, 30);
    assert!(r.leave(191));
    assert!(r.leave(129));
    assert!(r.game().is_none());
    assert_eq!(r.stage(), Stage::Lobby);
    r.join(73, Registration::default(), true).unwrap();
    assert_eq!(r.game().unwrap().players.len(), 1);
}

#[test]
fn freeze_help_belongs_to_the_nearby_player_only() {
    let mut r = pair(Mode::Freeze, 0);
    r.join(
        99,
        Registration {
            team: 1,
            ..Default::default()
        },
        true,
    )
    .unwrap();
    assert!(r.start(42, 0));
    step(&mut r, 210);
    let g = r.game.as_mut().unwrap();
    g.players[1].hp = 0;
    g.players[1].wait = -1.;
    g.players[2].position = g.players[1].position + Vec3::Z;
    for _ in 0..95 {
        command(
            &mut r,
            42,
            Input {
                assist: true,
                ..Default::default()
            },
        );
        r.step();
    }
    assert_eq!(r.game().unwrap().players[1].rescue, 0.);
    for _ in 0..92 {
        command(
            &mut r,
            99,
            Input {
                assist: true,
                ..Default::default()
            },
        );
        r.step();
    }
    assert_eq!(r.game().unwrap().players[1].hp, 100);
}

#[test]
fn late_players_wait_for_the_league_round_or_an_assault_reserve() {
    for mode in [Mode::Assault, Mode::League] {
        let mut r = pair(mode, 0);
        assert!(r.start(42, 0));
        step(&mut r, 301);
        if let Some(a) = &mut r.game.as_mut().unwrap().rules.assault {
            a.lives = 0;
        }
        r.join(
            1001,
            Registration {
                team: 0,
                ..Default::default()
            },
            false,
        )
        .unwrap();
        step(&mut r, 3);
        assert_eq!(r.game().unwrap().players[2].hp, 0);
        let g = r.game.as_mut().unwrap();
        if let Some(a) = &mut g.rules.assault {
            a.lives = 1;
        } else {
            g.rules.intermission = DT;
        }
        r.step();
        assert_eq!(r.game().unwrap().players[2].hp, 100);
    }
}

#[test]
fn mega_prevents_late_join_and_stale_construction_and_resets_the_arena() {
    let mut r = pair(Mode::Mega, 19);
    assert_eq!(r.capacity(), 20);
    assert!(!r.build(88, 0, Action::Wall, 0., 0.));
    assert!(r.start(42, 0));
    assert!(r.join(999, Registration::default(), true).is_err());
    let g = r.game().unwrap();
    assert_eq!(g.arena.map, Map::Outskirts);
    assert_eq!(totals(&g.players), [10, 10]);
    assert_eq!([g.players[0].team, g.players[1].team], [0, 1]);
    assert!(!r.build(88, 1, Action::Wall, 0., 0.));
    step(&mut r, 210);
    r.game.as_mut().unwrap().players[1].position = vec3(0., 0.1, 189.);
    assert!(!r.build(88, 0, Action::Wall, 0., 0.));
    assert!(!r.build(-1, 1, Action::Wall, 0., 0.));
    assert!(!r.build(999, 1, Action::Wall, 0., 0.));
    assert!(r.build(88, 1, Action::Wall, 0., 0.));
    assert_eq!(
        r.game()
            .unwrap()
            .arena
            .outskirts
            .as_ref()
            .unwrap()
            .timber
            .pieces()[0]
            .team,
        Some(1)
    );
    assert!(r.warmup(42, 1));
    assert!(
        r.game()
            .unwrap()
            .arena
            .outskirts
            .as_ref()
            .unwrap()
            .timber
            .pieces()
            .is_empty()
    );
}
