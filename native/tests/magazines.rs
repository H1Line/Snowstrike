use glam::{Vec3, vec2};
use snowstrike::{
    DT,
    arena::Arena,
    player::{Player, Trigger},
    simulation::Simulation,
    throws::Kind,
    training::{Input, Training},
    view::{CENTER, Hands, ZOOMS},
    weapons::{Arsenal, Gun, Gun::*, Slot},
};

fn lane(guns: &[Gun]) -> Training {
    let mut g = Training::new(
        &[
            Kind::Ice,
            Kind::Grenade,
            Kind::Bounce,
            Kind::Stone,
            Kind::Transfer,
        ],
        false,
    );
    g.players[0].guns = Arsenal::from_guns(guns.iter().copied());
    g
}

fn switch(g: &mut Training, slot: Slot) {
    g.step(Input {
        slot: Some(slot),
        ..Input::default()
    });
}

#[test]
fn original_switch_delay_reload_ticks_and_special_volley_cost() {
    // Player.equip plus Snowballs.launch at 60 Hz. One magazine and one bag
    // charge per launch, even for the seven projectiles of the Avalanche.
    for (gun, pellets, reload, stock, power) in [
        (Frost, 1, 66, 16, 16),
        (Blizzard, 1, 76, 16, 11),
        (Flurry, 1, 92, 16, 8),
        (Avalanche, 7, 54, 9, 8),
        (Icicle, 1, 53, 8, 37),
        (Snowstorm, 1, 106, 16, 9),
        (Lobber, 1, 52, 7, 44),
        (Polar, 1, 48, 4, 58),
        (Guided, 1, 51, 6, 22),
    ] {
        let mut sim = Simulation::default();
        let arena = Arena::default();
        let mut players = [Player::new(1, 0, Vec3::ZERO, 0.)];
        players[0].hand.bag[1] = 16;
        players[0].guns = Arsenal::from_guns([gun]);
        for i in 0..=14 {
            players[0].equip_slot(false, Some(gun.slot()), false, None);
            sim.launch(&arena, &mut players, 0, Trigger::Held);
            assert_eq!(sim.balls.len(), if i < 14 { 0 } else { pellets }, "{gun:?}");
        }
        sim.balls.clear();
        players[0].equip(false, Some(Kind::Ice));
        assert_eq!(players[0].guns.refill, gun.reload_time());
        for _ in 1..reload {
            players[0].equip(false, None);
            sim.launch(&arena, &mut players, 0, Trigger::Held);
            assert!(sim.balls.is_empty());
            assert_eq!(players[0].kind(), Kind::Snow);
        }
        players[0].equip(false, None);
        assert_eq!(players[0].guns.refill, 0., "{gun:?}");
        assert_eq!(players[0].rounds(gun), stock);
        players[0].hand.cooldown = 0.;
        sim.launch(&arena, &mut players, 0, Trigger::Tap);
        assert_eq!(sim.balls.len(), pellets);
        for b in &sim.balls {
            assert_eq!(
                (b.shot.kind, b.power, b.launcher),
                (Kind::Ice, power, snowstrike::throws::Launcher::Gun(gun))
            );
        }
        assert_eq!(players[0].hand.bag[1], 15);
        assert_eq!(players[0].rounds(gun), stock - 1);
    }
}

#[test]
fn hands_regular_and_guided_remember_compatible_ammo_and_filter_the_wheel() {
    let mut g = lane(&[Polar, Blizzard, Guided, Frost]);
    assert_eq!(
        g.players[0].guns.equipped().collect::<Vec<_>>(),
        [Polar, Guided]
    );
    for k in [Kind::Ice, Kind::Stone] {
        g.step(Input {
            ammo: Some(k),
            ..Input::default()
        });
    }
    switch(&mut g, Slot::Primary);
    assert_eq!(g.players[0].kind(), Kind::Ice);
    assert_eq!(g.wheel_kinds(), [Kind::Snow, Kind::Ice, Kind::Bounce]);
    for kind in [Kind::Grenade, Kind::Stone, Kind::Transfer, Kind::Frost] {
        g.step(Input {
            ammo: Some(kind),
            ..Input::default()
        });
        assert_eq!(g.players[0].guns.refill, 0.);
    }
    switch(&mut g, Slot::Secondary);
    assert_eq!(
        g.wheel_kinds(),
        [Kind::Snow, Kind::Ice, Kind::Bounce, Kind::Stone]
    );
    assert_eq!(g.players[0].kind(), Kind::Stone);
    switch(&mut g, Slot::Hands);
    assert_eq!(g.players[0].kind(), Kind::Stone);
    g.step(Input {
        ammo: Some(Kind::Grenade),
        ..Input::default()
    });
    switch(&mut g, Slot::Blade);
    assert_eq!(g.players[0].kind(), Kind::Snow);
    switch(&mut g, Slot::Hands);
    assert_eq!(g.players[0].kind(), Kind::Grenade);
    g.players[0].hand.bag[Kind::Grenade as usize] = 0;
    g.step(Input::default());
    assert_eq!(g.players[0].kind(), Kind::Snow);
    switch(&mut g, Slot::Primary);
    assert_eq!(g.players[0].kind(), Kind::Ice);
    switch(&mut g, Slot::Secondary);
    assert_eq!(g.players[0].kind(), Kind::Stone);
}

