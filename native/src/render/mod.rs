mod district;
mod gpu;
mod mesh;
mod scene;
mod ui;
mod winter;

use crate::interface::{Overlay, Page, delivery::Screen, equipment::Preview, viewport};
use anyhow::{Context, Result, bail, ensure};
use gpu::{COLOR, DEPTH, Pipeline, color_attachment, depth_attachment};
use scene::{Layer, Scene};
use snowstrike::{training::Training, view::VIEW};
use std::{
    fs::File,
    io::BufWriter,
    path::Path,
    sync::{Arc, mpsc},
};
use wgpu::*;
use winit::window::Window;

pub const SIZE: (u32, u32) = (VIEW.x as u32, VIEW.y as u32);

#[cfg(windows)]
const BACKEND: Backends = Backends::DX12;
#[cfg(target_os = "linux")]
const BACKEND: Backends = Backends::GL;

struct Display {
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    pipeline: RenderPipeline,
    group: BindGroup,
}

impl Display {
    fn new(
        device: &Device,
        adapter: &Adapter,
        surface: Surface<'static>,
        size: (u32, u32),
        image: &TextureView,
    ) -> Result<Self> {
        let mut config = surface
            .get_default_config(adapter, size.0.max(1), size.1.max(1))
            .context("unsupported display")?;
        if let Some(format) = surface
            .get_capabilities(adapter)
            .formats
            .into_iter()
            .find(|f| !f.is_srgb())
        {
            config.format = format;
        }
        config.present_mode = PresentMode::AutoVsync;
        surface.configure(device, &config);
        let module = gpu::shader(device, "viewport", include_str!("present.wgsl"));
        let layout = gpu::layout(device, "viewport", &[gpu::IMAGE, gpu::SAMPLER]);
        let pipeline = Pipeline {
            module: &module,
            layouts: &[&layout],
            buffers: &[],
            vertex: "vs",
            fragment: Some(if config.format.is_srgb() {
                "srgb"
            } else {
                "fs"
            }),
            format: config.format,
            depth: None,
            alpha: false,
        }
        .build(device, "viewport");
        let sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let group = gpu::bind(
            device,
            &layout,
            "viewport",
            &[
                BindingResource::TextureView(image),
                BindingResource::Sampler(&sampler),
            ],
        );
        Ok(Self {
            surface,
            config,
            pipeline,
            group,
        })
    }

    fn present(&self, encoder: &mut CommandEncoder, output: &SurfaceTexture) {
        let image = output.texture.create_view(&Default::default());
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("letterbox"),
            color_attachments: &[color_attachment(&image, LoadOp::Clear(Color::BLACK))],
            ..Default::default()
        });
        let (origin, size) = viewport(self.config.width, self.config.height);
        pass.set_viewport(origin.x, origin.y, size.x, size.y, 0., 1.);
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.draw(0..3, 0..1);
    }
}

struct World {
    scene: Scene,
    globals: Buffer,
    frame_group: BindGroup,
    materials: BindGroup,
    sky: RenderPipeline,
    opaque: RenderPipeline,
    smoke: RenderPipeline,
    shadow_pipeline: [RenderPipeline; 4],
    depth: TextureView,
    shadow: TextureView,
    icons: TextureView,
    icons_ready: bool,
    preview: TextureView,
    preview_depth: TextureView,
    last_preview: Option<Preview>,
}

