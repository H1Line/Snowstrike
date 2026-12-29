use super::*;
use crate::interface::delivery::Screen;
use glam::{Vec3, vec2, vec3};
use snowstrike::{
    training::{
        Mode,
        mega::{Product, Stage, supply::Package},
    },
    view::Camera,
};

#[test]
#[ignore = "requires a DX12 adapter on Windows or EGL on Linux"]
fn render_delivery_tablet_live_models_map_and_deployment() -> Result<()> {
    let mut renderer = pollster::block_on(Renderer::new(None))?;
    let mut ui = Overlay::default();
    let mut game = Training::practice(
        &[],
        Practice {
            mode: Mode::Mega,
            ..Default::default()
        },
        19898,
    );
    game.settings.fx = false;
    game.players[0].respawn(vec3(0., 0.1, 189.), 0.);
    game.players[0].heals = 7;
    game.step(Input::default());
    game.update_view(DT as f32);
    game.view.camera = Camera {
        eye: vec3(0., 1.5, 189.),
        orientation: glam::Quat::IDENTITY,
        fov: 75.,
    };
    ui.delivery.screen = Screen::Tablet;
    renderer.draw(&game, &ui)?;
    let tablet = renderer.pixels()?;
    ui.delivery.selected = 1;
    renderer.draw(&game, &ui)?;
    let heal = renderer.pixels()?;
    let at = vec3(0., 0., 186.35);
    let order = Package {
        id: 1,
        owner: 1,
        team: 0,
        product: Product::Salvo,
        stage: Stage::Ready,
        position: at,
        origin: Vec3::ZERO,
        duration: 20.,
        time: 0.,
        charges: 2,
    };
    game.rules.mega.as_mut().unwrap().supply.orders.push(order);
    ui.delivery.screen = Screen::Target;
    ui.cursor = vec2(540., 277.);
    renderer.draw(&game, &ui)?;
    let map = renderer.pixels()?;
    ui.delivery.screen = Screen::Closed;
    renderer.draw(&game, &ui)?;
    let launcher = renderer.pixels()?;
    game.rules.mega.as_mut().unwrap().supply.orders[0].stage = Stage::Box;
    renderer.draw(&game, &ui)?;
    let parcel = renderer.pixels()?;
    assert_eq!(rgb(&tablet, 78, 300), [116; 3]);
    assert!(rgb(&tablet, 116, 340)[1] > 160);
    assert!(rgb(&tablet, 416, 340)[1] < 90);
    assert!(rgb(&heal, 116, 340)[1] < 90);
    assert!(rgb(&heal, 416, 340)[1] > 160);
    assert!(rgb(&tablet, 790, 497)[1] < 100);
    assert!(rgb(&heal, 790, 497)[1] > 160);
    // Both 3D portraits and the larger selected preview share the same atlas.
    let red = rgb(&tablet, 250, 270);
    assert!(red[0] > red[1] + 35);
    let green = rgb(&tablet, 558, 310);
    assert!(green[1] > green[0] && green[0] > green[2]);
    assert!(rgb(&heal, 870, 292)[1] > rgb(&tablet, 870, 292)[1] + 30);
    assert_eq!(rgb(&map, 540, 277), [244, 250, 255]);
    assert_eq!(rgb(&map, 431, 610), [255, 208, 136]);
    assert_eq!(rgb(&map, 714, 601), [244, 250, 255]);
    assert_eq!(rgb(&launcher, 150, 26), [240, 218, 255]);
    assert!(rgb(&launcher, 558, 310)[0] > 180);
    assert!(rgb(&parcel, 576, 247)[2] > 200);
    let changed = (100..430)
        .flat_map(|y| (432..720).map(move |x| (x, y)))
        .filter(|&(x, y)| rgb(&launcher, x, y) != rgb(&parcel, x, y))
        .count();
    assert!(changed > 10000, "{changed} changed pixels in deployment");
    Ok(())
}
