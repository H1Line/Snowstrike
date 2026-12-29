//! Offline construction cases from Tests/construction.gd and actual combat interactions.
use glam::{IVec3, Vec3, vec2, vec3};
use snowstrike::{
    arena::{
        Block, Surface,
        timber::{
            Action::{self, *},
            CELL, Key, Kind, Timber,
        },
    },
    movement::Movement,
    player::Trigger,
    simulation::Event,
    throws::{Ball, Kind as Ammo},
    training::{
        Input, Mode, Practice, Training,
        mega::supply::{FUSE, Salvo},
    },
    weapons::Slot,
};
use std::f32::consts::{FRAC_PI_2, PI};

const START: Vec3 = vec3(0., 0.1, 189.);
const WALL: Key = Key {
    cell: IVec3::new(0, 0, 70),
    kind: Kind::Wall,
};
const DECK: Key = Key {
    cell: IVec3::new(0, 1, 69),
    kind: Kind::Floor,
};

fn game() -> Training {
    let mut g = Training::practice(
        &[],
        Practice {
            mode: Mode::Mega,
            ..Default::default()
        },
        19898,
    );
    g.players[0].respawn(START, 0.);
    for (i, p) in g.players.iter_mut().enumerate().skip(1) {
        p.respawn(vec3(i as f32 * 6., 0.1, -191.), PI);
    }
    g
}

fn timber(g: &Training) -> &Timber {
    &g.arena.outskirts.as_ref().unwrap().timber
}

fn act(g: &mut Training, action: Action, yaw: f32, pitch: f32) -> bool {
    g.tick += 6;
    g.build(0, action, yaw, pitch)
}

fn shoot(g: &mut Training, ammo: Ammo) {
    let mut shot = Ball::from_hand(&g.players[0]);
    shot.shot.kind = ammo;
    shot.velocity = Vec3::NEG_Z * 190.;
    g.sim.balls.push(shot);
    g.step(Input::default());
}

#[test]
fn edit_missing_sectors_restore_and_drop_every_piece_that_loses_support() {
    let mut g = game();
    assert!(g.build(0, Wall, 0., 0.));
    assert!(!g.build(0, Edit, 0.28, 0.2));
    assert_eq!(timber(&g).get(WALL).unwrap().mask, 15);
    let from = g.players[0].eye();
    let dir = Vec3::NEG_Z.rotate_x(0.2).rotate_y(0.28);
    let target = timber(&g).get(WALL).unwrap().key;
    let to = from + dir * 3.;
    assert_eq!(
        g.arena.ray(from, to, false).unwrap().surface,
        Surface::Timber(target)
    );
    assert!(act(&mut g, Edit, 0.28, 0.2));
    assert_eq!(timber(&g).get(WALL).unwrap().mask, 14);
    assert!(g.arena.ray(from, to, false).is_none());
    assert_eq!(g.arena.aim_timber(from, dir).unwrap().sector, 0);
    assert!(act(&mut g, Edit, 0.28, 0.2));
    assert_eq!(timber(&g).get(WALL).unwrap().mask, 15);
    assert!(g.arena.ray(from, to, false).is_some());
    assert!(act(&mut g, Floor, 0., 0.6));
    assert!(timber(&g).get(DECK).is_some());
    for power in [54, 36, 18] {
        shoot(&mut g, Ammo::Snow);
        assert_eq!(timber(&g).get(WALL).unwrap().hp, power);
    }
    shoot(&mut g, Ammo::Snow);
    assert!(timber(&g).pieces().is_empty());
    assert!(g.arena.ray(from, to, false).is_none());
    assert!(!act(&mut g, Floor, 0., 0.6));
    assert!(act(&mut g, Wall, 0., 0.));
    for yaw in [0.28, -0.28] {
        assert!(act(&mut g, Edit, yaw, -0.45));
    }
    assert!(timber(&g).pieces().is_empty());
    assert_eq!(g.rules.mega.as_ref().unwrap().supply.balance(1), 20);
}

#[test]
fn walk_up_a_continuous_stair_ramp_onto_the_adjoining_floor() {
    let mut g = game();
    assert!(act(&mut g, Stairs, 0., 0.));
    assert!(!act(&mut g, Roof, 0., 0.));
    g.players[0].position = vec3(0., 2.7, 186.3);
    assert!(act(&mut g, Floor, 0., 0.));
    g.players[0].respawn(START, 0.);
    for _ in 0..95 {
        g.motion.tick(
            &mut g.players[0],
            &g.arena,
            Movement {
                wish: vec2(0., -1.),
                ..Default::default()
            },
        );
    }
    let at = g.players[0].position;
    assert!(
        at.y > 2.7 && at.z < 184. && g.motion.grounded,
        "{at:?}, grounded {}",
        g.motion.grounded
    );
}

