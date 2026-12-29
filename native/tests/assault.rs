//! Offline equivalents of Tests/assault.gd using the actual Neighbourhood sites.
use glam::{Vec2, Vec3};
use snowstrike::{
    DT,
    arena::{Map, district::District},
    bots::Grid,
    movement::Movement,
    player::Trigger,
    throws::Kind,
    training::{
        AUTO_TEAM, Input, Mode, Practice, Training,
        assault::{Assault, Phase, Status},
    },
};

fn game(team: u8, bots: usize, seed: u64) -> Training {
    Training::practice(
        &[Kind::Ice],
        Practice {
            mode: Mode::Assault,
            team,
            bots,
            ..Default::default()
        },
        seed,
    )
}

fn advance(g: &mut Training, ticks: usize) {
    for _ in 0..ticks {
        g.step(Input::default());
    }
}

fn district(g: &Training) -> &District {
    g.arena.district.as_deref().unwrap()
}

fn assault(g: &Training) -> &Assault {
    g.rules.assault.as_ref().unwrap()
}

// Use a navigable cell inside the zone so movement and collision run normally.
fn stand_on(g: &mut Training, site: usize) {
    let area = district(g).current().zones[site];
    let cell = Grid::training(&g.arena).nearest(area.center);
    let at = Vec3::new(cell.x as f32, 0.02, cell.y as f32);
    assert!(area.contains(at));
    g.players[0].position = at;
    g.players[0].velocity = Vec3::ZERO;
    g.motion = Default::default();
}

#[test]
fn preparation_freezes_inputs_then_both_sides_spawn_at_ranked_markers() {
    for team in 0..=1 {
        let mut g = game(team, 9, 19898);
        assert_eq!(g.arena.map, Map::District);
        assert_eq!(g.players[0].team, team);
        assert_eq!(g.time, 0.);
        assert_eq!(g.rules.preparation, 5.);
        assert_eq!(assault(&g).lives, 15);
        assert_eq!(assault(&g).entry, 15);
        for _ in 0..299 {
            g.step(Input {
                movement: Movement {
                    wish: Vec2::NEG_Y,
                    jump: true,
                    ..Default::default()
                },
                fire: Trigger::Held,
                ..Default::default()
            });
        }
        assert_eq!(assault(&g).phase, Phase::Preparation);
        advance(&mut g, 1);
        assert_eq!(assault(&g).phase, Phase::Normal);
        assert_eq!(g.rules.preparation, 0.);
        let mut rank = [0; 2];
        for p in &g.players {
            let i = p.team as usize;
            assert_eq!(
                (p.position, p.yaw),
                district(&g).current().spawn(p.team, rank[i])
            );
            assert_eq!((p.hand.shots, p.hand.wind), (0, 0));
            rank[i] += 1;
        }
        assert_eq!(rank, [5, 5]);
        advance(&mut g, 1);
        assert!(!g.finished());
        assert_eq!(g.time, 0.);
    }
    assert_eq!(game(AUTO_TEAM, 0, 0).players[0].team, 1);
    assert_eq!(game(AUTO_TEAM, 0, 2).players[0].team, 0);
}

