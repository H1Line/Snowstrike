use super::*;
use crate::interface::{Action, Controls};
use glam::{Vec3, vec3};
use snowstrike::{
    player::Trigger,
    training::{
        Mode, Practice,
        mega::{Product, supply::Package},
    },
};

const START: Vec3 = vec3(0., 0.1, 189.);

fn game() -> Training {
    let mut g = Training::practice(
        &[],
        Practice {
            mode: Mode::Mega,
            ..Default::default()
        },
        23,
    );
    g.players[0].respawn(START, 0.);
    g
}

fn press(c: &mut Controls, g: &mut Training, key: Button) {
    c.button(g, key, true);
    c.button(g, key, false);
}

fn click(c: &mut Controls, g: &mut Training, at: Vec2) {
    c.ui.hover(g, at);
    press(c, g, LeftMouse);
}

fn supply(g: &Training) -> &Supply {
    &g.rules.mega.as_ref().unwrap().supply
}

#[test]
fn tablet_rotates_models_counts_orders_and_never_queues_movement_or_a_throw() {
    let mut g = game();
    let mut c = Controls::default();
    g.players[0].heals = 7;
    g.players[0].hand.wind = 24;
    c.button(&mut g, Key(KeyW), true);
    press(&mut c, &mut g, Key(KeyI));
    assert_eq!(c.ui.delivery.screen, Screen::Tablet);
    assert!(!g.paused);
    assert_eq!(g.players[0].hand.wind, 0);
    assert_eq!(c.ui.delivery.slide, 640.);
    c.motion(&mut g, vec2(11., 9.));
    let input = c.sample(&g);
    assert_eq!(input.look, Vec2::ZERO);
    assert_eq!(input.movement.wish, Vec2::ZERO);
    assert_eq!(input.fire, Trigger::Cancel);
    g.step(input);
    assert_eq!(g.tick, 1);
    g.update_view(0.35);
    c.ui.delivery.update(&g);
    assert_eq!(c.ui.delivery.slide, 0.);
    let buy = vec2(880., 499.);
    click(&mut c, &mut g, buy);
    assert!(c.ui.delivery.open());
    assert!(supply(&g).orders.is_empty());
    let angles = c.ui.delivery.angles;
    c.ui.hover(&mut g, vec2(492., 326.));
    c.button(&mut g, LeftMouse, true);
    c.ui.hover(&mut g, vec2(592., 326.));
    c.button(&mut g, LeftMouse, false);
    assert_eq!(c.ui.delivery.selected, 1);
    assert_eq!(c.ui.delivery.angles, [angles[0], angles[1] + 1.5]);
    c.scroll(&mut g, 1.);
    assert_eq!(c.ui.delivery.angles[1], angles[1] + 1.5 - 0.29);
    for _ in 0..4 {
        click(&mut c, &mut g, vec2(865., 431.));
    }
    assert_eq!(c.ui.delivery.count, 3);
    click(&mut c, &mut g, buy);
    assert!(c.ui.delivery.open());
    for _ in 0..2 {
        click(&mut c, &mut g, vec2(761., 430.));
    }
    click(&mut c, &mut g, buy);
    assert!(!c.ui.delivery.open());
    assert_eq!(supply(&g).balance(1), 0);
    assert_eq!(supply(&g).flights(1).count(), 1);
    assert_eq!(c.sample(&g).fire, Trigger::Up);
    g.time = 40.;
    g.step(c.sample(&g));
    c.ui.bindings
        .swap(Action::Use as usize, Action::Assist as usize);
    press(&mut c, &mut g, Key(KeyE));
    assert_eq!(g.players[0].heals, 8);
    assert!(supply(&g).orders.is_empty());
    assert!(!c.sample(&g).movement.grab_pressed);
}

#[test]
fn placement_and_map_respect_cancelling_cooldown_and_distance() {
    let mut g = game();
    let mut c = Controls::default();
    g.rules.mega.as_mut().unwrap().supply.orders.push(Package {
        id: 1,
        owner: 1,
        team: 0,
        product: Product::Salvo,
        stage: Stage::Box,
        position: START,
        origin: Vec3::ZERO,
        duration: 20.,
        time: 0.,
        charges: 2,
    });
    press(&mut c, &mut g, Key(KeyF));
    assert_eq!(supply(&g).launcher(1).unwrap().stage, Stage::Bag);
    press(&mut c, &mut g, Key(Digit6));
    assert!(c.ui.delivery.placing);
    c.right_mouse(&mut g, true);
    assert!(!c.ui.delivery.placing && !g.view.aiming);
    press(&mut c, &mut g, Key(Digit6));
    press(&mut c, &mut g, Key(Escape));
    assert!(!c.ui.delivery.placing && !g.paused);
    press(&mut c, &mut g, Key(Digit6));
    press(&mut c, &mut g, LeftMouse);
    assert_eq!(supply(&g).launcher(1).unwrap().stage, Stage::Ready);
    assert_eq!(c.sample(&g).fire, Trigger::Up);
    press(&mut c, &mut g, Key(KeyF));
    assert_eq!(c.ui.delivery.screen, Screen::Target);
    click(&mut c, &mut g, vec2(730., 615.));
    assert!(!c.ui.delivery.open());
    assert!(supply(&g).shots.is_empty());
    press(&mut c, &mut g, Key(KeyF));
    click(&mut c, &mut g, MAP_CENTER + vec2(-128., 64.));
    assert_eq!(supply(&g).shots.len(), 1);
    let at = supply(&g).shots[0].aim;
    assert!((at.x + 105.).abs() < 0.001 && (at.z - 52.5).abs() < 0.001);
    assert!(!c.ui.delivery.open());
    press(&mut c, &mut g, Key(KeyF));
    click(&mut c, &mut g, MAP_CENTER);
    assert_eq!(supply(&g).shots.len(), 1);
    assert!(c.ui.delivery.open());
    g.players[0].position.x += 8.;
    c.ui.delivery.update(&g);
    assert!(!c.ui.delivery.open());
    assert_eq!(c.sample(&g).fire, Trigger::Up);
}

#[test]
fn escape_and_death_return_to_the_match_and_other_modes_keep_their_bindings() {
    let mut c = Controls::default();
    let mut g = game();
    press(&mut c, &mut g, Key(KeyI));
    press(&mut c, &mut g, Key(Escape));
    assert!(!c.ui.delivery.open() && !g.paused);
    press(&mut c, &mut g, Key(KeyI));
    g.players[0].hp = 0;
    c.ui.delivery.update(&g);
    assert!(!c.ui.delivery.open());
    let mut lane = Training::new(&[], false);
    c.ui.bindings[Action::Heal as usize] = Key(KeyI);
    press(&mut c, &mut lane, Key(KeyI));
    assert!(c.sample(&lane).heal);
    assert!(!c.ui.delivery.open());
}
