mod assault;
mod canvas;
mod delivery;
mod equipment;
mod hud;
mod mega;
mod menus;
mod network;
mod objectives;
mod tablet;

use super::gpu;
use crate::interface::{Overlay, delivery::Screen};
use anyhow::Result;
use canvas::{ATLAS, Canvas, Tint, Vertex, color};
use glam::Vec2;
use snowstrike::training::Training;
use wgpu::*;

const INK: Tint = color(0x1a1a1a);
const SOFT: Tint = color(0xaec2d4);
const GOLD: Tint = color(0xffd088);
const SNOW: Tint = color(0xf4faff);
const BLUE: Tint = color(0x85dbff);
const RED: Tint = color(0xff8563);
const SHADE: Tint = glam::vec4(27. / 255., 27. / 255., 27. / 255., 237. / 255.);

pub struct Ui {
    canvas: Canvas,
    pipeline: RenderPipeline,
    group: BindGroup,
    tablet: Buffer,
    tablet_active: bool,
    terrain: Texture,
    terrain_ready: bool,
    font: Texture,
    vertices: Buffer,
    indices: Buffer,
}

fn buffer(device: &Device, usage: BufferUsages, size: u64) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some("HUD geometry"),
        usage: usage | BufferUsages::COPY_DST,
        size: size.next_power_of_two(),
        mapped_at_creation: false,
    })
}

fn upload(device: &Device, queue: &Queue, dest: &mut Buffer, data: &[u8]) {
    if dest.size() < data.len() as u64 {
        *dest = buffer(device, dest.usage(), data.len() as u64);
    }
    queue.write_buffer(dest, 0, data);
}

impl Ui {
    pub fn new(device: &Device, icons: &TextureView, preview: &TextureView) -> Result<Self> {
        let tablet = buffer(device, BufferUsages::UNIFORM, 16);
        let terrain = gpu::texture(
            device,
            "Outskirts map",
            (512, 512),
            gpu::COLOR,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        );
        let font = gpu::texture(
            device,
            "Inter",
            (ATLAS, ATLAS),
            TextureFormat::R8Unorm,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        );
        let view = font.create_view(&Default::default());
        let sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let layout = gpu::layout(
            device,
            "HUD",
            &[
                gpu::IMAGE,
                gpu::IMAGE,
                gpu::SAMPLER,
                gpu::IMAGE,
                BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                gpu::IMAGE,
            ],
        );
        let group = gpu::bind(
            device,
            &layout,
            "HUD",
            &[
                BindingResource::TextureView(&view),
                BindingResource::TextureView(icons),
                BindingResource::Sampler(&sampler),
                BindingResource::TextureView(preview),
                tablet.as_entire_binding(),
                BindingResource::TextureView(&terrain.create_view(&Default::default())),
            ],
        );
        let module = gpu::shader(device, "HUD", include_str!("ui.wgsl"));
        let pipeline = gpu::Pipeline {
            module: &module,
            layouts: &[&layout],
            buffers: &[Vertex::layout()],
            vertex: "vs",
            fragment: Some("fs"),
            format: gpu::COLOR,
            depth: None,
            alpha: true,
        }
        .build(device, "HUD");
        Ok(Self {
            canvas: Canvas::new()?,
            pipeline,
            group,
            tablet,
            tablet_active: false,
            terrain,
            terrain_ready: false,
            font,
            vertices: buffer(device, BufferUsages::VERTEX, 262144),
            indices: buffer(device, BufferUsages::INDEX, 131072),
        })
    }

    pub fn prepare(
        &mut self,
        device: &Device,
        queue: &Queue,
        game: &Training,
        overlay: &Overlay,
        extents: &[Vec2; super::scene::ICON_COUNT],
    ) {
        let c = &mut self.canvas;
        c.begin(extents);
        let tablet = overlay.delivery.screen == Screen::Tablet && !game.paused && !game.finished();
        if tablet || self.tablet_active {
            let data = [
                game.view.timer,
                overlay.delivery.slide,
                f32::from(tablet),
                0.,
            ];
            queue.write_buffer(&self.tablet, 0, bytemuck::cast_slice(&data));
            self.tablet_active = tablet;
        }
        if let Some(editor) = overlay.equipment() {
            equipment::draw(c, editor, &overlay.kit);
        } else if game.paused {
            menus::options(c, game, overlay);
        } else if game.finished() {
            if let Some(stage) = &game.ceremony
                && !overlay.table
            {
                menus::results(c, game, overlay, stage);
            } else {
                menus::board(c, game, overlay);
            }
        } else if overlay.delivery.open() {
            c.panel([0., 0., 1152., 648.], color(0x101010).with_w(189. / 255.));
            if tablet {
                tablet::draw(c, game, overlay);
            } else {
                if !self.terrain_ready {
                    let pixels = delivery::bake(&game.arena);
                    queue.write_texture(
                        self.terrain.as_image_copy(),
                        bytemuck::cast_slice(&pixels),
                        TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(512 * 4),
                            rows_per_image: None,
                        },
                        self.terrain.size(),
                    );
                    self.terrain_ready = true;
                }
                delivery::targeting(c, game, overlay);
            }
        } else {
            hud::draw(c, game, overlay);
            if game.wheel.open() {
                hud::wheel(c, game);
            } else if overlay.table {
                menus::board(c, game, overlay);
            }
            hud::incoming(c, game, overlay);
            if !overlay.table
                && !game.lobby
                && let Some(s) = &game.rules.assault
            {
                assault::panel(c, game, s);
            }
        }
        if let Some(pixels) = c.dirty_pixels() {
            queue.write_texture(
                self.font.as_image_copy(),
                pixels,
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(ATLAS),
                    rows_per_image: None,
                },
                self.font.size(),
            );
        }
        upload(
            device,
            queue,
            &mut self.vertices,
            bytemuck::cast_slice(&c.vertices),
        );
        upload(
            device,
            queue,
            &mut self.indices,
            bytemuck::cast_slice(&c.indices),
        );
    }

    pub fn draw(&self, encoder: &mut CommandEncoder, output: &TextureView) {
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("HUD"),
            color_attachments: &[gpu::color_attachment(output, LoadOp::Load)],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
        pass.draw_indexed(0..self.canvas.indices.len() as u32, 0, 0..1);
    }
}
