//! Reference trajectories and response windows from Tests/gadget.gd.
use glam::{Vec3, vec3};
use snowstrike::{
    arena::{Arena, Block, Surface},
    player::{Player, Trigger},
    simulation::{Cloud, Simulation},
    throws::Kind,
    weapons::{Arsenal, Gun, Slot},
};

struct Duel {
    arena: Arena,
    players: [Player; 3],
    sim: Simulation,
}

impl Duel {
    fn new(distance: f32) -> Self {
        let mut shooter = Player::new(1, 0, Vec3::ZERO, 0.);
        shooter.view_age = 15;
        let mut target = Player::new(2, 1, Vec3::NEG_Z * distance, 0.);
        target.shield = 0.;
        let ally = Player::new(3, 0, Vec3::NEG_Z * 10., 0.);
        Self {
            arena: Arena::default(),
            players: [shooter, target, ally],
            sim: Simulation::new(9817),
        }
    }

    fn fire(&mut self, kind: Kind) {
        let p = &mut self.players[0];
        p.guns = Arsenal::from_guns([Gun::Guided]);
        p.hand.bag[kind as usize] = 2;
        p.equip(false, Some(kind));
        p.equip_slot(false, Some(Slot::Secondary), false, None);
        p.hand.cooldown = 0.;
        self.sim
            .launch(&self.arena, &mut self.players, 0, Trigger::Tap);
        assert_eq!(self.sim.balls.last().unwrap().rewind, 0);
    }

    fn tick(&mut self) {
        self.sim.step(&mut self.arena, &mut self.players);
    }
}

#[test]
fn original_straight_shot_speed_and_warning_window() {
    let mut d = Duel::new(28.);
    d.fire(Kind::Snow);
    assert_eq!(d.sim.balls[0].velocity.length(), 24.);
    let mut warning_ticks = 0;
    for i in 0..150 {
        d.tick();
        if i == 0 {
            assert!(d.sim.warning(&d.players[1]).is_none());
        }
        assert!(d.sim.warning(&d.players[0]).is_none());
        assert!(d.sim.warning(&d.players[2]).is_none());
        warning_ticks += usize::from(d.sim.warning(&d.players[1]).is_some());
        if d.sim.balls.is_empty() {
            break;
        }
    }
    assert_eq!(warning_ticks, 78);
    assert_eq!(d.players[1].hp, 78);
    assert_eq!(d.players[2].hp, 100);
}

#[test]
fn tracks_strafing_target_but_loses_a_sharp_dodge() {
    let mut d = Duel::new(28.);
    d.fire(Kind::Frost);
    d.tick();
    for _ in 0..150 {
        d.players[1].position.x += 0.071;
        d.tick();
        if d.sim.balls.is_empty() {
            break;
        }
    }
    let target = &d.players[1];
    assert!(target.position.x > 5. && target.cold > 0.);
    assert_eq!(target.hp, 82);
    let mut d = Duel::new(15.);
    d.fire(Kind::Snow);
    for _ in 0..31 {
        d.tick();
    }
    assert!(d.sim.warning(&d.players[1]).is_some());
    for _ in 0..30 {
        d.players[1].position.x += 0.22;
        d.tick();
    }
    let speed = d.sim.balls[0].velocity.length();
    assert!((speed - 14.393243).abs() < 0.001, "speed {speed}");
    assert_eq!(d.players[1].hp, 100);
    assert!(d.sim.warning(&d.players[1]).is_none());
}

#[test]
fn nearest_warning_can_only_be_deflected_by_its_target_once() {
    let mut d = Duel::new(15.);
    d.fire(Kind::Stone);
    d.tick();
    let w = d.sim.warning(&d.players[1]).unwrap();
    assert_eq!(w.kind, Kind::Stone);
    d.fire(Kind::Ice);
    d.tick();
    assert_eq!(d.sim.warning(&d.players[1]), Some(w));
    assert!(!d.sim.deflect(3, w.id, w.challenge));
    assert!(!d.sim.deflect(2, w.id, w.challenge + 1));
    assert!(d.sim.deflect(2, w.id, w.challenge));
    assert!(!d.sim.deflect(2, w.id, w.challenge));
    let next = d.sim.warning(&d.players[1]).unwrap();
    assert_ne!(w.id, next.id);
    assert_eq!(next.kind, Kind::Ice);
    assert!(d.sim.deflect(2, next.id, next.challenge));
    for _ in 0..55 {
        d.tick();
    }
    assert!(d.sim.warning(&d.players[1]).is_none());
    assert_eq!(d.players[1].hp, 100);
    assert!(d.sim.balls.iter().all(|b| b.position.x.abs() > 8.));
}

#[test]
fn close_range_dive_matches_seeded_sequence_and_stops_at_seven_metres() {
    for (distance, expected) in [(2., 65), (7., 0)] {
        let mut d = Duel::new(distance);
        let mut dives = 0;
        for _ in 0..200 {
            d.fire(Kind::Snow);
            let b = d.sim.balls.pop().unwrap();
            if b.velocity.y < -20. {
                assert_eq!(b.gravity, 12.);
                dives += 1;
            }
        }
        assert_eq!(dives, expected, "at {distance} m");
    }
}

#[test]
fn cover_smoke_cone_and_range_prevent_acquisition() {
    for case in 0..4 {
        let mut d = Duel::new(15.);
        match case {
            0 => d.arena.blocks.push(Block::solid(
                vec3(0., 1., -7.),
                vec3(5., 5., 1.),
                Surface::Snow,
            )),
            1 => d.sim.clouds.push(Cloud {
                center: Vec3::NEG_Z * 7.,
                remaining: 0.02,
            }),
            2 => d.players[1].position.x = 4.,
            _ => d.players[1].position.z = -61.,
        }
        d.fire(Kind::Snow);
        d.players[1].position = Vec3::NEG_Z * 15.;
        for _ in 0..60 {
            d.tick();
            assert!(d.sim.warning(&d.players[1]).is_none());
        }
        if case == 0 {
            assert!(d.sim.balls.is_empty());
            assert_eq!(d.players[1].hp, 100);
        }
    }
}
