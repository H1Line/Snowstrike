use super::*;
use crate::weapons::{Gadget, Gun};
use glam::{Vec3, vec2};

fn player() -> Player {
    let mut p = Player::new(4, 1, Vec3::ZERO, 0.);
    p.guns = Arsenal::new(Gun::Polar, Gun::Guided).with_gadget(Some(Gadget::Turret));
    p
}

fn moving(seq: u32) -> Command {
    Command {
        seq,
        stamp: seq + 10,
        walk: Vec2::Y,
        yaw: seq as f64 / 20.,
        item: HANDS,
        ..Default::default()
    }
}

#[test]
fn byte_for_byte_session_gd_including_both_double_precision_angles() {
    // Produced by Networking/session.gd::pack_inputs on Godot 4.6.1.
    let bytes = [
        0xab, 1, 0, 0, 0xa4, 6, 0, 0, 0, 0, 0xc0, 0x3e, 0, 0, 0x40, 0xbf, 0xc3, 0x53, 0x71, 0x3d,
        0x0a, 0xd7, 0xf3, 0xbf, 0, 0, 0, 0, 0, 0, 0xd4, 0x3f, 0xb3, 5, 9, 13,
    ];
    let expected = Command {
        seq: 427,
        stamp: 1700,
        walk: vec2(0.375, -0.75),
        yaw: -1.24000000001,
        pitch: 0.3125,
        flags: 1459,
        item: 9,
        action: 13,
    };
    assert_eq!(expected.encode(), bytes);
    assert_eq!(Command::decode(&bytes), expected);
}

#[test]
fn round_trip_slots_ammo_and_short_presses_without_equipping_unowned_items() {
    let p = player();
    for (slot, item) in Slot::ORDER.into_iter().zip([7, 8, 9, 13, 11]) {
        for kind in std::iter::once(Kind::Snow).chain(SPECIAL) {
            let input = Input {
                movement: Movement {
                    run: true,
                    duck: true,
                    jump_pressed: true,
                    dash_pressed: true,
                    ..Default::default()
                },
                heal: true,
                assist: true,
                fire: Trigger::Tap,
                slot: Some(slot),
                ammo: Some(kind),
                ..Default::default()
            };
            let c = Command::capture(&p, input, 10, 9);
            assert!(c.valid(9));
            assert_eq!(c.item, item);
            let restored = c.input(&p.guns);
            assert_eq!(restored.ammo, input.ammo);
            assert_eq!(restored.slot, input.slot);
            assert_eq!(restored.fire, Trigger::Tap);
            assert!(restored.heal && restored.assist);
            let m = restored.movement;
            assert!(m.jump && m.jump_pressed && m.dash_pressed && m.run && m.duck && m.board);
            if slot != Slot::Hands && slot != Slot::Blade {
                assert!(c.input(&Arsenal::default()).slot.is_none());
            }
        }
    }
    let reload = Command::capture(
        &p,
        Input {
            reload: true,
            ..Default::default()
        },
        4,
        0,
    );
    assert_eq!(reload.action, 8);
    assert!(reload.input(&p.guns).reload);
    assert_eq!(reload.input(&p.guns).ammo, None);
    for kind in [Kind::Healing, Kind::Shard] {
        assert_eq!(
            Command::capture(
                &p,
                Input {
                    ammo: Some(kind),
                    ..Default::default()
                },
                1,
                0
            )
            .action,
            0
        );
    }
}

