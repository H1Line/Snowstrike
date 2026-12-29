use super::*;
use snowstrike::arena::timber::Kind as Part;

fn game() -> Training {
    let mut g = Training::practice(
        &[],
        Practice {
            mode: Mode::Mega,
            bots: 1,
            ..Default::default()
        },
        19898,
    );
    g.players[0].respawn(vec3(0., 0.1, 189.), 0.);
    g
}

#[test]
fn four_build_keys_use_the_last_press_and_do_not_repeat_when_held() {
    for (key, kind) in [
        (KeyQ, Part::Wall),
        (KeyX, Part::Floor),
        (KeyZ, Part::Stairs),
        (KeyV, Part::Roof),
    ] {
        let mut c = Controls::default();
        let mut g = game();
        tap(&mut c, &mut g, Key(KeyX));
        c.button(&mut g, Key(key), true);
        g.step(c.sample(&g));
        let wood = &g.arena.outskirts.as_ref().unwrap().timber;
        assert_eq!(wood.pieces().len(), 1);
        assert_eq!(wood.pieces()[0].key.kind, kind);
        assert_eq!(c.sample(&g).build, None);
        c.button(&mut g, Key(key), false);
        assert!(!c.ui.build_held.contains(&true));
    }
}

#[test]
fn editing_cancels_windup_and_clicking_an_empty_panel_restores_it_without_firing() {
    let mut c = Controls::default();
    let mut g = game();
    tap(&mut c, &mut g, Key(KeyQ));
    g.step(c.sample(&g));
    g.players[0].yaw = 0.28;
    g.players[0].pitch = 0.2;
    c.button(&mut g, LeftMouse, true);
    g.step(c.sample(&g));
    assert_eq!(g.players[0].hand.wind, 1);
    c.button(&mut g, Key(KeyG), true);
    c.button(&mut g, LeftMouse, false);
    g.step(c.sample(&g));
    assert_eq!(g.players[0].hand.shots, 0);
    assert_eq!(g.players[0].hand.wind, 0);
    assert!(g.guide.is_none());
    assert_eq!(c.ui.selected_timber(&g).unwrap().sector, 0);
    for mask in [14, 15] {
        tap(&mut c, &mut g, LeftMouse);
        let input = c.sample(&g);
        assert_eq!(input.build, Some(Build::Edit));
        assert_eq!(input.fire, Trigger::Cancel);
        g.step(input);
        assert_eq!(c.ui.selected_timber(&g).unwrap().piece.mask, mask);
        assert_eq!(c.sample(&g).build, None);
    }
    // Both buttons can go down and up between simulation ticks.
    c.button(&mut g, LeftMouse, true);
    c.button(&mut g, Key(KeyG), false);
    assert_eq!(c.ui.selected_timber(&g), None);
    g.step(c.sample(&g));
    g.step(c.sample(&g));
    c.button(&mut g, LeftMouse, false);
    g.step(c.sample(&g));
    assert_eq!(g.players[0].hand.shots, 0);
    tap(&mut c, &mut g, LeftMouse);
    g.step(c.sample(&g));
    assert_eq!(g.players[0].hand.shots, 1);
}

#[test]
fn edit_does_not_leak_into_the_tablet_pause_death_or_other_modes() {
    let mut c = Controls::default();
    let mut g = game();
    c.button(&mut g, Key(KeyG), true);
    tap(&mut c, &mut g, Key(KeyI));
    tap(&mut c, &mut g, Key(KeyQ));
    tap(&mut c, &mut g, Key(Escape));
    assert_eq!(c.sample(&g).build, None);
    assert!(!c.ui.build_held.contains(&true));
    tap(&mut c, &mut g, Key(KeyX));
    c.button(&mut g, Key(KeyG), true);
    c.unfocus(&mut g);
    assert!(g.paused);
    assert_eq!(c.sample(&g).build, None);
    assert!(!c.ui.build_held.contains(&true));
    g.pause(false);
    c.button(&mut g, Key(KeyG), true);
    g.players[0].hp = 0;
    tap(&mut c, &mut g, LeftMouse);
    assert_eq!(c.sample(&g).build, None);
    assert!(!c.ui.build_held.contains(&true));
    let mut lane = Training::new(&[], false);
    c.ui.bindings[Action::Heal as usize] = Key(KeyQ);
    tap(&mut c, &mut lane, Key(KeyQ));
    tap(&mut c, &mut lane, Key(KeyG));
    tap(&mut c, &mut lane, LeftMouse);
    let input = c.sample(&lane);
    assert!(input.heal);
    assert_eq!(input.fire, Trigger::Tap);
    assert_eq!(input.build, None);
}

#[test]
fn mega_deflection_skips_construction_and_custom_bindings() {
    let mut ui = Overlay::default();
    ui.bindings[Action::Heal as usize] = Key(KeyH);
    assert_eq!(ui.response_key(0, Mode::Deathmatch), Key(KeyG));
    for challenge in 0..RESPONSE_COUNT {
        let key = ui.response_key(challenge, Mode::Mega);
        assert!(!BUILD_KEYS.contains(&key));
        assert!(!ui.bindings.contains(&key));
    }
    assert_eq!(ui.response_key(0, Mode::Mega), Key(KeyJ));
    assert_eq!(ui.response_key(RESPONSE_COUNT - 1, Mode::Mega), Key(KeyJ));
}
