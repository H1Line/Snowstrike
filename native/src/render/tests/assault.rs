use super::*;
use glam::vec3;
use snowstrike::training::{
    Mode,
    assault::{Phase, Status},
};

#[test]
#[ignore = "requires a DX12 adapter on Windows or EGL on Linux"]
fn render_assault_objectives_and_sector_changes() -> Result<()> {
    let mut renderer = pollster::block_on(Renderer::new(None))?;
    let mut ui = Overlay::default();
    let mut g = Training::practice(
        &[],
        Practice {
            mode: Mode::Assault,
            bots: 0,
            ..Default::default()
        },
        19898,
    );
    g.settings.fx = false;
    let mut frame = |g: &mut Training, ui: &Overlay| -> Result<_> {
        for _ in 0..30 {
            g.tick += 1;
            g.update_view(DT as f32);
        }
        renderer.draw(g, ui)?;
        renderer.pixels()
    };

    // Sample the original 1152 × 648 plate interiors, bar ends, and arrow
    // tips. The glyph edges depend on antialiasing and font rasterization.
    let blue = [133, 219, 255];
    let coral = [255, 133, 99];
    let empty = [81; 3];
    let white = [244, 250, 255];
    let gold = [255, 213, 115];
    let start = frame(&mut g, &ui)?;
    assert_eq!(rgb(&start, 428, 21), blue);
    assert_eq!(rgb(&start, 475, 42), empty);
    assert_eq!(rgb(&start, 625, 74), coral);
    for x in [276, 876] {
        assert_eq!(rgb(&start, x, 290), blue);
    }
    assert_eq!(rgb(&start, 432, 434), [130, 218, 255]);
    g.rules.preparation = 0.;
    let s = g.rules.assault.as_mut().unwrap();
    s.phase = Phase::Normal;
    s.sites[0].progress = 0.64;
    s.sites[1].progress = 0.27;
    s.sites[0].status = Status::Taking;
    s.sites[1].status = Status::Contested;
    g.players[0].position = vec3(-154., 0., 40.);
    g.players[0].shield = 0.;
    g.players[0].yaw = -std::f32::consts::FRAC_PI_2;
    g.motion.grounded = true;
    let capture = frame(&mut g, &ui)?;
    assert_eq!(rgb(&capture, 518, 42), coral);
    assert_eq!(rgb(&capture, 520, 42), white);
    assert_eq!(rgb(&capture, 521, 42), empty);
    assert_eq!(rgb(&capture, 648, 42), coral);
    assert_eq!(rgb(&capture, 686, 42), empty);
    assert_ne!(rgb(&capture, 492, 55), white);

    g.players[0].position = vec3(-133., 3.47, 20.);
    g.players[0].yaw = -2.48;
    g.players[0].pitch = -0.2;
    let inside = frame(&mut g, &ui)?;
    assert_eq!(rgb(&inside, 492, 55), white);
    assert_ne!(rgb(&inside, 660, 55), white);
    assert_eq!(rgb(&inside, 1019, 492), white); // Zipline prompt
    let s = g.rules.assault.as_mut().unwrap();
    s.lives = 4;
    for site in &mut s.sites {
        site.controlled = true;
        site.status = Status::Done;
        site.progress = 1.;
    }
    s.sites[1].status = Status::Reversing;
    s.sites[1].progress = 0.89;
    let reverse = frame(&mut g, &ui)?;
    assert_eq!(rgb(&reverse, 428, 21), coral);
    assert_eq!(rgb(&reverse, 625, 74), gold);
    assert_eq!(rgb(&reverse, 711, 42), empty);
    assert_ne!(rgb(&reverse, 554, 121), gold);

    let s = g.rules.assault.as_mut().unwrap();
    s.sites[1].status = Status::Done;
    s.sites[1].progress = 1.;
    s.hold = 2.2;
    let hold = frame(&mut g, &ui)?;
    assert_eq!(rgb(&hold, 711, 42), coral);
    assert_eq!(rgb(&hold, 554, 121), gold);
    assert_ne!(rgb(&hold, 569, 121), gold);

    // The same dashes on the snow must change colour with the site.
    let (spawn, yaw) = g.arena.spawn(0, 0);
    g.players[0].position = spawn;
    g.players[0].yaw = yaw;
    g.players[0].pitch = 0.;
    let claimed = frame(&mut g, &ui)?;
    assert_eq!(rgb(&claimed, 432, 434), coral);

    g.players[0].position = vec3(-133., 3.47, 20.);
    g.players[0].yaw = -2.48;
    g.players[0].pitch = -0.2;
    g.arena.activate(1, Some(0), None);
    let s = g.rules.assault.as_mut().unwrap();
    s.phase = Phase::Advance;
    s.hold = 0.;
    s.sites = Default::default();
    s.remaining = 10.;
    let transition = frame(&mut g, &ui)?;
    assert_eq!(rgb(&transition, 475, 42), empty);
    assert_eq!(rgb(&transition, 11, 233), blue);
    assert_eq!(rgb(&transition, 11, 136), blue);
    assert_eq!(rgb(&transition, 699, 241), [251, 225, 160]);

    let s = g.rules.assault.as_mut().unwrap();
    s.phase = Phase::Counter;
    s.remaining = 24.;
    s.sites[0].status = Status::Taking;
    s.sites[0].progress = 0.46;
    let counter = frame(&mut g, &ui)?;
    assert_eq!(rgb(&counter, 428, 21), coral);
    assert_eq!(rgb(&counter, 475, 42), blue);
    assert_eq!(rgb(&counter, 11, 233), coral);
    assert_eq!(rgb(&counter, 11, 136), coral);
    assert_eq!(rgb(&counter, 750, 237), [169, 229, 255]);
    g.arena.activate(1, None, Some(0));
    g.rules.assault.as_mut().unwrap().phase = Phase::Normal;
    let exit = frame(&mut g, &ui)?;
    assert_ne!(rgb(&exit, 1019, 492), white);
    let warning = |pixels: &[u8]| {
        (225..274).any(|y| (300..850).any(|x| rgb(pixels, x, y) == [251, 170, 149]))
    };
    assert!(warning(&exit));
    g.arena.activate(3, None, None);
    g.rules.assault.as_mut().unwrap().sites = Default::default();
    let bastion = frame(&mut g, &ui)?;
    assert!(!warning(&bastion));
    assert_eq!(rgb(&bastion, 428, 21), blue);
    assert_eq!(rgb(&bastion, 625, 74), gold);
    ui.table = true;
    let table = frame(&mut g, &ui)?;
    assert_ne!(rgb(&table, 428, 21), blue);
    assert_ne!(rgb(&table, 625, 74), gold);
    assert_eq!(rgb(&table, 653, 109), coral);
    Ok(())
}
