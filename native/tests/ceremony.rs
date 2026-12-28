use glam::{Vec3, vec3};
use snowstrike::{
    DT,
    throws::Kind,
    training::{Input, Practice, Training},
    view::actor::{Actor, Face},
    weapons::{Arsenal, Gadget, Slot},
};

fn final_match(bots: usize, scores: [u8; 2]) -> Training {
    let mut game = Training::practice(
        &[],
        Practice {
            bots,
            ..Default::default()
        },
        73,
    );
    game.time = DT;
    game.scores = scores;
    game.step(Input::default());
    assert!(game.finished());
    game
}

#[test]
fn ranking_breaks_kill_ties_by_deaths_and_leaves_play_state_alone() {
    let mut game = final_match(9, [17, 5]);
    for (p, (kills, deaths)) in game.players.iter_mut().filter(|p| p.team == 0).zip([
        (2, 1),
        (4, 2),
        (4, 0),
        (2, 1),
        (5, 2),
    ]) {
        p.kills = kills;
        p.deaths = deaths;
    }
    let top = &mut game.players[8];
    top.hp = 0;
    top.hand.kind = Kind::Ice;
    top.guns = Arsenal::default().with_gadget(Some(Gadget::Rocket));
    top.guns.slot = Slot::Gadget;
    let at = top.position;
    game.update_view(0.);
    let stage = game.ceremony.as_ref().unwrap();
    assert_eq!(
        stage.winners.iter().map(|p| p.id).collect::<Vec<_>>(),
        [-8, -4, -2, 1, -6]
    );
    assert_eq!(stage.winners[0].position, Vec3::ZERO);
    assert_eq!(stage.winners[0].guns.active_gadget(), Some(Gadget::Rocket));
    assert_eq!(stage.winners[0].hand.kind, Kind::Ice);
    assert_eq!(stage.winners[0].hp, 100);
    assert_eq!(game.players[8].hp, 0);
    assert_eq!(game.players[8].position, at);
    for (i, x) in [0., -1.23, 1.23, -2.68, 2.68].into_iter().enumerate() {
        assert!((stage.winners[i].position.x - x).abs() < 0.0001);
    }
}

#[test]
fn camera_moves_in_for_even_teams_then_resets_after_nine_seconds() {
    let mut game = final_match(7, [1, 5]);
    game.update_view(0.);
    let stage = game.ceremony.as_ref().unwrap();
    assert_eq!(stage.team, 1);
    for (p, x) in stage.winners.iter().zip([-0.5875, 0.5875, -1.9275, 1.9275]) {
        assert!((p.position.x - x).abs() < 0.00001);
    }
    let start = vec3(0.65, 0.28, 7.7);
    let finish = vec3(0., 0.62, 4.7);
    assert_eq!(game.view.camera.eye, start);
    assert_eq!(game.view.camera.fov, 43.);
    game.update_view(0.675);
    assert!(game.view.camera.eye.distance(start.lerp(finish, 0.875)) < 0.0001);
    game.update_view(0.7);
    assert!(game.view.camera.eye.distance(finish) < 0.0001);
    let middle = game.view.camera.screen(Vec3::Y * 0.96).unwrap();
    assert!((middle.x - 576.).abs() + (middle.y - 324.).abs() < 0.001);
    for _ in 0..539 {
        game.step(Input::default());
    }
    assert!(game.ceremony.is_some());
    game.step(Input::default());
    assert!(!game.finished() && game.ceremony.is_none());
    assert_eq!(game.end_left, 9.);
    assert_eq!(game.scores, [0; 2]);
}

#[test]
fn draws_and_empty_winning_sides_have_no_podium() {
    for scores in [[3, 3], [0, 2]] {
        let mut game = final_match(0, scores);
        game.update_view(0.5);
        assert!(game.ceremony.is_none());
    }
}

#[test]
fn expressions_on_the_podium_follow_the_atlas_and_are_staggered_by_rank() {
    let p = &final_match(0, [1, 0]).players[0];
    for (t, face) in [
        (0., Face::Rest),
        (1.77, Face::Half),
        (1.82, Face::Closed),
        (2.5, Face::Left),
        (4.33, Face::Smile),
        (4.65, Face::Grin),
        (4.9, Face::HalfSmile),
        (5.01, Face::Laugh),
        (8., Face::Right),
    ] {
        assert_eq!(Actor::portrait(p, t, 0).face, face);
        assert_eq!(Actor::portrait(p, t + 12.6, 0).face, face);
    }
    assert_eq!(Actor::portrait(p, 4.31, 1).face, Face::Laugh);
    assert_eq!(Actor::portrait(p, 4.31, 2).face, Face::Smile);
}