#[test]
fn both_bastions_win_after_four_sectors_and_restart_restores_reserves() {
    let mut g = game(0, 0, 7);
    advance(&mut g, 300);
    g.players[0].hand.bag[1] = 9;
    for sector in 0..4 {
        assert_eq!(district(&g).active, sector);
        assert_eq!(assault(&g).phase, Phase::Normal);
        for (n, site) in [1, 0].into_iter().enumerate() {
            stand_on(&mut g, site);
            advance(&mut g, 1199);
            let current = assault(&g).sites[site];
            assert_eq!(current.status, Status::Taking);
            assert!((current.progress - 1199. / 1200.).abs() < 1e-10);
            advance(&mut g, 1);
            let current = assault(&g).sites[site];
            assert!(current.controlled && current.progress == 1.);
            assert_eq!(assault(&g).hold, 0.);
            let points = 2 * sector + n as u8 + 1;
            assert_eq!(g.scores, [points, 0]);
            assert_eq!(assault(&g).lives, 15 + points.min(6) * 2);
        }
        advance(&mut g, 299);
        assert_eq!(district(&g).active, sector);
        assert!(!g.finished());
        advance(&mut g, 1);
        assert_eq!(g.players[0].hand.bag[1], 9);
        if sector < 3 {
            assert_eq!(assault(&g).phase, Phase::Advance);
            assert_eq!(district(&g).previous, Some(sector));
            assert_eq!(assault(&g).remaining, 10.);
            assert_eq!(district(&g).gates.iter().filter(|g| g.open).count(), 3);
            // During the transition the next objective cannot be taken yet.
            stand_on(&mut g, 0);
            advance(&mut g, 600);
            assert!(assault(&g).sites.iter().all(|s| s.progress == 0.));
            assert_eq!(district(&g).evacuating, Some(sector));
            g.players[0].position = g.arena.spawn(0, 0).0;
            advance(&mut g, 1);
            assert!(district(&g).gates.iter().all(|g| !g.open));
            assert!(assault(&g).sites.iter().all(|s| s.progress == 0.));
        }
    }
    assert_eq!(g.winner(), Some(0));
    assert_eq!(g.scores, [8, 0]);
    assert_eq!(g.time, 0.);
    assert_eq!(assault(&g).lives, 27);
    g.update_view(DT as f32);
    assert!(g.ceremony.is_some());
    advance(&mut g, 540);
    assert!(!g.finished());
    assert_eq!(g.rules.mode, Mode::Assault);
    assert_eq!(district(&g).active, 0);
    assert_eq!(g.scores, [0; 2]);
    assert_eq!(assault(&g).lives, 15);
    assert_eq!(assault(&g).phase, Phase::Preparation);
    assert_eq!(g.players[0].hand.bag[1], 16);
}

#[test]
fn only_actual_attack_respawns_cost_lives_and_exhaustion_overrides_points() {
    let mut g = game(0, 2, 13);
    advance(&mut g, 300);
    for p in &mut g.players {
        p.hp = 0;
        p.wait = DT;
    }
    g.rules.assault.as_mut().unwrap().lives = 1;
    advance(&mut g, 1);
    assert_eq!(g.players[0].hp, 100);
    assert_eq!(g.players[1].hp, 100);
    assert_eq!(g.players[2].hp, 0);
    assert_eq!(g.players[2].wait, 0.001);
    assert_eq!(assault(&g).spent, 1);
    assert_eq!(assault(&g).lives, 0);
    assert!(!g.finished());

    stand_on(&mut g, 1);
    g.rules.assault.as_mut().unwrap().sites[1].progress = 1199. / 1200.;
    advance(&mut g, 1);
    assert_eq!(assault(&g).lives, 2);
    assert_eq!(g.players[2].hp, 0);
    advance(&mut g, 1);
    assert_eq!(g.players[2].hp, 100);
    assert_eq!(g.players[2].position, district(&g).current().spawn(0, 1).0);
    assert_eq!(assault(&g).spent, 2);
    assert_eq!(assault(&g).lives, 1);
    g.players[2].hp = 0;
    g.players[2].wait = DT;
    advance(&mut g, 1);
    assert_eq!(assault(&g).lives, 0);
    for p in &mut g.players {
        if p.team == 0 {
            p.hp = 0;
            p.wait = 3.;
        }
    }
    advance(&mut g, 1);
    assert_eq!(g.scores, [1, 0]);
    assert_eq!(g.winner(), Some(1));
}