impl World {
    fn new(device: &Device, queue: &Queue) -> Result<Self> {
        let extent = scene::SHADOW_TILE * 2;
        let shadow = gpu::target(device, "sun depth", (extent, extent), DEPTH);
        let depth = gpu::target(device, "scene depth", SIZE, DEPTH);
        let icons = gpu::target(
            device,
            "equipment previews",
            (
                scene::CELL * scene::ICON_GRID.0,
                scene::CELL * scene::ICON_GRID.1,
            ),
            COLOR,
        );
        let globals = device.create_buffer(&BufferDescriptor {
            label: Some("camera and bones"),
            size: size_of::<scene::Frame>() as _,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let frame_layout = gpu::layout(
            device,
            "frame",
            &[BindingType::Buffer {
                ty: BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            }],
        );
        let frame_group = gpu::bind(
            device,
            &frame_layout,
            "frame",
            &[globals.as_entire_binding()],
        );
        let signs = district::Signs::new()?;
        let size = district::LABEL_SIZE;
        let labels = gpu::atlas(device, queue, "district labels", (size, size), signs.texels);
        let (material_layout, materials) = gpu::materials(device, queue, &shadow, &labels)?;
        let module = gpu::shader(device, "winter", include_str!("world.wgsl"));
        let buffers = [mesh::Vertex::layout(), scene::Instance::layout()];
        let world = Pipeline {
            module: &module,
            layouts: &[&frame_layout, &material_layout],
            buffers: &buffers,
            vertex: "world_vs",
            fragment: Some("world_fs"),
            format: COLOR,
            depth: Some(true),
            alpha: false,
        };
        let opaque = world.build(device, "world");
        let smoke = Pipeline {
            alpha: true,
            depth: Some(false),
            ..world
        }
        .build(device, "smoke");
        let sky = Pipeline {
            vertex: "sky_vs",
            fragment: Some("sky_fs"),
            buffers: &[],
            depth: Some(false),
            layouts: &[&frame_layout],
            ..world
        }
        .build(device, "dusk");
        let shadow_pipeline = ["shadow0", "shadow1", "shadow2", "shadow3"].map(|vertex| {
            Pipeline {
                vertex,
                fragment: None,
                layouts: &[&frame_layout],
                ..world
            }
            .build(device, "sun")
        });
        let scene = Scene::new(device, signs.regions)?;
        Ok(Self {
            scene,
            globals,
            frame_group,
            materials,
            sky,
            opaque,
            smoke,
            shadow_pipeline,
            depth,
            shadow,
            icons,
            icons_ready: false,
            preview: gpu::target(device, "equipment model", scene::PREVIEWS, COLOR),
            preview_depth: gpu::target(device, "model depth", scene::PREVIEWS, DEPTH),
            last_preview: None,
        })
    }

    fn draw(
        &mut self,
        device: &Device,
        queue: &Queue,
        encoder: &mut CommandEncoder,
        output: &TextureView,
        game: &Training,
        overlay: &Overlay,
    ) {
        let equipment = overlay.equipment();
        let preview = equipment.and_then(|editor| editor.preview());
        if equipment.is_some() && self.icons_ready && self.last_preview == preview {
            return;
        }
        let frame = self
            .scene
            .stage(device, queue, game, !self.icons_ready, overlay);
        queue.write_buffer(&self.globals, 0, bytemuck::bytes_of(&frame));
        if equipment.is_none() {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("sun depth"),
                depth_stencil_attachment: depth_attachment(&self.shadow),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.frame_group, &[]);
            let count = if game.arena.pieces.is_empty() || game.ceremony.is_some() {
                1
            } else {
                4
            };
            for (i, pipeline) in self.shadow_pipeline[..count].iter().enumerate() {
                let size = scene::SHADOW_TILE as f32;
                pass.set_viewport(
                    (i % 2) as f32 * size,
                    (i / 2) as f32 * size,
                    size,
                    size,
                    0.,
                    1.,
                );
                pass.set_pipeline(pipeline);
                self.scene.draw(&mut pass, Layer::World);
                self.scene.draw(&mut pass, Layer::Casters(i));
            }
        }
        if !self.icons_ready {
            let depth = gpu::target(
                device,
                "icon depth",
                (
                    scene::CELL * scene::ICON_GRID.0,
                    scene::CELL * scene::ICON_GRID.1,
                ),
                DEPTH,
            );
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("equipment icons"),
                color_attachments: &[color_attachment(
                    &self.icons,
                    LoadOp::Clear(Color::TRANSPARENT),
                )],
                depth_stencil_attachment: depth_attachment(&depth),
                ..Default::default()
            });
            pass.set_pipeline(&self.opaque);
            pass.set_bind_group(0, &self.frame_group, &[]);
            pass.set_bind_group(1, &self.materials, &[]);
            for i in 0..scene::ICON_COUNT {
                self.scene.draw(&mut pass, Layer::Icon(i));
            }
            self.icons_ready = true;
        }
        self.last_preview = preview;
        let tablet = overlay.delivery.screen == Screen::Tablet;
        if tablet || preview.is_some() {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("equipment model"),
                color_attachments: &[color_attachment(
                    &self.preview,
                    LoadOp::Clear(Color::TRANSPARENT),
                )],
                depth_stencil_attachment: depth_attachment(&self.preview_depth),
                ..Default::default()
            });
            pass.set_pipeline(&self.opaque);
            pass.set_bind_group(0, &self.frame_group, &[]);
            pass.set_bind_group(1, &self.materials, &[]);
            if tablet {
                self.scene.draw(&mut pass, Layer::Tablet(0));
                self.scene.draw(&mut pass, Layer::Tablet(1));
            } else {
                self.scene.draw(&mut pass, Layer::Preview);
            }
        }
        if equipment.is_some() {
            return;
        }
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("park"),
            color_attachments: &[color_attachment(output, LoadOp::Clear(Color::BLACK))],
            depth_stencil_attachment: depth_attachment(&self.depth),
            ..Default::default()
        });
        pass.set_pipeline(&self.sky);
        pass.set_bind_group(0, &self.frame_group, &[]);
        pass.draw(0..3, 0..1);
        pass.set_pipeline(&self.opaque);
        pass.set_bind_group(1, &self.materials, &[]);
        self.scene.draw(&mut pass, Layer::World);
        self.scene.draw(&mut pass, Layer::Scenery);
        self.scene.draw(&mut pass, Layer::Effect);
        if !game.sim.clouds.is_empty() || !game.arena.pieces.is_empty() {
            pass.set_pipeline(&self.smoke);
            self.scene.draw(&mut pass, Layer::Contact);
            self.scene.draw(&mut pass, Layer::Cloud);
            pass.set_pipeline(&self.opaque);
        }
        if overlay.page != Page::Practice {
            self.scene.draw(&mut pass, Layer::Hands);
        }
    }
}

