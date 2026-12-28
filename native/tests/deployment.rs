//! Offline equivalents of Tests/deployment.gd, with measurements from the original 60 Hz simulation.
use glam::{Vec2, Vec3, vec3};
use snowstrike::{
    arena::{Arena, Block, Surface},
    movement::{Motion, Movement},
    player::{Player, Trigger},
    simulation::{Cloud, Simulation},
    throws::{Kind, Launcher},
    training::{Input, Training},
    weapons::{Arsenal, Gadget, Gun, Slot},
};
use std::f32::consts::FRAC_PI_2;

struct Range {
    map: Arena,
    players: Vec<Player>,
    sim: Simulation,
}

fn equipped(id: i32, team: u8, at: Vec3, gadget: Gadget) -> Player {
    let mut p = Player::new(id, team, at, 0.);
    p.guns = Arsenal::from_guns([Gun::Guided]).with_gadget(Some(gadget));
    p.guns.slot = Slot::Gadget;
    p.hand.bag[Kind::Frost as usize] = 12;
    p.hand.kind = Kind::Frost;
    p.shield = 0.;
    p
}

impl Range {
    fn new(gadget: Gadget) -> Self {
        let mut map = Arena::default();
        map.blocks.extend([
            Block::solid(vec3(0., -0.5, 0.), vec3(60., 1., 60.), Surface::Snow),
            Block::solid(vec3(0., 4., -10.), vec3(10., 8., 1.), Surface::Snow),
        ]);
        let mut players = vec![
            equipped(1, 0, Vec3::ZERO, gadget),
            equipped(2, 1, Vec3::NEG_Z * 8., Gadget::Rocket),
        ];
        players[0].pitch = -0.35;
        players[1].hp = 0;
        Self {
            map,
            players,
            sim: Simulation::default(),
        }
    }

    fn fire(&mut self, i: usize, trigger: Trigger) {
        self.sim.launch(&self.map, &mut self.players, i, trigger);
    }

    fn advance(&mut self, ticks: usize) {
        for _ in 0..ticks {
            self.sim.step(&mut self.map, &mut self.players);
        }
    }
}

#[test]
fn rocket_single_press_direct_hit_jump_and_finite_ammunition() {
    let mut range = Range::new(Gadget::Rocket);
    range.players[1].hp = 100;
    range.players[0].pitch = 0.;
    range.fire(0, Trigger::Held);
    range.advance(20);
    assert_eq!(range.players[1].hp, 0);
    assert_eq!(range.players[0].hand.bag[4], 12);
    assert_eq!(range.players[0].guns.charges, 2);
    range.players[0].hand.cooldown = 0.;
    range.players[0].pitch = -1.52;
    range.fire(0, Trigger::Held);
    assert_eq!(range.players[0].guns.charges, 2);
    range.fire(0, Trigger::Up);
    range.fire(0, Trigger::Held);
    range.advance(4);
    let p = &mut range.players[0];
    assert!(
        p.velocity.abs_diff_eq(vec3(0., 16., 0.558733), 1e-5),
        "{:?}",
        p.velocity
    );
    assert_eq!(p.hp, 100);
    p.respawn(Vec3::ZERO, 0.);
    assert_eq!(p.guns.charges, 1);
    range.fire(0, Trigger::Tap);
    let p = &mut range.players[0];
    p.respawn(Vec3::ZERO, 0.);
    for _ in 0..70 {
        p.equip_slot(false, None, true, None);
    }
    range.fire(0, Trigger::Tap);
    assert_eq!(range.players[0].guns.charges, 0);
    assert_eq!(range.players[0].hand.shots, 3);
}

#[test]
fn guided_reload_and_gadget_charges_are_independent() {
    let mut range = Range::new(Gadget::Rocket);
    range.players[0].equip_slot(false, Some(Slot::Secondary), false, None);
    for _ in 0..2 {
        for _ in 0..6 {
            range.players[0].hand.cooldown = 0.;
            range.fire(0, Trigger::Tap);
            range.sim.balls.clear();
        }
        let p = &mut range.players[0];
        assert_eq!(p.guns.stock(Gun::Guided), 0);
        assert_eq!(p.guns.charges, 3);
        for _ in 0..60 {
            p.equip_slot(false, None, false, None);
        }
        assert_eq!(p.guns.stock(Gun::Guided), 6);
    }
}