#[test]
fn refill_override_cancel_respawn_and_fresh_round() {
    let mut g = lane(&[Polar, Guided]);
    let p = &mut g.players[0];
    p.equip(false, Some(Kind::Stone));
    p.hand.bag[Kind::Stone as usize] = 1;
    switch(&mut g, Slot::Secondary);
    g.players[0].hand.cooldown = 0.;
    g.step(Input {
        fire: Trigger::Tap,
        ..Input::default()
    });
    assert_eq!(g.players[0].rounds(Guided), 0);
    assert_eq!(g.players[0].guns.stock(Guided), 5);
    g.step(Input::default());
    assert_eq!(g.players[0].guns.refill, Guided.reload_time());
    g.step(Input {
        ammo: Some(Kind::Bounce),
        ..Input::default()
    });
    assert_eq!(g.players[0].guns.refill, Guided.reload_time() - DT);
    for _ in 0..50 {
        g.step(Input::default());
    }
    let p = &mut g.players[0];
    assert_eq!(p.kind(), Kind::Bounce);
    assert_eq!(p.rounds(Guided), 6);
    p.equip(false, Some(Kind::Ice));
    assert!(p.guns.refill > 0.);
    switch(&mut g, Slot::Primary);
    assert_eq!(g.players[0].guns.refill, 0.);
    assert_eq!(g.players[0].kind(), Kind::Bounce);
    g.players[0].hand.cooldown = 0.;
    g.step(Input {
        fire: Trigger::Tap,
        ..Input::default()
    });
    assert_eq!(g.sim.balls.last().unwrap().rebounds, 4);
    let p = &mut g.players[0];
    p.respawn(p.position, p.yaw);
    assert_eq!(p.guns.slot, Slot::Primary);
    assert_eq!(p.rounds(Polar), 3);
    assert_eq!(p.hand.bag[Kind::Bounce as usize], 11);
    g.restart();
    let p = &g.players[0];
    assert_eq!(p.guns.slot, Slot::Hands);
    assert_eq!(p.guns.stock(Polar), 4);
    assert_eq!(p.guns.stock(Guided), 6);
    assert_eq!(p.hand.bag[Kind::Bounce as usize], 12);
    assert_eq!(p.hand.bag[Kind::Stone as usize], 2);
}

#[test]
fn aim_centres_each_sight_and_scales_only_polar_fov_and_sensitivity() {
    let dt = DT as f32;
    for gun in Gun::ALL {
        let mut g = lane(&[gun]);
        switch(&mut g, gun.slot());
        g.view.aiming = true;
        for (index, power) in ZOOMS.into_iter().enumerate() {
            g.view.scope_index = index;
            g.motion.dash_ticks = 12;
            for _ in 0..30 {
                g.update_view(dt);
            }
            let factor = if gun == Polar { power } else { 1. };
            assert_eq!(g.view.zoom, factor);
            let ratio = (g.settings.fov.to_radians() * 0.5).tan()
                / (g.view.camera.fov.to_radians() * 0.5).tan();
            assert!((ratio - factor).abs() < 0.001);
            let hands = Hands::gun(gun, 0., &g.view);
            let centre = match gun {
                Blizzard | Icicle => 0.201,
                Polar => 0.226,
                Avalanche | Lobber | Snowstorm => 0.237,
                _ => 0.186,
            };
            let axis = hands.ball.transform_point3(Vec3::Y * centre);
            assert!(axis.truncate().length() < 0.00001);
            let p = &g.players[0];
            let impact = g.view.camera.screen(p.eye() + p.direction() * 10.).unwrap();
            assert!(impact.distance(CENTER) < 0.1);
        }
        let yaw = g.players[0].yaw;
        g.step(Input {
            look: vec2(50., 0.),
            ..Input::default()
        });
        let delta = 50. * g.settings.sensitivity * 0.00085 / g.view.zoom;
        assert!((yaw - g.players[0].yaw - delta).abs() < 0.000001);
        g.players[0].guns.refill = 0.7;
        g.update_view(0.22);
        assert_eq!(g.view.aim, 0.);
        g.players[0].guns.refill = 0.;
        g.update_view(0.22);
        assert_eq!(g.view.aim, 1.);
        switch(&mut g, Slot::Hands);
        assert!(!g.view.aiming);
        assert_eq!(g.view.zoom, 1.);
    }
}