#[test]
fn invalid_inputs_cannot_advance_the_queue_or_poison_the_next_sequence() {
    let c = moving(1);
    let mut q = Queue::default();
    for bad in [
        Command { yaw: f64::NAN, ..c },
        Command { yaw: -100., ..c },
        Command {
            pitch: f64::INFINITY,
            ..c
        },
        Command {
            pitch: 1.550001,
            ..c
        },
        Command {
            walk: Vec2::ONE,
            ..c
        },
        Command {
            walk: vec2(f32::NAN, 0.),
            ..c
        },
        Command { item: 14, ..c },
        Command { action: 14, ..c },
        Command { flags: 4096, ..c },
        Command {
            stamp: 0x80000000,
            ..c
        },
        moving(0),
        moving(600),
    ] {
        q.accept(&bad.encode());
    }
    q.accept(&c.encode()[..35]);
    q.accept(&c.encode().repeat(5));
    assert!(q.queue.is_empty());
    assert!(
        Command {
            pitch: -1.55,
            flags: 4095,
            item: 13,
            action: 13,
            ..moving(599)
        }
        .valid(0)
    );
    q.accept(&c.encode());
    q.accept(&c.encode());
    assert_eq!(q.queue.len(), 1);
    assert_eq!(q.ack(), 0);
    q.next_input(&mut player(), 25);
    assert_eq!(q.ack(), 1);
}

#[test]
fn losing_three_packets_and_repeating_a_batch_keeps_the_release_angle() {
    let mut pending = Pending::default();
    let mut q = Queue::default();
    let mut p = player();
    for seq in 1..=8 {
        pending.push(Command {
            flags: if seq < 6 { FIRE } else { 0 },
            ..moving(seq)
        });
        if seq == 4 || seq == 8 {
            let packet = pending.packet();
            assert_eq!(packet.len(), 144);
            q.accept(&packet);
            q.accept(&packet);
        }
    }
    for (seq, trigger) in [(5, Trigger::Held), (6, Trigger::Up), (8, Trigger::Up)] {
        assert_eq!(q.next_input(&mut p, 20).fire, trigger);
        assert_eq!(q.ack(), seq);
        assert_eq!(p.yaw, moving(seq).yaw as f32);
        pending.acknowledge(q.ack());
    }
    assert!(pending.packet().is_empty());
    for i in 1..=120 {
        pending.push(moving(i));
    }
    assert_eq!(pending.commands.len(), 100);
    assert_eq!(&pending.packet()[..RECORD], &moving(117).encode());
}

#[test]
fn keep_distinct_actions_and_consume_at_most_one_per_tick() {
    let mut q = Queue::default();
    let mut p = player();
    for n in 1..=9 {
        q.accept(
            &Command {
                flags: PRESS | JUMP | HEAL | GRAB,
                ..moving(n)
            }
            .encode(),
        );
    }
    for n in 4..=9 {
        let c = q.next_input(&mut p, 20);
        assert_eq!(q.ack(), n);
        assert!(c.heal && c.movement.jump_pressed && c.movement.grab_pressed);
    }
    let c = q.next_input(&mut p, 20);
    assert!(!c.heal && !c.movement.jump_pressed && !c.movement.grab_pressed);
    assert!(c.movement.jump);
}

#[test]
fn stop_single_actions_during_loss_then_cancel_after_twelve_missing_ticks() {
    let mut q = Queue::default();
    let mut p = player();
    p.ping_ms = 50;
    q.accept(
        &Command {
            flags: FIRE | TAP | DASH | HEAL,
            action: RELOAD,
            ..moving(1)
        }
        .encode(),
    );
    let input = q.next_input(&mut p, 1000);
    assert!(input.heal && input.movement.dash_pressed && input.reload);
    assert_eq!(input.fire, Trigger::Tap);
    assert_eq!(p.view_age, 11);
    for _ in 0..12 {
        let input = q.next_input(&mut p, 1010);
        assert!(!input.heal && !input.movement.dash_pressed && !input.reload);
        assert_eq!(input.fire, Trigger::Up);
        assert_eq!(input.movement.wish, Vec2::Y);
        assert_eq!(p.view_age, 0);
    }
    for _ in 0..300 {
        let idle = q.next_input(&mut p, 1020);
        assert_eq!(idle.fire, Trigger::Cancel);
        assert_eq!(idle.movement.wish, Vec2::ZERO);
    }
    p.ping_ms = 1000;
    q.accept(&moving(2).encode());
    q.next_input(&mut p, 1001);
    assert_eq!(p.view_age, 18);
    q.accept(&moving(3).encode());
    q.next_input(&mut p, 1);
    assert_eq!(p.view_age, 0);
}
