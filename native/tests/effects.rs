use glam::{Vec3, vec3};
use snowstrike::{
    arena::{Arena, Block, Surface},
    player::{Player, Trigger, WIND_MAX},
    simulation::{Event, Simulation},
    throws::{Kind, LIFETIME},
};

struct Lane {
    map: Arena,
    players: [Player; 2],
    sim: Simulation,
}

impl Lane {
    fn new() -> Self {
        let mut map = Arena::default();
        map.blocks.push(Block::solid(
            vec3(0., -1., 0.),
            vec3(50., 2., 50.),
            Surface::Snow,
        ));
        map.blocks.push(Block::solid(
            vec3(0., 2., -7.),
            vec3(18., 4., 0.4),
            Surface::Snow,
        ));
        let mut players = [
            Player::new(1, 0, vec3(0., 0.04, 0.), 0.),
            Player::new(2, 1, vec3(0., 0.04, -4.), 0.),
        ];
        players[1].shield = 0.;
        Self {
            map,
            players,
            sim: Simulation::default(),
        }
    }

    fn fire(&mut self, kind: Kind, wind: u8) {
        let p = &mut self.players[0];
        p.hand.cooldown = 0.;
        p.hand.kind = kind;
        p.hand.bag[kind as usize] = 1;
        for _ in 0..wind {
            p.throw_tick(Trigger::Held);
        }
        self.sim.balls.push(p.throw_tick(Trigger::Tap).unwrap());
    }

    fn step(&mut self, n: usize) {
        for _ in 0..n {
            for p in &mut self.players {
                p.equip(false, None);
            }
            self.sim.step(&mut self.map, &mut self.players);
        }
    }
}

#[test]
fn full_hand_damage_and_last_unit_fallback() {
    for (kind, damage) in [
        (Kind::Snow, 36),
        (Kind::Ice, 44),
        (Kind::Healing, 0),
        (Kind::Lemon, 24),
        (Kind::Frost, 30),
        (Kind::Stone, 50),
    ] {
        let mut lane = Lane::new();
        lane.players[1].hp = 50;
        if kind == Kind::Healing {
            lane.players[1].team = 0;
        }
        lane.fire(kind, WIND_MAX);
        assert_eq!(lane.players[0].hand.available(kind), kind == Kind::Snow);
        lane.step(2);
        assert_eq!(lane.players[1].hp, 50 - damage, "{kind:?}");
        assert_eq!(lane.players[0].hand.kind, Kind::Snow);
        match kind {
            Kind::Healing => {
                assert_eq!(lane.players[1].recovery_left, 180);
                lane.step(180);
                assert_eq!(lane.players[1].hp, 100);
            }
            Kind::Lemon => {
                assert_eq!(lane.players[1].lemon, 4.1);
                lane.step(246);
                assert_eq!(lane.players[1].hp, 14);
            }
            Kind::Frost => {
                assert_eq!(lane.players[1].cold, 2.4);
                lane.fire(kind, 0);
                lane.step(2);
                assert_eq!(lane.players[1].cold, 4.);
            }
            _ => {}
        }
    }
}

#[test]
fn healing_begins_without_a_burst_and_adapts_to_damage() {
    let mut p = Player::new(1, 0, Vec3::ZERO, 0.);
    p.equip(true, None);
    assert_eq!(p.heals, 10);
    p.hp = 37;
    p.equip(true, None);
    assert_eq!((p.hp, p.heals, p.heal_ticks), (37, 9, 300));
    for (ticks, hp) in [(60, 44), (60, 65), (60, 100)] {
        for _ in 0..ticks {
            p.equip(true, None);
        }
        assert_eq!(p.hp, hp);
    }
    p.hp = 50;
    for _ in 0..119 {
        p.equip(true, None);
    }
    assert_eq!((p.hp, p.heals, p.heal_ticks), (50, 9, 1));
    p.equip(true, None);
    assert_eq!((p.heals, p.recovery_left), (8, 180));
    for _ in 0..60 {
        p.equip(true, None);
    }
    p.take_damage(25);
    assert_eq!(p.hp, 30);
    assert!(!p.begin_recovery());
    for _ in 0..120 {
        p.equip(true, None);
    }
    assert_eq!(p.hp, 100);
    p.respawn(Vec3::ZERO, 0.);
    assert_eq!((p.heals, p.heal_ticks), (10, 0));
}