#[test]
fn stragglers_have_ten_seconds_then_take_damage_and_respawn_ahead() {
    let mut g = game(0, 0, 17);
    advance(&mut g, 300);
    let s = g.rules.assault.as_mut().unwrap();
    for site in &mut s.sites {
        site.controlled = true;
        site.progress = 1.;
    }
    s.hold = 5. - DT;
    advance(&mut g, 1);
    assert_eq!(district(&g).active, 1);
    advance(&mut g, 600);
    let pos = g.players[0].position;
    assert!(district(&g).outside(pos));
    assert_eq!(g.players[0].hp, 100);
    advance(&mut g, 1);
    assert_eq!(g.players[0].hp, 90);
    assert!(g.players[0].position.distance(pos) < 0.1);
    advance(&mut g, 59);
    assert_eq!(g.players[0].hp, 90);
    advance(&mut g, 1);
    assert_eq!(g.players[0].hp, 80);
    advance(&mut g, 480);
    assert_eq!(g.players[0].hp, 0);
    assert_eq!(g.players[0].deaths, 1);
    assert_eq!(g.players[0].wait, 3.);
    assert_eq!(district(&g).evacuating, None);
    assert_eq!(assault(&g).lives, 15);
    advance(&mut g, 181);
    assert_eq!(g.players[0].position, district(&g).current().spawn(0, 0).0);
    assert_eq!(g.players[0].outside_ticks, 0);
    assert_eq!(assault(&g).lives, 14);
    assert_eq!(assault(&g).spent, 1);
}

#[test]
fn transfer_can_swap_across_an_open_gate_but_cannot_reenter_an_evacuating_sector() {
    for (previous, exit, swap) in [(Some(0), None, true), (None, Some(0), false)] {
        let mut g = game(0, 1, 21);
        g.arena.activate(1, previous, exit);
        let door = district(&g).gates[0].block;
        let center = g.arena.blocks[door].center.with_y(0.04);
        let positions = [center + Vec3::X * 2., center - Vec3::X * 2.];
        for (p, at) in g.players.iter_mut().zip(positions) {
            p.position = at;
            p.shield = 0.;
        }
        let p = &mut g.players[0];
        p.yaw = std::f32::consts::FRAC_PI_2;
        p.hand.kind = Kind::Transfer;
        p.hand.bag[Kind::Transfer as usize] = 1;
        g.sim.balls.push(p.throw_tick(Trigger::Tap).unwrap());
        for _ in 0..3 {
            g.sim.step(&mut g.arena, &mut g.players);
        }
        assert!(g.sim.balls.is_empty());
        assert_eq!(g.players[0].position, positions[usize::from(swap)]);
        assert_eq!(g.players[1].position, positions[usize::from(!swap)]);
    }
}

fn full_match(team: u8, seed: u64) -> Training {
    let mut g = game(team, 9, seed);
    for _ in 0..74000 {
        g.step(Input::default());
        if g.finished() {
            break;
        }
    }
    let s = assault(&g);
    eprintln!(
        "tick {}, winner {:?}, sector {}, score {:?}, reserve {}",
        g.tick,
        g.winner(),
        district(&g).active,
        g.scores,
        s.lives
    );
    assert!(g.finished());
    assert!(g.players.iter().all(|p| p.position.is_finite()));
    assert!(g.players[1..].iter().all(|p| p.hand.shots > 0));
    match g.winner() {
        Some(0) => {
            assert_eq!(district(&g).active, 3);
            assert_eq!(g.scores, [8, 0]);
        }
        Some(1) => {
            assert_eq!(s.lives, 0);
            assert!(g.players.iter().all(|p| p.team != 0 || p.hp == 0));
        }
        _ => panic!("assault must end with a winner"),
    }
    g
}

#[test]
fn full_practice_matches_finish_with_nine_bots_and_either_player_side() {
    full_match(0, 19898);
    // With the local player defending, check the bot advance through
    // multiple sectors as well as an end-of-match restart.
    let mut g = full_match(1, 1998);
    assert!(district(&g).active > 0);
    advance(&mut g, 540);
    assert_eq!(district(&g).active, 0);
    assert_eq!(g.players[0].team, 1);
    assert_eq!(g.players.len(), 10);
    assert!(g.players.iter().all(|p| p.hp == 100));
    assert_eq!(assault(&g).lives, 15);
    assert_eq!(assault(&g).phase, Phase::Preparation);
}
