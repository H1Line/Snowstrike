use super::*;
use crate::interface::network::Panel;
use crate::session::Launch;
use snowstrike::net::{Address, DEFAULT_PORT, Online};

fn lobby(leader: i32) -> (Controls, Training) {
    let mut c = Controls::default();
    let mut g = Training::new(&[], false);
    g.lobby = true;
    g.online = Some(Online::default());
    g.online.as_mut().unwrap().leader = Some(leader);
    c.ui.from_setup = true;
    tap(&mut c, &mut g, Key(Escape));
    assert!(g.paused);
    assert_eq!(c.ui.page, Page::Online);
    (c, g)
}

#[test]
fn arrow_keys_cannot_start_a_match_and_guest_has_only_resume() {
    let (mut c, mut g) = lobby(1);
    assert!(g.is_leader());
    let panel = Panel::new(&g, &c.ui);
    assert_eq!(panel.rows[0].label, "Начать матч");
    for key in [ArrowLeft, ArrowRight] {
        tap(&mut c, &mut g, Key(key));
        assert!(!c.ui.clicked);
    }
    let [x, y, ..] = panel.rows[0].rect;
    c.ui.hover(&mut g, vec2(x + 5., y + 6.));
    c.right_mouse(&mut g, true);
    c.scroll(&mut g, 1.);
    assert!(!c.ui.clicked);
    tap(&mut c, &mut g, Key(Enter));
    assert!(c.ui.clicked);
    let (mut c, mut g) = lobby(2);
    let panel = Panel::new(&g, &c.ui);
    assert_eq!(panel.rows.len(), 3);
    assert_eq!(panel.rows[0].label, "Вернуться к разминке");
    assert_eq!(panel.rows[0].rect[2], 544.);
    click(&mut c, &mut g, x + 5., y + 6.);
    assert!(!g.paused && g.lobby);
    assert_eq!(c.sample(&g).fire, Trigger::Up);
}

#[test]
fn online_settings_keep_the_drag_and_return_to_the_room() {
    let (mut c, mut g) = lobby(2);
    tap(&mut c, &mut g, Key(ArrowDown));
    tap(&mut c, &mut g, Key(Enter));
    assert_eq!(c.ui.page, Page::Settings);
    c.ui.hover(&mut g, vec2(522., 229.));
    c.button(&mut g, LeftMouse, true);
    assert_eq!(g.settings.volume, 0);
    for _ in 0..5 {
        let input = c.sample(&g);
        assert_eq!(input.movement.wish, Vec2::ZERO);
        assert!(c.ui.dragging);
    }
    c.ui.hover(&mut g, vec2(640., 229.));
    c.button(&mut g, LeftMouse, false);
    assert_eq!(g.settings.volume, 50);
    assert!(!c.ui.dragging);
    tap(&mut c, &mut g, Key(Escape));
    assert!(g.paused);
    assert_eq!(c.ui.page, Page::Online);
    tap(&mut c, &mut g, Key(Escape));
    assert!(!g.paused);
    c.button(&mut g, Key(KeyW), true);
    c.button(&mut g, LeftMouse, true);
    c.unfocus(&mut g);
    assert_eq!(c.ui.page, Page::Online);
    assert_eq!(c.sample(&g).movement.wish, Vec2::ZERO);
    tap(&mut c, &mut g, Key(Escape));
    assert_eq!(c.sample(&g).fire, Trigger::Up);
}

#[test]
fn cancel_before_launch_and_disconnect_clear_the_session_without_losing_the_kit() {
    let mut c = Controls::default();
    let mut g = Training::new(&[Kind::Smoke], false);
    c.ui.show_practice(&mut g);
    let launch = Launch::Join(Address::parse("localhost", DEFAULT_PORT).unwrap());
    c.ui.connect(&mut g, launch.clone());
    assert!(c.ui.in_session(&g));
    click(&mut c, &mut g, 450., 571.);
    assert!(!c.ui.in_session(&g));
    assert!(c.ui.network.launch.is_none());
    assert_eq!(g.kinds, [Kind::Snow, Kind::Smoke]);
    c.ui.connect(&mut g, launch);
    c.disconnected(&mut g, "Нет ответа".to_owned());
    assert_eq!(c.ui.network.error, "Нет ответа");
    assert!(!c.ui.in_session(&g) && g.paused && !c.ui.exit);
    assert_eq!(g.kinds, [Kind::Snow, Kind::Smoke]);
}

#[test]
fn selected_host_address_and_team_size_stay_inside_the_warmup_panel() {
    let (mut c, mut g) = lobby(1);
    c.ui.network.addresses = [1, 2, 3].map(|n| ([192, 168, 1, n], 28998).into()).to_vec();
    let panel = Panel::new(&g, &c.ui);
    assert_eq!(panel.rows.len(), 6);
    let [x, y, ..] = panel.rows[4].rect;
    click(&mut c, &mut g, x + 3., y + 10.);
    assert_eq!(c.ui.network.address, 1);
    tap(&mut c, &mut g, Key(ArrowLeft));
    assert_eq!(c.ui.network.address, 0);
    c.scroll(&mut g, -1.);
    assert_eq!(c.ui.network.address, 2);
    let panel = Panel::new(&g, &c.ui);
    assert_eq!(panel.rows[4].value.as_deref(), Some("192.168.1.3:28998"));
    let mut g = Training::practice(
        &[],
        Practice {
            mode: Mode::Mega,
            bots: 19,
            ..Default::default()
        },
        99,
    );
    g.lobby = true;
    g.online = Some(Online::default());
    let panel = Panel::new(&g, &c.ui);
    assert_eq!(panel.top, 6.);
    for row in panel.rows {
        let [_, y, _, h] = row.rect;
        assert!(y > panel.top && y + h < panel.top + panel.height);
    }
    g.pause(false);
    for key in [KeyQ, KeyG, KeyI, Digit6] {
        tap(&mut c, &mut g, Key(key));
        assert!(!c.ui.delivery.open());
        assert!(c.sample(&g).build.is_none());
    }
}