#[test]
fn laying_a_floor_underfoot_lifts_the_builder_and_blocks_other_players() {
    // Standing capsule at 60 Hz, after the snow has settled. The original
    // uses two prisms per quadrant, so the first tick depends on the seam.
    for (offset, heights) in [
        (vec3(0., 0.000417, 0.), [0.068744, 0.070220]),
        (vec3(0.32, 0.000781, -0.8), [0.061911, 0.069822]),
        (vec3(0., 0.000781, -0.5), [0.065502, 0.070447]),
        (vec3(0.5, 0.000781, 0.5), [0.065502, 0.070447]),
        (vec3(0.003, 0.000781, -0.8), [0.061898, 0.069807]),
    ] {
        let mut g = game();
        let feet = START.with_y(0.) + offset;
        g.players[0].respawn(feet, 0.);
        g.players[1].position = START.with_y(0.) - Vec3::X * 0.8;
        assert!(!act(&mut g, Floor, 0., -0.9));
        g.players[1].position += Vec3::Z * 5.;
        assert!(act(&mut g, Floor, 0., -0.9));
        for height in heights {
            g.motion
                .tick(&mut g.players[0], &g.arena, Movement::default());
            let at = g.players[0].position;
            assert!(
                g.motion.grounded && at.abs_diff_eq(feet.with_y(height), 0.001),
                "at {offset} expected {height}, got {at:?}"
            );
        }
    }
}

#[test]
fn a_replicated_floor_recovers_the_capsule_at_the_outer_edge() {
    let mut g = game();
    g.players[0].respawn(vec3(1.39, 0.000781, 189.22), 0.);
    g.arena
        .outskirts
        .as_mut()
        .unwrap()
        .timber
        .read_snapshot(&[128, 0, 198, 1, 15, 54])
        .unwrap();
    for y in [0.057889, 0.065279, 0.065279] {
        g.motion
            .tick(&mut g.players[0], &g.arena, Movement::default());
        let at = g.players[0].position;
        assert!(g.motion.grounded && (at.y - y).abs() < 0.001, "{at:?}");
        assert!((at.x - 1.399406).abs() < 0.002, "{at:?}");
        assert_eq!(at.z, 189.22);
    }
}

#[test]
fn sides_share_keys_and_edited_panels_keep_owner_and_hit_points() {
    let mut g = game();
    assert!(act(&mut g, Wall, FRAC_PI_2, 0.));
    assert_eq!(
        timber(&g).pieces()[0].key,
        Key {
            kind: Kind::Side,
            ..WALL
        }
    );
    g.players[0].position.x = -CELL;
    assert!(!act(&mut g, Wall, -FRAC_PI_2, 0.));
    g.players[0].position = START;
    g.players[1].position = START - Vec3::Z * CELL;
    assert!(g.build(1, Wall, PI, 0.));
    assert!(!act(&mut g, Wall, 0., 0.));
    shoot(&mut g, Ammo::Snow);
    assert!(act(&mut g, Edit, 0.28, 0.2));
    let wall = timber(&g).get(WALL).unwrap();
    assert_eq!((wall.hp, wall.team), (54, Some(1)));
    assert!(act(&mut g, Edit, 0.28, 0.2));
    g.players[0].guns.slot = Slot::Blade;
    g.step(Input {
        fire: Trigger::Tap,
        ..Default::default()
    });
    assert_eq!(timber(&g).get(WALL).unwrap().hp, 19);
    shoot(&mut g, Ammo::Grenade);
    assert!(timber(&g).get(WALL).is_none());
    assert!(
        g.sim
            .events
            .iter()
            .any(|e| matches!(e, Event::TimberDestroyed { team: 1, owner: 1 }))
    );
    assert_eq!(g.rules.mega.as_ref().unwrap().supply.balance(1), 25);
    g.restart();
    assert!(timber(&g).pieces().is_empty());
}

#[test]
fn validation_rejects_bad_requests_occupied_cells_and_occluded_sites() {
    let mut g = game();
    assert!(!g.build(0, Wall, f32::NAN, 0.));
    assert!(!g.build(0, Wall, 0., 1.6));
    assert!(!g.build(0, Wall, 101., 0.));
    assert!(!g.build(41, Wall, 0., 0.));
    g.pause(true);
    assert!(!g.build(0, Wall, 0., 0.));
    g.pause(false);
    g.players[1].position = START - Vec3::Z * 1.35;
    assert!(!act(&mut g, Wall, 0., 0.));
    g.players[1].position = START + Vec3::Z * 6.;
    g.arena.blocks.push(Block::solid(
        START + vec3(0., 1., -0.65),
        vec3(1., 2., 0.1),
        Surface::Ice,
    ));
    assert!(!act(&mut g, Wall, 0., 0.));
    g.arena.blocks.pop();
    g.players[0].position = vec3(0., 0.1, 208.);
    assert!(!act(&mut g, Floor, PI, 0.));
    g.players[0].position = START;
    assert!(act(&mut g, Floor, 0., -0.9));
    assert_eq!(timber(&g).pieces()[0].key.cell, WALL.cell);
    assert!(
        g.rules
            .mega
            .as_ref()
            .unwrap()
            .supply
            .site(&g.arena, &g.players[0], 0.)
            .is_some()
    );
    assert!(act(&mut g, Floor, 0., 0.));
    assert!(
        g.rules
            .mega
            .as_ref()
            .unwrap()
            .supply
            .site(&g.arena, &g.players[0], 0.)
            .is_none()
    );
    g.players[0].hp = 0;
    assert!(!act(&mut g, Wall, 0., 0.));
    let mut lane = Training::new(&[], false);
    assert!(!lane.build(0, Wall, 0., 0.));
}

