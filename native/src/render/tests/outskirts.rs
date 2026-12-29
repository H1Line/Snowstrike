use super::*;
use glam::{Quat, Vec3};
use snowstrike::{
    arena::{Arena, Map, outskirts::Storm},
    view::Camera,
};
use std::f32::consts::{FRAC_PI_2, PI};

#[test]
#[ignore = "requires a DX12 adapter on Windows or EGL on Linux"]
fn render_mega_full_roster_storm_countdown_and_escape_arrow() -> Result<()> {
    let mut renderer = pollster::block_on(Renderer::new(None))?;
    let mut ui = Overlay::default();
    let mut g = Training::practice(
        &[],
        Practice {
            mode: snowstrike::training::Mode::Mega,
            bots: 19,
            ..Default::default()
        },
        19898,
    );
    g.settings.fx = false;
    g.step(Input::default());
    g.update_view(DT as f32);
    renderer.draw(&g, &ui)?;
    let frame = renderer.pixels()?;
    let coral = [255, 133, 99];
    let blue = [133, 219, 255];
    let gold = [255, 208, 136];
    for x in [41, 70, 99] {
        assert_eq!(rgb(&frame, x, 33), coral);
    }
    assert_eq!(rgb(&frame, 631, 66), blue);
    for x in [466, 523, 580, 637] {
        assert_eq!(rgb(&frame, x, 87), [82; 3]);
    }
    ui.table = true;
    renderer.draw(&g, &ui)?;
    let board = renderer.pixels()?;
    for row in 0..10 {
        let y = 174 + row * 31;
        assert_eq!(rgb(&board, 247, y), coral);
        assert_eq!(rgb(&board, 587, y), blue);
    }
    ui.table = false;
    g.time = 225.;
    g.players[0].deaths = 2;
    g.step(Input::default());
    g.players[0].position = Vec3::new(0., 0.12, 189.);
    for _ in 0..30 {
        g.update_view(DT as f32);
    }
    g.view.camera.orientation = Quat::IDENTITY;
    renderer.draw(&g, &ui)?;
    let front = renderer.pixels()?;
    assert_eq!(rgb(&front, 41, 33), coral);
    assert_eq!(rgb(&front, 70, 33), [84; 3]);
    assert_eq!(rgb(&front, 99, 33), [84; 3]);
    assert_eq!(rgb(&front, 631, 66), gold);
    assert_eq!(rgb(&front, 466, 87), blue);
    assert_eq!(rgb(&front, 523, 87), gold);
    assert_eq!(rgb(&front, 580, 87), [82; 3]);
    assert_eq!(rgb(&front, 25, 418), coral);
    assert_eq!(rgb(&front, 576, 256), gold);
    Ok(())
}