#[test]
fn pods_ignore_players_and_latency_and_reject_walls_edges_and_low_ceilings() {
    for gadget in [Gadget::Turret, Gadget::Fort] {
        for obstacle in ["wall", "edge", "ceiling", "occupied"] {
            let mut range = Range::new(gadget);
            range.players[0].view_age = 17;
            match obstacle {
                "wall" => range.players[0].pitch = 0.5,
                "edge" => range.map.blocks[0].size.z = 6.4,
                "ceiling" => range.map.blocks.push(Block::solid(
                    vec3(0., 0.87, -3.18),
                    vec3(0.7, 0.12, 0.75),
                    Surface::Snow,
                )),
                _ => {
                    range.players[1].hp = 100;
                    range.players[1].position =
                        vec3(0., 0., if gadget == Gadget::Fort { -4.5 } else { -3. });
                }
            }
            range.fire(0, Trigger::Tap);
            let pod = range.sim.balls[0];
            assert_eq!(pod.rewind, 0);
            assert_eq!(pod.launcher, Launcher::Gadget(gadget));
            assert_eq!(pod.shot.kind, Kind::Snow);
            assert_eq!(range.players[0].guns.charges, gadget.charges());
            range.advance(90);
            assert!(range.map.units.is_empty(), "{obstacle} {gadget:?}");
            assert_eq!(range.players[0].guns.charges, gadget.charges());
            assert_eq!(range.players[0].hand.bag[4], 12);
        }
    }
}

#[test]
fn turret_uses_the_original_cadence_keeps_owner_limit_and_takes_enemy_damage() {
    let mut range = Range::new(Gadget::Turret);
    range.fire(0, Trigger::Tap);
    range.advance(45);
    assert_eq!(range.players[0].guns.charges, 1);
    let u = range.map.units[0];
    assert!(
        u.position.abs_diff_eq(vec3(0., 0., -3.067338), 1e-5),
        "{:?}",
        u.position
    );
    assert!((u.life - 14.4833333333333).abs() < 1e-9);
    assert_eq!(u.hp, 100);
    range.players[0].respawn(Vec3::X * 4., 0.);
    range.players[0].pitch = -0.35;
    range.fire(0, Trigger::Tap);
    range.advance(45);
    assert_eq!(range.map.units.len(), 1);
    assert_eq!(range.players[0].guns.charges, 1);
    let enemy = u.position + Vec3::X * 6.;
    range.players[1].respawn(enemy, FRAC_PI_2);
    range.players[1].shield = 0.;
    range.advance(55);
    assert_eq!((range.players[0].hp, range.players[1].hp), (100, 84));
    assert!((range.map.units[0].yaw + FRAC_PI_2).abs() < 1e-5);
    range.players[1].respawn(enemy, FRAC_PI_2);
    range.players[1].pitch = -0.17;
    range.fire(1, Trigger::Tap);
    range.advance(15);
    assert!(range.map.units.is_empty());
    assert_eq!(range.map.blocks.len(), 2);
}

#[test]
fn a_sentry_loses_shielded_distant_smoked_and_occluded_targets() {
    for reason in ["ally", "shield", "distance", "smoke", "wall"] {
        let mut range = Range::new(Gadget::Turret);
        range.fire(0, Trigger::Tap);
        range.advance(15);
        let pos = range.map.units[0].position;
        let p = &mut range.players[1];
        p.hp = 100;
        p.position = pos + Vec3::X * 6.;
        match reason {
            "ally" => p.team = 0,
            "shield" => p.shield = 3.,
            "distance" => p.position = pos + Vec3::X * 25.,
            "smoke" => range.sim.clouds.push(Cloud {
                center: pos + Vec3::X * 3.,
                remaining: 3.,
            }),
            _ => range.map.blocks.push(Block::solid(
                pos + vec3(3., 1., 0.),
                vec3(0.2, 2., 4.),
                Surface::Ice,
            )),
        }
        range.advance(100);
        assert_eq!(range.players[1].hp, 100, "{reason}");
        assert_eq!(range.map.units[0].yaw, 0., "{reason}");
    }
}

#[test]
fn turret_team_limit_owner_team_change_and_expiration_remove_all_colliders() {
    let mut range = Range::new(Gadget::Turret);
    for i in 0..4 {
        let mut p = equipped(10 + i, 0, vec3(i as f32 * 3., 0., 12.), Gadget::Turret);
        p.pitch = -0.35;
        range.players.push(p);
        range.fire(2 + i as usize, Trigger::Tap);
    }
    range.advance(45);
    assert_eq!(range.map.units.len(), 3);
    assert_eq!(range.players[5].guns.charges, 2);
    range.players[2].team = 1;
    range.advance(1);
    assert_eq!(range.map.units.len(), 2);
    range.advance(900);
    assert!(range.map.units.is_empty());
    assert_eq!(range.map.blocks.len(), 2);
}