#[test]
fn smoke_does_not_damage_wood_and_the_salvo_drops_the_unsupported_deck() {
    let mut g = game();
    assert!(act(&mut g, Wall, 0., 0.));
    assert!(act(&mut g, Floor, 0., 0.6));
    shoot(&mut g, Ammo::Smoke);
    assert_eq!(timber(&g).get(WALL).unwrap().hp, 72);
    shoot(&mut g, Ammo::Shard);
    assert_eq!(timber(&g).get(WALL).unwrap().hp, 60);
    g.rules.mega.as_mut().unwrap().supply.shots.push(Salvo {
        owner: -1,
        team: 1,
        start: Vec3::ZERO,
        aim: START,
        time: g.time,
    });
    g.time += FUSE;
    g.step(Input::default());
    assert!(timber(&g).pieces().is_empty());
    assert_eq!(g.rules.mega.as_ref().unwrap().supply.balance(-1), 25);
    assert_eq!(g.players[0].hp, 100);
}

#[test]
fn late_join_and_edits_replicate_solid_cover_until_the_support_breaks() {
    let mut host = game();
    let mut peer = game();
    let sync = |host: &Training, peer: &mut Training| {
        let data = timber(host).snapshot();
        let replica = &mut peer.arena.outskirts.as_mut().unwrap().timber;
        replica.read_snapshot(data).unwrap();
        assert_eq!(replica.snapshot(), data);
        assert!(replica.pieces().iter().all(|p| p.team.is_none()));
    };
    assert!(act(&mut host, Wall, 0., 0.));
    assert!(act(&mut host, Floor, 0., 0.6));
    assert_eq!(
        timber(&host).snapshot(),
        &[128, 0, 198, 0, 15, 72, 128, 1, 197, 1, 15, 54]
    );
    sync(&host, &mut peer);
    sync(&host, &mut peer);
    assert_eq!(timber(&peer).pieces().len(), 2);
    let eye = peer.players[0].eye();
    let direction = Vec3::NEG_Z.rotate_x(0.2).rotate_y(0.28);
    let ray = |peer: &Training| peer.arena.ray(eye, eye + direction * 3., false);
    assert_eq!(ray(&peer).unwrap().surface, Surface::Timber(WALL));
    assert!(!act(&mut peer, Edit, 0.28, 0.2));
    shoot(&mut peer, Ammo::Snow);
    assert_eq!(timber(&peer).get(WALL).unwrap().hp, 72);
    shoot(&mut host, Ammo::Snow);
    sync(&host, &mut peer);
    assert_eq!(timber(&peer).get(WALL).unwrap().hp, 54);
    assert!(act(&mut host, Edit, 0.28, 0.2));
    sync(&host, &mut peer);
    assert!(ray(&peer).is_none());
    assert_eq!(peer.arena.aim_timber(eye, direction).unwrap().sector, 0);
    assert!(act(&mut host, Edit, 0.28, 0.2));
    sync(&host, &mut peer);
    assert_eq!(ray(&peer).unwrap().surface, Surface::Timber(WALL));
    for _ in 0..3 {
        shoot(&mut host, Ammo::Snow);
    }
    sync(&host, &mut peer);
    assert!(timber(&peer).pieces().is_empty());
    assert!(ray(&peer).is_none());
    assert!(peer.arena.aim_timber(eye, direction).is_none());
    assert!(!act(&mut peer, Wall, 0., 0.));
}

#[test]
fn a_bad_snapshot_cannot_partially_replace_the_client_map() {
    let mut g = game();
    let wall = [128, 0, 198, 0, 15, 72];
    let stairs = [128, 0, 197, 2, 0, 54];
    let wood = &mut g.arena.outskirts.as_mut().unwrap().timber;
    wood.read_snapshot(&wall).unwrap();
    for invalid in [
        [128, 0, 197, 5, 1, 54], // unknown kind
        [128, 0, 197, 2, 4, 54], // fifth stair direction
        [128, 0, 197, 1, 0, 54], // empty floor
        [128, 0, 197, 0, 16, 54],
        [128, 0, 197, 0, 15, 0],
        [128, 0, 197, 4, 15, 73],
        [128, 28, 197, 0, 15, 72], // too tall
        [0, 0, 197, 1, 15, 54],
        [128, 0, 197, 3, 0, 54], // roof and stairs share one cell
        stairs,
    ] {
        assert!(wood.read_snapshot(&[stairs, invalid].concat()).is_err());
        assert_eq!(wood.snapshot(), &wall);
    }
    assert!(wood.read_snapshot(&wall[..5]).is_err());
    assert!(wood.read_snapshot(&vec![0; 262_146]).is_err());
    assert_eq!(wood.get(WALL).unwrap().mask, 15);
    let eye = g.players[0].eye();
    assert_eq!(
        g.arena.ray(eye, eye - Vec3::Z * 3., false).unwrap().surface,
        Surface::Timber(WALL)
    );
}
