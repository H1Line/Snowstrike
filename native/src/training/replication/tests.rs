use super::*;
use crate::{
    movement::transit::{Ride, Stage as RideStage},
    simulation::Event,
    training::{Message, Practice, room::Registration},
    weapons::Gun,
};

fn full(mode: Mode) -> Room {
    let mut room = Room::new(
        Practice {
            mode,
            bots: mode.max_bots(),
            ..Default::default()
        },
        711,
    );
    for id in [21, 86] {
        room.join(
            id,
            Registration {
                guns: vec![Gun::Blizzard],
                ..Default::default()
            },
            true,
        )
        .unwrap();
    }
    assert!(room.start(21, 0));
    room
}

fn received(room: &Room) -> Snapshot {
    let bytes = postcard::to_allocvec(&Snapshot::capture(room).unwrap()).unwrap();
    assert!(bytes.len() <= 262144);
    postcard::from_bytes(&bytes).unwrap()
}

#[test]
fn all_modes_install_a_full_roster_on_the_correct_map_and_keep_the_guest_camera() {
    let mut guest = Training::new(&[], false);
    for mode in Mode::ALL {
        let mut room = full(mode);
        for n in 0..340 {
            room.step();
            if n == 0 || n >= 305 && n % 6 == 0 {
                let frame = received(&room);
                let game = room.game().unwrap();
                frame.install(&mut guest, 86, n == 0).unwrap();
                assert_eq!(guest.players.len(), mode.max_bots() + 1);
                assert_eq!(guest.actors.len(), guest.players.len());
                assert_eq!(guest.viewer().id, 86);
                assert_eq!(guest.players[0].position, game.players[1].position);
                assert_eq!(guest.players[0].guns.primary, Some(Gun::Blizzard));
                assert_eq!(guest.rules.mode, mode);
                assert_eq!(guest.arena.map, game.arena.map);
                assert_eq!(guest.sim.balls.len(), game.sim.balls.len());
                assert_eq!(guest.scores, game.scores);
                guest.update_view(1. / 60.);
                assert!(guest.view.camera.eye.is_finite());
            }
        }
    }
}

#[test]
fn reject_torn_frames_before_changing_roster_geometry_or_camera() {
    let mut guest = Training::new(&[], false);
    let room = full(Mode::Mega);
    let old = (guest.arena.map, guest.viewer().id, guest.view.camera.eye);
    for corrupt in [
        (|f: &mut Snapshot| f.players[0].player.hp = 101) as fn(&mut Snapshot),
        |f| f.players[0].player.id = f.players[1].player.id,
        |f| f.players[1].player.position.x = f32::NAN,
        |f| {
            f.players[1].motion.transit.ride = Some(Ride {
                index: usize::MAX,
                target: 7,
                fraction: 0.,
                stage: RideStage::Cross,
            })
        },
        |f| f.rules.bases[1].x += 1.,
        |f| f.leader = Some(999),
        |f| f.rules.flags[0] = Some(70),
        |f| f.outskirts.as_mut().unwrap().storm.phase = 5,
        |f| f.outskirts.as_mut().unwrap().timber = vec![0; 7],
        |f| f.players[1].kinds = vec![Kind::Shard],
        |f| f.rules.mega = None,
    ] {
        let mut frame = received(&room);
        corrupt(&mut frame);
        assert!(frame.install(&mut guest, 86, true).is_err());
        assert_eq!(
            (guest.arena.map, guest.viewer().id, guest.view.camera.eye),
            old
        );
    }
    assert!(received(&room).install(&mut guest, 313, true).is_err());
}

#[test]
fn server_feedback_uses_guest_indices_without_charging_damage_or_reward_twice() {
    let room = full(Mode::Deathmatch);
    let mut guest = Training::new(&[], false);
    let mut frame = received(&room);
    frame.players[0].player.deaths = 1;
    frame.players[0].player.hp = 0;
    frame.players[1].player.kills = 1;
    frame.scores = [0, 1];
    frame.install(&mut guest, 86, true).unwrap();
    guest.show_event(Event::Hurt {
        owner: 86,
        target: 21,
        amount: 31,
        head: true,
        lethal: true,
        fall: false,
    });
    assert_eq!(
        guest.feed[0].message,
        Message::Elimination {
            owner: Some(0),
            victim: 1
        }
    );
    assert_eq!(guest.players[1].deaths, 1);
    assert_eq!(guest.players[0].kills, 1);
    assert_eq!(guest.scores, [0, 1]);
    assert!(guest.hit_left > 0.);
}
