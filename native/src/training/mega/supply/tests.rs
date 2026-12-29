//! Companion scenarios for Tests/supply.gd. Advance only the match systems under test.
use super::{Request::*, *};
use crate::{
    arena::{Block, Surface},
    training::{Input, Message, Mode, Practice, Training},
};
use glam::vec2;

const SPAWN: Vec3 = vec3(0., 0.1, 189.);
const TARGET: Vec2 = vec2(0., 195.);

fn game() -> Training {
    let mut g = Training::practice(
        &[],
        Practice {
            mode: Mode::Mega,
            bots: 3,
            ..Default::default()
        },
        19898,
    );
    g.players[0].respawn(SPAWN, 0.);
    g
}

fn supply(g: &Training) -> &Supply {
    &g.rules.mega.as_ref().unwrap().supply
}

fn state(g: &mut Training) -> &mut Supply {
    &mut g.rules.mega.as_mut().unwrap().supply
}

fn damage(g: &mut Training, owner: i32, amount: u8) {
    g.sim.hurt(&mut g.players[1], amount, owner, false);
    let hurt = g.sim.events.pop().unwrap();
    g.feedback(hurt);
}

fn order(g: &Training) -> Package {
    *supply(g).launcher(1).unwrap()
}

fn deliver(g: &mut Training) {
    *state(g).funds(1) += 80;
    assert!(g.supply_request(0, Buy));
    g.time = 40.;
    g.supply_tick();
    assert!(g.supply_request(0, Unpack));
    assert_eq!(order(g).stage, Stage::Bag);
}

#[test]
fn rewards_count_only_opponents_and_recent_contributors_once_per_life() {
    let mut g = game();
    assert!(!g.supply_request(0, Buy));
    assert_eq!(supply(&g).balance(1), 20);
    damage(&mut g, -2, 30);
    damage(&mut g, 1, 70);
    assert_eq!(supply(&g).balance(1), 60);
    assert_eq!(supply(&g).balance(-2), 35);
    let player = &g.players[0];
    let s = &mut g.rules.mega.as_mut().unwrap().supply;
    s.destroyed(player, 0);
    assert_eq!(s.balance(1), 60);
    for _ in 0..9 {
        s.destroyed(player, 1);
    }
    assert_eq!(s.balance(1), 90);
    g.players[1].respawn(SPAWN, 0.);
    damage(&mut g, -2, 24);
    damage(&mut g, 1, 76);
    assert_eq!(supply(&g).balance(1), 130);
    assert_eq!(supply(&g).balance(-2), 35);
    g.players[1].respawn(SPAWN, 0.);
    damage(&mut g, 1, 25);
    damage(&mut g, -3, 25);
    g.time = 10.01;
    damage(&mut g, 1, 12);
    damage(&mut g, -2, 12);
    g.time += 10.;
    damage(&mut g, -2, 13);
    damage(&mut g, 0, 13);
    assert_eq!(supply(&g).balance(1), 130);
    assert_eq!(supply(&g).balance(-2), 50);
    assert_eq!(supply(&g).balance(-3), 20);
    assert!(supply(&g).assists.is_empty());
}

#[test]
fn salvo_follows_the_buyer_then_allows_two_aimed_shots_and_no_repurchase() {
    let mut g = game();
    *state(&mut g).funds(1) = 130;
    g.time = 1.;
    assert!(g.supply_request(0, Buy));
    assert_eq!(supply(&g).balance(1), 30);
    assert_eq!(order(&g).stage, Stage::Flight);
    assert!((15.0..=35.0).contains(&order(&g).duration));
    g.time = 3.;
    assert!(!g.supply_request(0, Unpack));
    g.players[0].position.x = 2.;
    g.time = 40.;
    g.supply_tick();
    assert_eq!(order(&g).position, g.players[0].position);
    assert_eq!(order(&g).stage, Stage::Box);
    g.players[0].position.x = 20.;
    assert!(!g.supply_request(0, Unpack));
    g.players[0].position.x = 0.;
    g.time = 41.;
    assert!(g.supply_request(0, Unpack));
    assert_eq!(order(&g).stage, Stage::Bag);
    let original = order(&g);
    for id in [-1, -3] {
        state(&mut g).orders.push(Package {
            id: (1 - id) as u32,
            owner: id,
            stage: Stage::Ready,
            position: vec3(id as f32 * 12., 0., 180.),
            ..original
        });
    }
    assert!(!g.supply_request(0, Place(0.)));
    assert_eq!(g.feed[0].message, Message::Delivery(Delivery::TeamFull));
    state(&mut g).orders[2].stage = Stage::Spent;
    g.time = 43.;
    assert!(g.supply_request(0, Place(0.)));
    assert_eq!(order(&g).stage, Stage::Ready);
    assert_eq!(supply(&g).active(0), 2);
    assert!(order(&g).position.distance(vec3(0., 0., 186.35)) < 0.001);
    g.players[1].respawn(vec3(0., 0.1, 195.), 0.);
    g.players[1].shield = 0.;
    g.players[2].respawn(vec3(1., 0.1, 195.), 0.);
    g.players[2].shield = 0.;
    g.players[3].respawn(vec3(2., 0.1, 195.), 0.);
    g.players[0].shield = 0.;
    g.time = 44.;
    assert!(!g.supply_request(0, Fire(vec2(f32::INFINITY, 0.))));
    assert!(!g.supply_request(0, Fire(vec2(211., 0.))));
    g.time = 45.;
    assert!(g.supply_request(0, Fire(TARGET)));
    assert_eq!(supply(&g).shots.len(), 1);
    g.time = 45. + FUSE - 0.001;
    g.supply_tick();
    assert_eq!(g.players[1].hp, 100);
    g.time = 45. + FUSE;
    g.step(Input::default());
    assert_eq!(
        g.players.iter().map(|p| p.hp).collect::<Vec<_>>(),
        [100, 0, 100, 100]
    );
    assert_eq!(g.players[1].deaths, 1);
    assert!(g.players[1].wait > 2.98 && g.players[1].wait < 3.);
    assert_eq!(g.players[0].kills, 1);
    assert_eq!(supply(&g).balance(1), 70);
    assert_eq!(order(&g).charges, 1);
    assert!(supply(&g).shots.is_empty());
    assert!(
        g.sim
            .events
            .iter()
            .any(|e| matches!(e, Event::Salvo { team: 0, .. }))
    );
    g.time = 74.99;
    assert!(!g.supply_request(0, Fire(TARGET)));
    g.time = 75.2;
    assert!(g.supply_request(0, Fire(TARGET)));
    assert_eq!(order(&g).stage, Stage::Spent);
    assert_eq!(supply(&g).active(0), 1);
    g.time = 110.;
    g.supply_tick();
    *state(&mut g).funds(1) += 100;
    assert!(!g.supply_request(0, Buy));
    assert_eq!(supply(&g).balance(1), 170);
    g.restart();
    assert!(supply(&g).orders.is_empty());
    assert!(supply(&g).wallet.is_empty());
    assert!(supply(&g).shots.is_empty());
}