#[test]
fn fort_faces_owner_blocks_the_walls_and_roof_and_only_heals_living_allies() {
    let mut range = Range::new(Gadget::Fort);
    range.fire(0, Trigger::Tap);
    range.advance(45);
    assert_eq!(range.players[0].guns.charges, 2);
    range.players[0].hand.cooldown = 0.;
    range.fire(0, Trigger::Tap);
    range.advance(45);
    assert_eq!(range.players[0].guns.charges, 2);
    assert_eq!(range.map.units.len(), 1);
    let u = range.map.units[0];
    let origin = u.position + Vec3::Y * 1.57;
    assert!(
        range
            .map
            .ray(origin, origin + Vec3::Z * 5., false)
            .is_none()
    );
    for direction in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Z] {
        let hit = range
            .map
            .ray(origin, origin + direction * 5., true)
            .unwrap();
        assert_eq!(hit.surface, Surface::Placed(u.id));
    }
    range.players[0].position = u.position;
    range.players[0].hp = 30;
    range.players[1].position = u.position;
    range.players[1].hp = 50;
    range
        .players
        .push(equipped(3, 0, u.position + Vec3::Y * 1.6, Gadget::Rocket));
    range.players[2].hp = 60;
    range
        .players
        .push(equipped(4, 0, u.position, Gadget::Rocket));
    range.players[3].hp = 0;
    range.advance(62);
    assert_eq!(
        range.players.iter().map(|p| p.hp).collect::<Vec<_>>(),
        [40, 50, 60, 0]
    );
    range.advance(900);
    assert!(range.map.units.is_empty());
    assert_eq!(range.map.blocks.len(), 2);
    assert_eq!(range.players[0].hp, 100);
}

#[test]
fn training_shows_a_pod_guide_and_restarts_with_full_charges_and_no_cover() {
    let mut g = Training::new(&[Kind::Stone], false);
    g.players[0].guns = Arsenal::default().with_gadget(Some(Gadget::Turret));
    g.players[0].pitch = -0.35;
    g.step(Input {
        slot: Some(Slot::Gadget),
        ..Default::default()
    });
    for _ in 0..27 {
        g.step(Input {
            fire: Trigger::Held,
            ..Default::default()
        });
    }
    let guide = g.guide.unwrap();
    let preview = g.players[0].guns.charges;
    g.step(Input::default());
    assert_eq!(g.players[0].guns.charges, preview);
    for _ in 0..30 {
        g.step(Input::default());
    }
    assert_eq!(g.arena.units.len(), 1);
    assert!(g.arena.units[0].position.abs_diff_eq(guide.point, 0.001));
    assert_eq!(g.players[0].guns.charges, 1);
    g.restart();
    assert!(g.arena.units.is_empty());
    assert_eq!(g.players[0].guns.charges, 2);
    assert_eq!(g.players[0].guns.slot, Slot::Hands);
}

#[test]
fn upright_capsules_can_use_the_door_but_cannot_walk_through_the_fort_or_turret() {
    let mut range = Range::new(Gadget::Fort);
    range.fire(0, Trigger::Tap);
    range.advance(45);
    let center = range.map.units[0].position;
    let walk = |map: &Arena, start: Vec3, wish: Vec2| {
        let mut p = Player::new(4, 0, start, 0.);
        let mut motion = Motion::default();
        for _ in 0..60 {
            motion.tick(
                &mut p,
                map,
                Movement {
                    wish,
                    ..Default::default()
                },
            );
        }
        assert!(motion.grounded);
        p.position - start
    };
    assert!(walk(&range.map, center, Vec2::Y).z > 3.);
    for direction in [Vec2::X, Vec2::NEG_X, Vec2::NEG_Y] {
        let travel = walk(&range.map, center, direction);
        assert!((1.2..1.55).contains(&travel.length()), "{travel:?}");
    }
    let mut range = Range::new(Gadget::Turret);
    range.fire(0, Trigger::Tap);
    range.advance(45);
    let start = range.map.units[0].position - Vec3::X * 2.;
    let travel = walk(&range.map, start, Vec2::X);
    assert!((1.2..1.4).contains(&travel.x), "{travel:?}");
}

#[test]
fn rocket_launcher_tucks_behind_nearby_cover_and_returns_when_aim_is_clear() {
    let mut game = Training::new(&[], false);
    game.players[0].guns = Arsenal::default().with_gadget(Some(Gadget::Rocket));
    game.players[0].guns.slot = Slot::Gadget;
    game.arena.blocks.push(Block::solid(
        game.players[0].eye() + Vec3::X * 0.3,
        vec3(0.2, 1., 1.),
        Surface::Snow,
    ));
    game.update_view(0.3);
    assert!(game.view.tucked > 0.95);
    game.players[0].yaw = 0.;
    game.update_view(0.3);
    assert!(game.view.tucked < 0.05);
}

#[test]
fn rocket_jump_clears_ground_contact_until_landing() {
    let mut g = Training::new(&[], false);
    g.players[0].guns = Arsenal::default().with_gadget(Some(Gadget::Rocket));
    g.players[0].guns.slot = Slot::Gadget;
    g.players[0].pitch = -1.52;
    for _ in 0..20 {
        g.step(Input::default());
    }
    assert!(g.motion.grounded);
    g.step(Input {
        fire: Trigger::Held,
        ..Default::default()
    });
    assert!(!g.motion.grounded);
    assert_eq!(g.players[0].velocity.y, 16.);
    for _ in 0..15 {
        g.step(Input {
            fire: Trigger::Held,
            ..Default::default()
        });
    }
    assert!(g.players[0].position.y > 2.);
    for _ in 0..130 {
        g.step(Input {
            fire: Trigger::Held,
            ..Default::default()
        });
    }
    assert!(g.motion.grounded);
    assert_eq!(g.players[0].guns.charges, 2);
}