pub struct Renderer {
    device: Device,
    queue: Queue,
    display: Option<Display>,
    frame: Texture,
    output: TextureView,
    world: World,
    ui: ui::Ui,
}

impl Renderer {
    pub async fn new(window: Option<Arc<Window>>) -> Result<Self> {
        let instance = Instance::new(&InstanceDescriptor {
            backends: BACKEND,
            ..Default::default()
        });
        let size = window.as_ref().map_or(SIZE, |w| w.inner_size().into());
        let surface = window.map(|w| instance.create_surface(w)).transpose()?;
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: surface.as_ref(),
                power_preference: PowerPreference::HighPerformance,
                force_fallback_adapter: false,
            })
            .await
            .with_context(|| format!("Нет доступного адаптера {BACKEND:?}"))?;
        let info = adapter.get_info();
        ensure!(
            BACKEND.contains(Backends::from(info.backend)),
            "Запрошен {BACKEND:?}, получен {:?}",
            info.backend
        );
        eprintln!("Snowstrike · {:?} · {}", info.backend, info.name);
        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                label: Some("Snowstrike"),
                memory_hints: MemoryHints::MemoryUsage,
                ..Default::default()
            })
            .await?;
        // A platform shader compiler can reject a valid WGSL pipeline. Report
        // its diagnostic on startup instead of invoking wgpu's panic handler.
        device.push_error_scope(ErrorFilter::Validation);
        device.push_error_scope(ErrorFilter::Internal);
        let frame = gpu::texture(
            &device,
            "1152x648",
            SIZE,
            COLOR,
            TextureUsages::RENDER_ATTACHMENT
                | TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_SRC,
        );
        let output = frame.create_view(&Default::default());
        let display = surface
            .map(|s| Display::new(&device, &adapter, s, size, &output))
            .transpose()?;
        let world = World::new(&device, &queue)?;
        let ui = ui::Ui::new(&device, &world.icons, &world.preview)?;
        let compiler_error = device.pop_error_scope().await;
        if let Some(error) = compiler_error.or(device.pop_error_scope().await) {
            bail!("Не удалось настроить графику ({:?})\n{error}", info.backend);
        }
        Ok(Self {
            device,
            queue,
            display,
            frame,
            output,
            world,
            ui,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if let Some(d) = &mut self.display
            && width > 0
            && height > 0
        {
            d.config.width = width;
            d.config.height = height;
            d.surface.configure(&self.device, &d.config);
        }
    }

    pub fn draw(&mut self, game: &Training, overlay: &Overlay) -> Result<()> {
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let output = if let Some(display) = &self.display {
            match display.surface.get_current_texture() {
                Ok(frame) => Some(frame),
                Err(SurfaceError::Lost | SurfaceError::Outdated) => {
                    display.surface.configure(&self.device, &display.config);
                    return Ok(());
                }
                Err(SurfaceError::Timeout) => return Ok(()),
                Err(error) => return Err(error.into()),
            }
        } else {
            None
        };
        self.world.draw(
            &self.device,
            &self.queue,
            &mut encoder,
            &self.output,
            game,
            overlay,
        );
        self.ui.prepare(
            &self.device,
            &self.queue,
            game,
            overlay,
            &self.world.scene.extents,
        );
        self.ui.draw(&mut encoder, &self.output);
        if let (Some(display), Some(surface_frame)) = (&self.display, &output) {
            display.present(&mut encoder, surface_frame);
        }
        self.queue.submit([encoder.finish()]);
        if let Some(frame) = output {
            frame.present();
        }
        Ok(())
    }

    pub fn pixels(&self) -> Result<Vec<u8>> {
        // At the original viewport width each RGBA row is already 256-byte aligned.
        let stride = SIZE.0 * 4;
        let buffer = self.device.create_buffer(&BufferDescriptor {
            label: Some("frame readback"),
            size: u64::from(stride * SIZE.1),
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            self.frame.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &buffer,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: None,
                },
            },
            self.frame.size(),
        );
        self.queue.submit([encoder.finish()]);
        let (tx, rx) = mpsc::channel();
        buffer.slice(..).map_async(MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        self.device.poll(PollType::wait_indefinitely())?;
        rx.recv()??;
        let out = buffer.slice(..).get_mapped_range().to_vec();
        buffer.unmap();
        Ok(out)
    }

    pub fn save_png(&self, path: &Path) -> Result<()> {
        let pixels = self.pixels()?;
        let file = BufWriter::new(File::create(path)?);
        let mut encoder = png::Encoder::new(file, SIZE.0, SIZE.1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&pixels)?;
        writer.finish()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    mod assault;
    mod construction;
    mod delivery;
    mod network;
    mod outskirts;
    use super::*;
    use snowstrike::{
        DT,
        training::{Input, MAX_BOTS, Practice},
        weapons::{Arsenal, Gadget, Gun, Slot},
    };

    fn rgb(pixels: &[u8], x: usize, y: usize) -> [u8; 3] {
        let i = 4 * (y * SIZE.0 as usize + x);
        pixels[i..i + 3].try_into().unwrap()
    }

    fn map_frame(renderer: &mut Renderer, game: &Training, ui: &Overlay) -> Result<Vec<u8>> {
        let mut encoder = renderer.device.create_command_encoder(&Default::default());
        renderer.world.draw(
            &renderer.device,
            &renderer.queue,
            &mut encoder,
            &renderer.output,
            game,
            ui,
        );
        renderer.queue.submit([encoder.finish()]);
        renderer.pixels()
    }

    fn check_samples(pixels: &[u8], i: usize, samples: [(usize, usize, [u8; 3]); 4]) {
        for (x, y, want) in samples {
            let mut sum = [0_u32; 3];
            for row in y - 16..y + 16 {
                for col in x - 16..x + 16 {
                    let value = rgb(pixels, col, row);
                    for (dst, c) in sum.iter_mut().zip(value) {
                        *dst += u32::from(c);
                    }
                }
            }
            let actual = sum.map(|s| (s / 1024) as u8);
            assert!(
                actual
                    .into_iter()
                    .zip(want)
                    .all(|(a, b)| a.abs_diff(b) < 12),
                "view {i} ({x},{y}) {actual:?} expected {want:?}"
            );
        }
    }

    #[test]
    #[ignore = "requires a graphics adapter"]
    fn render_district_landmarks_and_transit() -> Result<()> {
        use glam::{Quat, Vec3};
        use snowstrike::{
            arena::{Arena, Map},
            view::Camera,
        };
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
        game.arena = Arena::new(Map::District);
        game.settings.fx = false;
        let mut draw = |game: &Training| map_frame(&mut renderer, game, &ui);
        // Means of 32 × 32 patches in the original frames. Include the
        // inside of a zipline post to catch incorrect face winding. Reverse
        // views cover the dark side of buildings, lamps and long shadows.
        let samples = [
            [
                (388, 357, [175, 96, 72]),
                (573, 491, [202, 186, 230]),
                (600, 80, [52, 68, 116]),
                (1096, 472, [92, 100, 138]),
            ],
            [
                (110, 315, [99, 58, 48]),
                (568, 198, [117, 109, 142]),
                (653, 573, [238, 221, 251]),
                (1000, 376, [93, 103, 142]),
            ],
            [
                (288, 361, [132, 119, 154]),
                (819, 378, [63, 61, 83]),
                (569, 567, [210, 191, 233]),
                (376, 280, [210, 178, 138]),
            ],
            [
                (339, 418, [240, 223, 250]),
                (822, 477, [162, 128, 148]),
                (492, 111, [104, 103, 137]),
                (376, 616, [87, 98, 139]),
            ],
            [
                (97, 340, [130, 105, 121]),
                (618, 296, [130, 134, 170]),
                (380, 523, [204, 187, 230]),
                (1096, 472, [85, 94, 133]),
            ],
            [
                (541, 310, [134, 131, 178]),
                (280, 507, [199, 185, 232]),
                (560, 64, [144, 131, 161]),
                (856, 328, [230, 194, 230]),
            ],
            [
                (295, 285, [195, 169, 215]),
                (959, 369, [142, 140, 183]),
                (620, 513, [240, 214, 248]),
                (1024, 304, [155, 114, 152]),
            ],
            [
                (150, 133, [138, 134, 156]),
                (902, 411, [231, 186, 218]),
                (675, 545, [205, 196, 240]),
                (304, 352, [148, 113, 152]),
            ],
            [
                (16, 520, [93, 101, 139]),
                (448, 232, [85, 86, 114]),
                (688, 376, [113, 117, 158]),
                (880, 280, [143, 115, 107]),
            ],
            [
                (40, 112, [121, 105, 123]),
                (472, 424, [106, 117, 152]),
                (784, 520, [98, 109, 141]),
                (904, 232, [151, 116, 124]),
            ],
            [
                (16, 520, [93, 102, 140]),
                (496, 256, [114, 77, 98]),
                (856, 304, [167, 137, 121]),
                (1000, 208, [232, 232, 179]),
            ],
            [
                (136, 280, [122, 75, 89]),
                (448, 112, [119, 126, 166]),
                (616, 112, [116, 123, 164]),
                (1000, 352, [100, 110, 149]),
            ],
            [
                (16, 520, [86, 95, 137]),
                (352, 304, [91, 103, 149]),
                (784, 88, [80, 78, 140]),
                (1072, 400, [98, 104, 143]),
            ],
            [
                (184, 232, [135, 136, 184]),
                (544, 616, [160, 124, 150]),
                (808, 328, [229, 199, 223]),
                (952, 472, [226, 178, 194]),
            ],
            [
                (136, 304, [153, 113, 151]),
                (376, 400, [81, 90, 130]),
                (832, 232, [104, 95, 146]),
                (1120, 232, [116, 116, 149]),
            ],
            [
                (40, 256, [194, 173, 184]),
                (400, 520, [169, 163, 207]),
                (736, 280, [131, 118, 155]),
                (928, 568, [134, 106, 146]),
            ],
        ];
        let views = [
            [-154., 1.68, 21., -std::f32::consts::FRAC_PI_2, 0.],
            [-134., 5.02, 19., -2.36, -0.23],
            [-74., 1.68, -33., -std::f32::consts::FRAC_PI_2, 0.],
            [-49., 16., 6., 0.45, -0.58],
            [6., 1.68, 9., -std::f32::consts::FRAC_PI_2, 0.],
            [32., 14., -4., -2.58, -0.54],
            [86., 1.68, -39., -std::f32::consts::FRAC_PI_2, 0.],
            [119., 18., 2., 0., -0.52],
            [-86., 1.68, 21., std::f32::consts::FRAC_PI_2, 0.],
            [-100., 9.5, 53., 0.65, -0.43],
            [-6., 1.68, -33., std::f32::consts::FRAC_PI_2, 0.],
            [-58., 13., -46., -2.36, -0.5],
            [74., 1.68, 9., std::f32::consts::FRAC_PI_2, 0.],
            [61., 12., 64., 0.85, -0.37],
            [154., 1.68, -39., std::f32::consts::FRAC_PI_2, 0.],
            [95., 12., -36., -1.98, -0.38],
        ];
        for (i, [x, y, z, yaw, pitch]) in views.into_iter().enumerate() {
            game.arena.activate((i / 2 % 4) as u8, None, None);
            game.view.camera = Camera {
                eye: Vec3::new(x, y, z),
                orientation: Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch),
                fov: 77.,
            };
            let pixels = draw(&game)?;
            check_samples(&pixels, i, samples[i]);
        }
        game.arena.activate(0, None, None);
        let line = game.arena.transit.lines[0];
        let p = &mut game.players[0];
        p.position = line.ends[0] + glam::vec3(2.95, 0.1, -0.7);
        let aim = (line.wire[0].lerp(line.wire[1], 0.13) - p.eye()).normalize();
        p.yaw = (-aim.x).atan2(-aim.z);
        p.pitch = aim.y.asin();
        game.view.camera = Camera {
            eye: p.eye(),
            orientation: Quat::from_rotation_y(p.yaw) * Quat::from_rotation_x(p.pitch),
            fov: 77.,
        };
        let before = draw(&game)?;
        game.motion
            .transit
            .update_highlight(&game.players[0], &game.arena);
        assert_eq!(game.motion.transit.highlight, Some(0));
        let after = draw(&game)?;
        let mut white = 0;
        for y in 292..356 {
            for x in 544..608 {
                if rgb(&before, x, y) != [255; 3] && rgb(&after, x, y) == [255; 3] {
                    white += 1;
                }
            }
        }
        assert!(white > 60, "wire highlight {white}");
        Ok(())
    }

    #[test]
    #[ignore = "requires a DX12 adapter on Windows or EGL on Linux"]
    fn render_ceremony_fade_winners_and_final_scoreboard() -> Result<()> {
        let mut renderer = pollster::block_on(Renderer::new(None))?;
        let mut game = Training::practice(
            &[],
            Practice {
                bots: 9,
                ..Default::default()
            },
            19898,
        );
        let mut ui = Overlay::default();
        ui.show_practice(&mut game);
        game.pause(false);
        game.scores = [25, 0];
        game.end_left = 7.;
        game.update_view(DT as f32);
        renderer.draw(&game, &ui)?;
        assert_eq!(rgb(&renderer.pixels()?, 576, 300), [18; 3]);
        game.update_view(0.45 - DT as f32);
        renderer.draw(&game, &ui)?;
        let approaching = renderer.pixels()?;
        game.update_view(2.05);
        renderer.draw(&game, &ui)?;
        let result = renderer.pixels()?;
        // Camera moves closer to the winner. The centre visor replaces the cap.
        assert!(rgb(&approaching, 545, 246)[0] < 110);
        assert!(rgb(&result, 545, 246)[0] > 155);
        assert_eq!(rgb(&result, 582, 600), [255, 208, 136]);
        ui.table = true;
        renderer.draw(&game, &ui)?;
        let board = renderer.pixels()?;
        assert_eq!(rgb(&board, 247, 174), [255, 133, 99]);
        assert_eq!(rgb(&board, 587, 174), [133, 219, 255]);
        assert_ne!(rgb(&board, 582, 600), [255, 208, 136]);
        ui.table = false;
        game.restart();
        game.scores = [0, 25];
        game.end_left = 7.;
        for p in &mut game.players {
            if p.team == 1 {
                p.guns = Arsenal::from_guns([Gun::Blizzard]);
                p.guns.slot = Slot::Primary;
                p.kills = p.id.unsigned_abs() as u16;
            }
        }
        game.update_view(2.5);
        renderer.draw(&game, &ui)?;
        let loss = renderer.pixels()?;
        assert!(rgb(&result, 576, 315)[0] > 120);
        assert!(rgb(&loss, 576, 315)[0] < 100);
        Ok(())
    }

    #[test]
    #[ignore = "requires a DX12 adapter on Windows or EGL on Linux"]
    fn render_all_practice_maps_and_park_speed_meter() -> Result<()> {
        use snowstrike::arena::Map;
        let mut renderer = pollster::block_on(Renderer::new(None))?;
        let ui = Overlay::default();
        for map in Map::STANDARD {
            let mut game = Training::practice(
                &[],
                Practice {
                    map,
                    bots: 1,
                    ..Practice::default()
                },
                19898,
            );
            game.motion.grounded = true;
            for air in [false, true] {
                if air {
                    game.players[0].position = glam::vec3(-13., 10., 0.);
                    game.players[0].pitch = -0.66;
                }
                for _ in 0..30 {
                    game.update_view(DT as f32);
                }
                renderer.draw(&game, &ui)?;
                let pixels = renderer.pixels()?;
                assert_eq!(rgb(&pixels, 145, 30)[0] < 60, map == Map::Park, "{map:?}");
                if !air {
                    match map {
                        // Side of the van, lab wall, fort entrance and practice ice.
                        Map::Courtyard => {
                            let [r, _, b] = rgb(&pixels, 756, 375);
                            assert!(r > 120 && b < 115);
                        }
                        Map::Station => {
                            let [r, g, b] = rgb(&pixels, 72, 285);
                            assert!(r > g && b < 110);
                        }
                        Map::Fortress => assert!(rgb(&pixels, 844, 347)[0] > 145),
                        Map::Park => assert!(rgb(&pixels, 844, 347)[0] < 100),
                        Map::District | Map::Outskirts => {
                            unreachable!("dedicated modes have their own checks")
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a DX12 adapter on Windows or EGL on Linux"]
    fn render_snowman_rescue_and_round_control() -> Result<()> {
        use snowstrike::training::{Mode, Rules};
        let mut renderer = pollster::block_on(Renderer::new(None))?;
        let ui = Overlay::default();
        let mut game = Training::staged(30);
        let mut frame = |game: &mut Training| -> Result<_> {
            for _ in 0..30 {
                game.update_view(DT as f32);
            }
            renderer.draw(game, &ui)?;
            renderer.pixels()
        };
        game.rules = Rules::new(Mode::Capture);
        let home = frame(&mut game)?;
        game.players[1].position = glam::vec3(0., 0.055, 1.);
        game.rules.flags = [Some(2), Some(1)];
        let carry = frame(&mut game)?;
        let gold = [255, 208, 136];
        let coral = [255, 133, 99];
        assert_ne!(rgb(&home, 40, 490), rgb(&carry, 40, 490));
        assert!((485..500).any(|y| (46..156).any(|x| rgb(&carry, x, y) == gold)));

        game.rules = Rules::new(Mode::Freeze);
        game.players[1].team = 0;
        game.players[1].hp = 0;
        game.players[1].rescue = 0.75;
        let frozen = frame(&mut game)?;
        let at = game
            .view
            .camera
            .screen(game.players[1].position + glam::Vec3::Y * 2.26)
            .unwrap();
        assert!((10..30).any(|x| rgb(&frozen, at.x as usize + x, at.y as usize - 10) == coral));

        game.rules = Rules::new(Mode::League);
        game.players[1].team = 1;
        game.players[1].hp = 100;
        game.time = 90.;
        game.rules.zone = 0.47;
        let round = frame(&mut game)?;
        assert_eq!(rgb(&round, 568, 72), coral);
        assert_eq!(rgb(&round, 570, 72), [26; 3]);
        game.rules.preparation = 5.;
        let waiting = frame(&mut game)?;
        assert_ne!(rgb(&waiting, 568, 72), coral);
        assert_ne!(rgb(&waiting, 470, 240), rgb(&round, 470, 240));
        Ok(())
    }

    #[test]
    #[ignore = "requires a DX12 adapter on Windows or EGL on Linux"]
    fn render_full_teams_spectator_and_empty_park() -> Result<()> {
        let mut renderer = pollster::block_on(Renderer::new(None))?;
        let mut ui = Overlay::default();
        let mut game = Training::practice(
            &[],
            Practice {
                bots: MAX_BOTS,
                ..Practice::default()
            },
            19898,
        );
        for _ in 0..212 {
            game.step(Input::default());
            game.update_view(DT as f32);
        }
        renderer.draw(&game, &ui)?;
        let active = renderer.pixels()?;
        ui.table = true;
        renderer.draw(&game, &ui)?;
        let board = renderer.pixels()?;
        for row in 0..5 {
            let y = 174 + row * 31;
            assert_eq!(rgb(&board, 247, y), [255, 133, 99]);
            assert_eq!(rgb(&board, 587, y), [133, 219, 255]);
        }
        ui.table = false;
        game.players[0].hp = 0;
        game.players[0].wait = 3.;
        game.select_ally(0);
        game.update_view(DT as f32);
        assert!(game.viewer().guns.current().is_some());
        renderer.draw(&game, &ui)?;
        let spectating = renderer.pixels()?;
        assert_ne!(rgb(&active, 612, 598), [244, 250, 255]);
        assert_eq!(rgb(&spectating, 612, 598), [244, 250, 255]);
        let solo = Training::practice(
            &[],
            Practice {
                bots: 0,
                ..Practice::default()
            },
            42,
        );
        ui.table = true;
        renderer.draw(&solo, &ui)?;
        let empty = renderer.pixels()?;
        assert_eq!(rgb(&empty, 247, 174), [255, 133, 99]);
        assert_ne!(rgb(&empty, 587, 174), [133, 219, 255]);
        let mut lobby = solo;
        ui.show_practice(&mut lobby);
        ui.identity.side = crate::interface::Side::Azure;
        renderer.draw(&lobby, &ui)?;
        let menu = renderer.pixels()?;
        assert_eq!(rgb(&menu, 628, 125), [255, 208, 136]);
        assert_eq!(rgb(&menu, 725, 363), [133, 219, 255]);
        assert_eq!(rgb(&menu, 608, 448), [67, 67, 67]);
        Ok(())
    }

    #[test]
    #[ignore = "requires a DX12 adapter on Windows or EGL on Linux"]
    fn render_loadout_rotating_models_and_wheel_without_a_window() -> Result<()> {
        use crate::interface::{Button::LeftMouse, Controls};
        use snowstrike::throws::Kind;
        let mut renderer = pollster::block_on(Renderer::new(None))?;
        let mut game = Training::practice(&[Kind::Ice, Kind::Stone], Practice::default(), 19);
        let mut c = Controls::default();
        c.ui.show_practice(&mut game);
        let click = |c: &mut Controls, g: &mut Training, x, y| {
            c.ui.hover(g, glam::vec2(x, y));
            c.button(g, LeftMouse, true);
            c.button(g, LeftMouse, false);
        };
        click(&mut c, &mut game, 543., 502.);
        renderer.draw(&game, &c.ui)?;
        let cards = renderer.pixels()?;
        assert_eq!(rgb(&cards, 45, 93), [104, 219, 255]);
        assert_eq!(rgb(&cards, 270, 275), [255, 180, 72]);
        click(&mut c, &mut game, 207., 107.);
        click(&mut c, &mut game, 152., 541.);
        renderer.draw(&game, &c.ui)?;
        let polar = renderer.pixels()?;
        assert_eq!(rgb(&polar, 27, 540), [104, 219, 255]);
        assert_eq!(rgb(&polar, 828, 530), [255, 180, 72]);
        c.ui.hover(&mut game, glam::vec2(540., 360.));
        c.button(&mut game, LeftMouse, true);
        c.ui.hover(&mut game, glam::vec2(725., 404.));
        c.button(&mut game, LeftMouse, false);
        renderer.draw(&game, &c.ui)?;
        let spun = renderer.pixels()?;
        let changed = (250..510)
            .flat_map(|y| (332..759).map(move |x| (x, y)))
            .filter(|&(x, y)| rgb(&polar, x, y) != rgb(&spun, x, y))
            .count();
        assert!(
            changed > 15_000,
            "{changed} changed pixels in the rotating preview"
        );
        renderer.draw(&game, &c.ui)?;
        assert!(spun == renderer.pixels()?);
        click(&mut c, &mut game, 552., 110.);
        renderer.draw(&game, &c.ui)?;
        let ice = renderer.pixels()?;
        assert!(rgb(&ice, 545, 380)[2] > 130);
        click(&mut c, &mut game, 553., 605.);
        renderer.draw(&game, &c.ui)?;
        let wheel = renderer.pixels()?;
        assert_eq!(rgb(&wheel, 544, 280), [96, 96, 96]);
        assert_eq!(rgb(&wheel, 544, 404), [22, 22, 22]);
        Ok(())
    }

    #[test]
    #[ignore = "requires a DX12 adapter on Windows or EGL on Linux"]
    fn render_gadget_catalog_and_deployed_turret() -> Result<()> {
        use crate::interface::{Button::LeftMouse, Controls};
        use snowstrike::player::Trigger;
        let mut renderer = pollster::block_on(Renderer::new(None))?;
        let mut game = Training::new(&[], false);
        let mut c = Controls::default();
        c.ui.show_practice(&mut game);
        let mut click = |x, y| {
            c.ui.hover(&mut game, glam::vec2(x, y));
            c.button(&mut game, LeftMouse, true);
            c.button(&mut game, LeftMouse, false);
        };
        click(543., 502.);
        click(391., 108.);
        click(141., 225.);
        click(939., 531.);
        assert_eq!(c.ui.kit.gadget, Some(Gadget::Turret));
        renderer.draw(&game, &c.ui)?;
        let preview = renderer.pixels()?;
        assert_eq!(rgb(&preview, 27, 235), [104, 219, 255]);
        // The blue head and orange base are separate meshes in a single preview.
        let orange = |p: [u8; 3]| p[0] > 170 && p[1] < 160 && p[2] < 90;
        assert!(rgb(&preview, 545, 265)[2] > 130);
        assert!((430..510).any(|y| orange(rgb(&preview, 480, y))));

        game = Training::new(&[], false);
        game.players[0].guns = Arsenal::default().with_gadget(c.ui.kit.gadget);
        game.players[0].guns.slot = Slot::Gadget;
        game.players[0].pitch = -0.35;
        game.settings.fx = false;
        let ui = Overlay::default();
        let mut frame = |game: &mut Training| -> Result<_> {
            for _ in 0..45 {
                game.step(Input::default());
                game.update_view(DT as f32);
            }
            renderer.draw(game, &ui)?;
            renderer.pixels()
        };
        let before = frame(&mut game)?;
        assert_eq!(rgb(&before, 830, 605), [255, 208, 136]);
        game.step(Input {
            fire: Trigger::Tap,
            ..Input::default()
        });
        let placed = frame(&mut game)?;
        assert_eq!(game.players[0].guns.charges, 1);
        assert_eq!(game.arena.units.len(), 1);
        // Check the physical model separately from the changed HUD counter.
        assert!((355..390).any(|y| orange(rgb(&placed, 576, y))));
        assert!(
            (600..618).any(|y| { (819..831).any(|x| rgb(&placed, x, y) != rgb(&before, x, y)) })
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires a DX12 adapter on Windows or EGL on Linux"]
    fn render_sights_magazine_and_incoming_shot() -> Result<()> {
        let mut renderer = pollster::block_on(Renderer::new(None))?;
        let ui = Overlay::default();
        let mut game = Training::staged(30);
        game.players[0].guns = Arsenal::new(Gun::Polar, Gun::Guided);
        game.players[0].guns.slot = Slot::Primary;
        game.view.aiming = true;
        for _ in 0..30 {
            game.update_view(DT as f32);
        }
        renderer.draw(&game, &ui)?;
        let scoped = renderer.pixels()?;
        assert_eq!(rgb(&scoped, 576, 324), [242, 60, 52]);
        // The circular opening exposes the sky. Either side is the dark rim.
        assert!(rgb(&scoped, 610, 201)[0] > 100);
        for x in [311, 841] {
            assert!(rgb(&scoped, x, 324)[0] < 90);
        }
        game.players[0].guns.slot = Slot::Secondary;
        game.update_view(0.3);
        renderer.draw(&game, &ui)?;
        let reflex = renderer.pixels()?;
        assert!(rgb(&reflex, 576, 324)[0] > 245);
        game.players[0].guns.refill = Gun::Guided.reload_time() * 0.5;
        game.players[1].guns = Arsenal::from_guns([Gun::Guided]);
        game.players[1].guns.slot = Slot::Secondary;
        game.sim.launch(
            &game.arena,
            &mut game.players,
            1,
            snowstrike::player::Trigger::Tap,
        );
        game.step(Input::default());
        game.update_view(0.2);
        renderer.draw(&game, &ui)?;
        let reload = renderer.pixels()?;
        assert_eq!(rgb(&reload, 951, 557), [133, 219, 255]);
        assert_eq!(rgb(&reload, 1080, 557), [26, 26, 26]);
        assert_eq!(rgb(&reload, 693, 436), [255, 208, 136]);
        Ok(())
    }

    #[test]
    #[ignore = "requires a DX12 adapter on Windows or EGL on Linux"]
    fn render_throw_and_pause() -> Result<()> {
        let mut renderer = pollster::block_on(Renderer::new(None))?;
        let ui = Overlay::default();
        let mut image = |game: &Training| -> Result<Vec<u8>> {
            renderer.draw(game, &ui)?;
            let pixels = renderer.pixels()?;
            assert_eq!(pixels.len(), (1152 * 648 * 4) as usize);
            Ok(pixels)
        };
        let idle = image(&Training::staged(30))?;
        assert_eq!(rgb(&idle, 494, 20), [255, 133, 99]);
        assert_eq!(rgb(&idle, 646, 20), [133, 219, 255]);
        // The ball moves from the lower right to the raised mitten. The
        // contact marker covers the centre only after the charge starts.
        let mut game = Training::staged(78);
        let held = image(&game)?;
        assert!(rgb(&idle, 806, 438)[0] > 190 && rgb(&held, 806, 438)[0] < 185);
        assert!(rgb(&idle, 953, 174)[2] > 100 && rgb(&held, 953, 174)[2] < 100);
        assert!(rgb(&held, 576, 324).iter().all(|&c| c > 235));
        game.pause(true);
        let paused = image(&game)?;
        assert_eq!(rgb(&paused, 740, 196), [255, 208, 136]);
        assert_eq!(rgb(&paused, 730, 140), [26, 26, 26]);
        Ok(())
    }
}
