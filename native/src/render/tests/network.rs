use super::*;
use snowstrike::net::Online;

#[test]
#[ignore = "requires a DX12 adapter on Windows or EGL on Linux"]
fn render_online_join_warmup_and_match_without_offline_restart() -> Result<()> {
    let mut renderer = pollster::block_on(Renderer::new(None))?;
    let mut game = Training::new(&[], false);
    let mut ui = Overlay::default();
    ui.page = Page::Online;
    ui.network.destination = "127.0.0.1:28998".into();
    ui.network.seconds = 8;
    game.pause(true);
    let mut frame = |game: &Training, ui: &Overlay| {
        renderer.draw(game, ui)?;
        renderer.pixels()
    };
    let gold = [255, 208, 136];
    let dark = [26; 3];
    let joining = frame(&game, &ui)?;
    assert_eq!(rgb(&joining, 800, 570), gold);
    assert_eq!(rgb(&joining, 800, 430), dark);
    game.online = Some(Online::default());
    game.online.as_mut().unwrap().leader = Some(1);
    game.lobby = true;
    game.pause(false);
    let hud = frame(&game, &ui)?;
    assert_eq!(rgb(&hud, 510, 30), gold);
    assert_eq!(rgb(&hud, 635, 30), [244, 250, 255]);
    game.pause(true);
    ui.network.addresses = vec!["127.0.0.1:28998".parse()?];
    // Two players on opposite sides, one row and a local address.
    let host = frame(&game, &ui)?;
    assert_eq!(rgb(&host, 493, 446), gold);
    assert_eq!(rgb(&host, 600, 435), [46; 3]);
    assert_eq!(rgb(&host, 817, 350), [46; 3]);
    assert_eq!(rgb(&host, 309, 270), [255, 133, 99]);
    assert_eq!(rgb(&host, 588, 270), [133, 219, 255]);
    ui.network.addresses.clear();
    game.online.as_mut().unwrap().leader = Some(2);
    let guest = frame(&game, &ui)?;
    assert_eq!(rgb(&guest, 500, 391), gold);
    assert_eq!(rgb(&guest, 798, 391), gold);
    assert_eq!(rgb(&guest, 798, 361), dark);
    game.lobby = false;
    let pause = frame(&game, &ui)?;
    assert_eq!(rgb(&pause, 740, 204), gold);
    assert_eq!(rgb(&pause, 740, 246), [46; 3]);
    assert_eq!(rgb(&pause, 740, 298), dark);
    assert_eq!(rgb(&pause, 740, 353), [46; 3]);
    Ok(())
}
