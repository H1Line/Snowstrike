//! Same swap, respawn and reset sequence as Tests/loot.gd.
use glam::vec3;
use snowstrike::{
    player::Trigger,
    training::{Input, Mode, Practice, Training},
    weapons::{Arsenal, Gadget, Gun, Slot},
};

fn spend(g: &mut Training, index: usize, shots: u8) {
    g.players[index].guns.slot = Slot::Primary;
    for _ in 0..shots {
        g.players[index].hand.cooldown = 0.;
        g.sim.launch(&g.arena, &mut g.players, index, Trigger::Tap);
    }
    g.sim.balls.clear();
}

#[test]
fn only_final_deaths_drop_both_guns_and_swapping_keeps_the_magazine() {
    let mut g = Training::practice(
        &[],
        Practice {
            mode: Mode::Mega,
            bots: 3,
            ..Default::default()
        },
        19898,
    );
    let at = vec3(0., 0.1, 186.);
    g.players[1].guns = Arsenal::new(Gun::Polar, Gun::Flurry).with_gadget(Some(Gadget::Turret));
    spend(&mut g, 1, 2);
    g.time = 130.;
    for death in 1..=4 {
        g.players[1].respawn(at, 0.);
        g.players[1].hp = 4;
        g.step(Input::default());
        assert_eq!(g.players[1].deaths, death);
        let loot = &g.rules.mega.as_ref().unwrap().loot;
        assert_eq!(loot.items.len(), if death <= 3 { 0 } else { 2 });
    }
    for _ in 0..90 {
        g.step(Input::default());
    }
    let loot = &g.rules.mega.as_ref().unwrap().loot;
    assert_eq!((loot.items[0].gun, loot.items[0].rounds), (Gun::Polar, 2));
    assert_eq!(loot.items[1].gun, Gun::Flurry);
    for gun in &loot.items {
        assert!((gun.position.y - 0.42).abs() < 0.001);
    }
    g.players[0].guns = Arsenal::from_guns([Gun::Blizzard]).with_gadget(Some(Gadget::Turret));
    g.players[0].respawn(at + vec3(0., 0., 12.), 0.);
    spend(&mut g, 0, 21);
    assert!(!g.pickup(0, 1));
    g.players[0].position = at + vec3(0., 0., 3.);
    g.players[0].yaw = -0.44;
    g.players[0].pitch = -0.34;
    g.players[2].position = g.players[0].position;
    let id = g.aimed_drop().unwrap().id;
    assert_eq!(id, 1);
    // Even a refused request has the original 120 ms cooldown.
    assert!(!g.pickup(0, id));
    g.time += 0.13;
    assert!(g.pickup(0, id));
    assert!(!g.pickup(2, id));
    let p = &g.players[0];
    assert_eq!(p.guns.current(), Some(Gun::Polar));
    assert_eq!(p.guns.stock(Gun::Polar), 2);
    assert_eq!(p.guns.gadget, Some(Gadget::Turret));
    assert_eq!(p.hand.cooldown, 0.23);
    let old = &g.rules.mega.as_ref().unwrap().loot.items[1];
    assert_eq!((old.id, old.gun, old.rounds), (3, Gun::Blizzard, 7));
    g.time += 0.13;
    assert!(g.pickup(0, 2));
    g.players[0].respawn(at, 0.);
    assert_eq!(g.players[0].guns.primary, Some(Gun::Polar));
    assert_eq!(g.players[0].guns.backup, Some(Gun::Flurry));
    assert_eq!(g.players[0].guns.stock(Gun::Polar), 2);
    g.restart();
    assert!(g.rules.mega.as_ref().unwrap().loot.items.is_empty());
    assert_eq!(g.players[0].guns.primary, Some(Gun::Blizzard));
    assert_eq!(g.players[0].guns.backup, None);
    assert_eq!(g.players[0].guns.gadget, Some(Gadget::Turret));
    assert_eq!(
        g.players[0].guns.stock(Gun::Blizzard),
        Gun::Blizzard.stats().capacity
    );
}

#[test]
fn pickups_require_line_of_sight_a_live_player_and_a_different_gun() {
    use snowstrike::arena::{Block, Surface};
    let mut g = Training::practice(
        &[],
        Practice {
            mode: Mode::Mega,
            bots: 3,
            ..Default::default()
        },
        2,
    );
    let p = &mut g.players[1];
    p.position = vec3(0., 0.1, 186.);
    p.hp = 4;
    p.deaths = 3;
    g.time = 130.;
    g.step(Input::default());
    let drop = g.rules.mega.as_ref().unwrap().loot.items[0].position;
    g.players[0].respawn(drop.with_y(0.1) + vec3(0., 0., 2.), 0.);
    g.players[0].pitch = -0.3;
    let point = drop.lerp(g.players[0].eye(), 0.5);
    g.arena
        .blocks
        .push(Block::solid(point, vec3(1., 1., 0.1), Surface::Snow));
    assert!(g.aimed_drop().is_none());
    assert!(!g.pickup(0, 1));
    g.arena.blocks.pop();
    g.time += 1.;
    assert!(g.aimed_drop().is_some());
    g.players[0].guns = Arsenal::new(Gun::Blizzard, Gun::Frost);
    assert!(g.aimed_drop().is_none());
    assert!(!g.pickup(0, 1));
    g.players[0].guns = Arsenal::default();
    g.players[0].hp = 0;
    g.time += 1.;
    assert!(!g.pickup(0, 1));
    assert!(!g.pickup(90, 1));
    assert_eq!(g.rules.mega.as_ref().unwrap().loot.items.len(), 2);
}
