use super::*;
use glam::{Quat, vec3};
use snowstrike::{arena::timber::Action::*, training::Mode, view::Camera};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

#[test]
#[ignore = "requires a DX12 adapter on Windows or EGL on Linux"]
fn render_timber_panels_edits_and_build_hud() -> Result<()> {
    let mut renderer = pollster::block_on(Renderer::new(None))?;
    let mut ui = Overlay::default();
    let mut g = Training::practice(
        &[],
        Practice {
            mode: Mode::Mega,
            bots: 0,
            ..Default::default()
        },
        19898,
    );
    g.settings.fx = false;
    // Means of 32 × 32 regions in the original frames. Include the wood
    // below the removed panel, the shadowed side wall and both roof slopes.
    let samples = [
        [
            (469, 244, [194, 111, 83]),
            (486, 404, [79, 54, 50]),
            (534, 324, [179, 101, 79]),
            (618, 411, [173, 96, 77]),
        ],
        [
            (467, 244, [246, 201, 114]),
            (501, 417, [78, 162, 190]),
            (625, 257, [90, 167, 193]),
            (625, 411, [109, 176, 199]),
        ],
        [
            (467, 244, [224, 65, 98]),
            (501, 417, [78, 162, 190]),
            (625, 257, [105, 175, 198]),
            (614, 396, [96, 170, 196]),
        ],
        [
            (450, 210, [85, 95, 138]),
            (501, 417, [73, 50, 47]),
            (625, 257, [160, 92, 75]),
            (606, 404, [141, 83, 71]),
        ],
        [
            (497, 223, [126, 75, 65]),
            (641, 296, [113, 70, 61]),
            (473, 365, [116, 65, 61]),
            (656, 451, [127, 75, 63]),
        ],
        [
            (576, 234, [247, 236, 212]),
            (490, 316, [245, 227, 223]),
            (665, 316, [240, 212, 208]),
            (576, 411, [245, 229, 227]),
        ],
        [
            (499, 225, [104, 70, 68]),
            (641, 296, [199, 183, 226]),
            (473, 365, [203, 186, 229]),
            (614, 420, [141, 98, 100]),
        ],
        [
            (522, 328, [80, 53, 54]),
            (629, 318, [159, 120, 131]),
            (596, 381, [78, 51, 51]),
            (646, 444, [141, 83, 71]),
        ],
        [
            (478, 252, [158, 94, 82]),
            (629, 318, [101, 61, 56]),
            (596, 381, [115, 67, 60]),
            (646, 452, [140, 82, 70]),
        ],
        [
            (511, 342, [122, 72, 64]),
            (624, 327, [83, 53, 52]),
            (528, 403, [169, 95, 77]),
            (641, 389, [141, 79, 70]),
        ],
        [
            (438, 212, [102, 60, 58]),
            (489, 431, [69, 47, 45]),
            (644, 266, [66, 46, 44]),
            (641, 410, [77, 53, 49]),
        ],
    ];
    let views = [
        [0., 1.52, 191.2, 0., 0.],
        [0., 1.52, 191.2, 0., 0.],
        [0., 1.52, 191.2, 0., 0.],
        [0., 1.52, 191.2, 0., 0.],
        [0., 2.05, 190.6, 0., -0.19],
        [0., 2.05, 190.6, 0., -0.19],
        [0., 3.7, 190.6, 0., -0.49],
        [1.3, 3.8, 189.8, 0.33, -0.65],
        [1.3, 3.8, 189.8, 0.33, -0.65],
        [-1.2, 4.2, 189.6, -0.33, -0.85],
        [2.1, 1.52, 189., FRAC_PI_2, 0.],
    ];
    for (i, [x, y, z, yaw, pitch]) in views.into_iter().enumerate() {
        g.players[0].respawn(vec3(0., 0.1, 189.), 0.);
        g.tick += 1;
        if matches!(i, 0 | 4 | 7 | 9 | 10) {
            g.arena.outskirts.as_mut().unwrap().timber = Default::default();
        }
        match i {
            0 => assert!(g.build(0, Wall, 0., 0.)),
            2 => assert!(g.build(0, Edit, 0.28, 0.2)),
            4 => assert!(g.build(0, Stairs, 0., 0.)),
            6 => assert!(g.build(0, Edit, 0.24, -0.1)),
            7 => assert!(g.build(0, Roof, 0., 0.)),
            8 => {
                g.players[0].position = vec3(0., 3.8, 186.3);
                assert!(g.build(0, Edit, FRAC_PI_4, -1.4));
            }
            9 => assert!(g.build(0, Floor, 0., 0.)),
            10 => assert!(g.build(0, Wall, FRAC_PI_2, 0.)),
            _ => {}
        }
        g.players[0].yaw = if i == 5 { 0. } else { 0.28 };
        g.players[0].pitch = if i == 5 { 0.1 } else { 0.2 };
        ui.build_held[4] = matches!(i, 1 | 2 | 5);
        let pieces = g.arena.outskirts.as_ref().unwrap().timber.pieces();
        assert_eq!(pieces.len(), 1);
        assert_eq!(pieces[0].mask, [15, 15, 14, 14, 0, 0, 1, 15, 14, 15, 15][i]);
        assert_eq!(
            ui.selected_timber(&g).map(|t| t.sector),
            ui.editing_timber().then_some(0)
        );
        g.view.camera = Camera {
            eye: vec3(x, y, z),
            orientation: Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch),
            fov: 77.,
        };
        // Practice hides the hands for comparison to the isolated world.
        ui.page = Page::Practice;
        check_samples(&map_frame(&mut renderer, &g, &ui)?, i, samples[i]);
        if matches!(i, 2 | 5 | 7) {
            ui.page = Page::Pause;
            renderer.draw(&g, &ui)?;
            let hud = renderer.pixels()?;
            let white = [244, 250, 255];
            for y in [232, 274, 312, 345, 427] {
                assert_eq!(rgb(&hud, 1110, y), white);
            }
            if ui.editing_timber() {
                assert_eq!(rgb(&hud, 1110, 387), [255, 208, 136]); // G
                assert_eq!(rgb(&hud, 460, 406), white); // LMB hint
                assert_eq!(rgb(&hud, 516, 382), [133, 219, 255]);
                assert_eq!(rgb(&hud, 630, 381), [133, 219, 255]);
            } else {
                assert_eq!(rgb(&hud, 1110, 387), white);
                assert_ne!(rgb(&hud, 516, 382), [133, 219, 255]);
            }
        }
    }
    Ok(())
}