#[test]
fn shield_and_friendly_fire() {
    let mut lane = Lane::new();
    lane.players[1].shield = 1.45;
    lane.fire(Kind::Stone, 0);
    lane.step(2);
    assert_eq!(lane.players[1].hp, 100);
    lane.players[1].shield = 0.;
    lane.players[1].hp = 40;
    lane.fire(Kind::Healing, 0);
    lane.step(2);
    assert_eq!(lane.players[1].recovery_left, 0);
    lane.players[1].team = 0;
    lane.fire(Kind::Bounce, 0);
    lane.step(2);
    assert_eq!(lane.players[1].hp, 40);
    assert!(lane.sim.balls[0].velocity.z > 0.);
}

#[test]
fn bounce_loses_speed_and_stops_after_four_rebounds() {
    let mut lane = Lane::new();
    lane.fire(Kind::Bounce, 0);
    lane.step(2);
    assert_eq!(lane.players[1].hp, 82);
    assert!(lane.sim.balls[0].velocity.z > 0.);
    assert_eq!(lane.sim.balls[0].rebounds, 3);
    assert!((lane.sim.balls[0].velocity.length() - 190. * 0.82).abs() < 0.01);
    lane.players[0].position.x = 2.;
    lane.sim.balls.clear();
    lane.map.blocks.push(Block::solid(
        vec3(0., 2., 1.),
        vec3(18., 4., 0.4),
        Surface::Snow,
    ));
    lane.fire(Kind::Bounce, 0);
    let mut impacts = 0;
    for _ in 0..80 {
        lane.step(1);
        impacts += lane
            .sim
            .events
            .iter()
            .filter(|e| matches!(e, Event::Impact { .. }))
            .count();
    }
    assert_eq!(impacts, 5);
    assert!(lane.sim.balls.is_empty());
}

#[test]
fn wall_transfer_and_swap_clear_motion() {
    let mut lane = Lane::new();
    lane.players[0].position.x = 2.;
    lane.fire(Kind::Transfer, 0);
    lane.step(3);
    assert!((-6.8..-6.).contains(&lane.players[0].position.z));
    lane.players[0].position = Vec3::Y * 0.04;
    lane.players[1].velocity = Vec3::X * 4.;
    lane.fire(Kind::Transfer, 0);
    lane.step(3);
    assert_eq!(lane.players[0].position.z, -4.);
    assert_eq!(lane.players[1].position.z, 0.);
    assert_eq!(lane.players[1].velocity, Vec3::ZERO);
}

#[test]
fn smoke_radius_expiry_and_grenade_cover() {
    let mut lane = Lane::new();
    lane.players[0].pitch = -0.65;
    lane.fire(Kind::Smoke, 0);
    lane.step(15);
    let center = lane.sim.clouds[0].center;
    let obscured = |d| {
        lane.sim
            .obscured(center + Vec3::X * d, center + Vec3::X * 6.)
    };
    assert!(obscured(4.9));
    assert!(!obscured(5.1));
    lane.step(210);
    assert!(lane.sim.clouds.is_empty());
    lane.players[0].pitch = 0.;
    lane.fire(Kind::Grenade, 0);
    lane.step(15);
    assert_eq!((lane.players[0].hp, lane.players[1].hp), (100, 50));
    lane.map.blocks.push(Block::solid(
        vec3(0., 1., -2.),
        vec3(2., 2., 0.3),
        Surface::Snow,
    ));
    lane.fire(Kind::Grenade, 0);
    lane.step(15);
    assert_eq!(lane.players[1].hp, 50);
}

#[test]
fn fragmentation_starts_eight_shards_on_the_next_tick() {
    let mut lane = Lane::new();
    lane.fire(Kind::Frag, 0);
    for _ in 0..15 {
        lane.step(1);
        if lane.sim.balls.len() > 1 {
            break;
        }
    }
    assert_eq!(lane.sim.balls.len(), 8);
    assert!(
        lane.sim
            .balls
            .iter()
            .all(|b| b.shot.kind == Kind::Shard && b.remaining == LIFETIME)
    );
    lane.step(36);
    assert!(
        lane.sim
            .balls
            .iter()
            .all(|b| b.velocity.x == 0. && b.velocity.z == 0.)
    );
    lane.step(120);
    assert!(lane.sim.balls.is_empty());
}

#[test]
fn catch_up_is_terrain_limited_and_does_not_duplicate_damage() {
    let mut lane = Lane::new();
    lane.map.blocks.push(Block::solid(
        vec3(0., 1., -2.),
        vec3(2., 2., 0.35),
        Surface::Soft,
    ));
    lane.players[0].ping_ms = 400;
    lane.fire(Kind::Snow, 0);
    lane.step(1);
    assert_eq!(lane.players[1].hp, 100);
    lane.fire(Kind::Ice, 0);
    lane.step(1);
    assert_eq!(lane.players[1].hp, 78);
    assert!(lane.sim.balls.is_empty());
    lane.step(2);
    assert_eq!(lane.players[1].hp, 78);
}