#[test]
fn two_paid_healing_drones_reserve_space_and_refund_unused_charges() {
    let mut g = game();
    g.players[0].heals = 2;
    *state(&mut g).funds(1) = 200;
    assert!(!g.supply_request(0, BuyHeal(4)));
    for i in 0..3 {
        g.time += 1.;
        assert_eq!(g.supply_request(0, BuyHeal(3)), i < 2);
    }
    assert_eq!(supply(&g).flights(1).count(), 2);
    assert_eq!(supply(&g).balance(1), 80);
    assert_eq!(supply(&g).heal_limit(&g.players[0]), 2);
    g.time += 36.;
    g.players[0].position.x = 7.;
    g.supply_tick();
    assert_eq!(supply(&g).flights(1).count(), 0);
    assert_eq!(
        supply(&g).closest_box(&g.players[0]).unwrap().position,
        g.players[0].position
    );
    assert_eq!(g.feed[0].count, 2);
    assert!(!g.supply_request(0, BuyHeal(3)));
    for _ in 0..2 {
        g.time += 1.;
        assert!(g.supply_request(0, Unpack));
    }
    assert_eq!(g.players[0].heals, 8);
    assert!(supply(&g).orders.is_empty());
    assert!(g.supply_request(0, BuyHeal(2)));
    g.players[0].hp = 0;
    g.players[0].wait = 1.;
    g.time += 36.;
    g.supply_tick();
    assert_eq!(supply(&g).flights(1).count(), 1);
    assert!(!g.supply_request(0, Unpack));
    g.players[0].respawn(SPAWN, 0.);
    g.supply_tick();
    assert!(g.supply_request(0, Unpack));
    assert_eq!(g.players[0].heals, 10);
    assert_eq!(supply(&g).balance(1), 80);
    g.players[0].heals = 9;
    g.time += 1.;
    assert!(g.supply_request(0, BuyHeal(1)));
    g.players[0].hp = 0;
    g.players[0].wait = -1.;
    g.supply_tick();
    assert!(supply(&g).orders.is_empty());
}

#[test]
fn placement_rejects_bad_ground_and_firing_checks_the_sky_and_cover_again() {
    let mut g = game();
    deliver(&mut g);
    assert!(!g.supply_request(0, Place(f32::NAN)));
    let roof = Block::solid(vec3(0., 5., 186.), vec3(3., 0.2, 3.), Surface::Snow);
    g.arena.blocks.push(roof);
    assert!(!g.supply_request(0, Place(0.)));
    assert_eq!(g.feed[0].message, Message::Delivery(Delivery::NoSite));
    g.arena.blocks.pop();
    for at in [
        vec3(0., 0.1, 162.65),
        vec3(0., 0.1, -207.),
        vec3(0., 4., 189.),
    ] {
        g.players[0].position = at;
        g.time += 0.2;
        assert!(!g.supply_request(0, Place(0.)));
    }
    g.players[0].position = SPAWN;
    g.time += 0.2;
    assert!(g.supply_request(0, Place(0.)));
    g.arena.blocks.push(roof);
    assert!(!g.supply_request(0, Fire(TARGET)));
    assert_eq!(g.feed[0].message, Message::Delivery(Delivery::Covered));
    g.arena.blocks.pop();
    g.time += 0.2;
    assert!(g.supply_request(0, Fire(TARGET)));
    g.players[1].respawn(vec3(4., 0.1, 195.), 0.);
    g.players[3].respawn(vec3(-4., 0.1, 195.), 0.);
    g.players[1].shield = 0.;
    g.players[3].shield = 0.;
    g.arena.blocks.push(Block::solid(
        vec3(2., 1., 195.),
        vec3(0.2, 2., 2.),
        Surface::Ice,
    ));
    g.time += FUSE;
    g.supply_tick();
    assert_eq!(g.players[1].hp, 100);
    assert_eq!(g.players[3].hp, 33);
}