#[test]
#[ignore = "requires a DX12 adapter on Windows or EGL on Linux"]
fn render_outskirts_quarters_trampolines_and_storm() -> Result<()> {
    let mut renderer = pollster::block_on(Renderer::new(None))?;
    let mut ui = Overlay::default();
    let mut game = Training::practice(
        &[],
        Practice {
            bots: 0,
            ..Default::default()
        },
        19898,
    );
    ui.show_practice(&mut game);
    game.arena = Arena::new(Map::Outskirts);
    game.settings.fx = false;
    // Mean RGB over 32 × 32 regions of the original 1152 × 648 captures.
    // The last three cameras look into, through and out of the final front.
    let samples = [
        [
            (204, 225, [164, 151, 111]),
            (579, 299, [177, 150, 158]),
            (400, 532, [200, 182, 222]),
            (844, 341, [115, 83, 96]),
        ],
        [
            (46, 364, [60, 64, 93]),
            (512, 303, [95, 91, 118]),
            (923, 248, [151, 149, 186]),
            (953, 477, [208, 190, 231]),
        ],
        [
            (282, 402, [144, 143, 153]),
            (528, 340, [75, 81, 138]),
            (705, 277, [115, 104, 133]),
            (1040, 360, [118, 100, 143]),
        ],
        [
            (88, 345, [149, 128, 164]),
            (586, 283, [158, 155, 197]),
            (698, 339, [173, 166, 209]),
            (918, 270, [149, 135, 164]),
        ],
        [
            (128, 364, [181, 173, 216]),
            (430, 421, [151, 138, 153]),
            (606, 169, [199, 190, 237]),
            (998, 556, [205, 187, 236]),
        ],
        [
            (111, 233, [189, 185, 233]),
            (318, 443, [107, 114, 152]),
            (568, 345, [209, 192, 236]),
            (840, 168, [147, 156, 204]),
        ],
        [
            (66, 225, [151, 148, 186]),
            (289, 346, [172, 164, 198]),
            (758, 208, [159, 162, 206]),
            (920, 392, [165, 161, 201]),
        ],
        [
            (275, 264, [203, 192, 239]),
            (482, 241, [191, 184, 234]),
            (646, 324, [180, 172, 219]),
            (768, 489, [117, 123, 164]),
        ],
        [
            (274, 292, [110, 107, 141]),
            (564, 262, [113, 99, 132]),
            (703, 382, [138, 127, 153]),
            (914, 276, [101, 105, 142]),
        ],
        [
            (94, 525, [127, 116, 145]),
            (356, 190, [172, 173, 219]),
            (527, 416, [185, 176, 217]),
            (842, 206, [206, 194, 239]),
        ],
        [
            (452, 350, [76, 174, 193]),
            (581, 329, [101, 132, 181]),
            (633, 361, [52, 94, 147]),
            (820, 202, [226, 203, 241]),
        ],
        [
            (211, 218, [75, 90, 136]),
            (544, 196, [59, 75, 121]),
            (660, 342, [191, 180, 223]),
            (945, 499, [218, 198, 238]),
        ],
        [
            (540, 245, [152, 156, 205]),
            (625, 220, [155, 155, 202]),
            (569, 427, [170, 100, 98]),
            (245, 362, [139, 135, 172]),
        ],
        [
            (292, 310, [148, 134, 117]),
            (543, 302, [122, 102, 120]),
            (708, 379, [207, 196, 237]),
            (853, 464, [175, 166, 217]),
        ],
        [
            (146, 199, [189, 214, 239]),
            (515, 371, [209, 227, 244]),
            (597, 441, [226, 203, 241]),
            (987, 262, [173, 201, 233]),
        ],
        [
            (98, 483, [162, 180, 201]),
            (467, 384, [172, 197, 222]),
            (658, 432, [198, 218, 236]),
            (1015, 455, [163, 181, 202]),
        ],
        [
            (126, 197, [207, 230, 255]),
            (472, 363, [207, 229, 254]),
            (789, 525, [251, 254, 255]),
            (1010, 148, [207, 230, 255]),
        ],
    ];
    let views = [
        [0., 1.68, 191., 0., 0.],
        [191., 1.68, 0., FRAC_PI_2, 0.],
        [0., 1.68, -191., PI, 0.],
        [-191., 1.68, 0., -FRAC_PI_2, 0.],
        [106., 45., 204., 0.39, -0.61],
        [182., 35., -132., 2.1, -0.4],
        [-71., 42., -169., 3.8, -0.4],
        [-162., 36., 92., -0.94, -0.44],
        [8., 1.68, 17., 0.4, 0.18],
        [-18., 38., 33., -0.57, -0.8],
        [0., 2.1, 164., 0., -0.45],
        [32., 4., 73., 0.5, 0.13],
        [124., 7., 67., 0.35, 0.08],
        [5., 4., 173., 0.58, 0.],
        [0., 2., 7., PI, 0.],
        [0., 3., 28., 0., 0.],
        [33., 2., 0., -1.57, 0.14],
    ];
    for (i, [x, y, z, yaw, pitch]) in views.into_iter().enumerate() {
        game.arena.outskirts.as_mut().unwrap().storm = Storm::at(if i >= 14 { 405. } else { 0. });
        game.view.camera = Camera {
            eye: Vec3::new(x, y, z),
            orientation: Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch),
            fov: 77.,
        };
        let pixels = map_frame(&mut renderer, &game, &ui)?;
        check_samples(&pixels, i, samples[i]);
    }
    Ok(())
}
