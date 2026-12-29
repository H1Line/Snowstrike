use anyhow::{Result, ensure};
use std::io::Cursor;
use wgpu::*;

pub const COLOR: TextureFormat = TextureFormat::Rgba8Unorm;
pub const DEPTH: TextureFormat = TextureFormat::Depth32Float;

pub fn texture(
    device: &Device,
    label: &str,
    size: (u32, u32),
    format: TextureFormat,
    usage: TextureUsages,
) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: Some(label),
        size: Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

pub fn target(
    device: &Device,
    label: &str,
    size: (u32, u32),
    format: TextureFormat,
) -> TextureView {
    texture(
        device,
        label,
        size,
        format,
        TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
    )
    .create_view(&TextureViewDescriptor::default())
}

pub fn color_attachment(
    view: &TextureView,
    load: LoadOp<Color>,
) -> Option<RenderPassColorAttachment<'_>> {
    Some(RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: Operations {
            load,
            store: StoreOp::Store,
        },
    })
}

pub fn depth_attachment(view: &TextureView) -> Option<RenderPassDepthStencilAttachment<'_>> {
    Some(RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(Operations {
            load: LoadOp::Clear(1.),
            store: StoreOp::Store,
        }),
        stencil_ops: None,
    })
}

pub fn bind(
    device: &Device,
    layout: &BindGroupLayout,
    label: &str,
    items: &[BindingResource<'_>],
) -> BindGroup {
    let entries: Vec<_> = items
        .iter()
        .enumerate()
        .map(|(i, r)| BindGroupEntry {
            binding: i as u32,
            resource: r.clone(),
        })
        .collect();
    device.create_bind_group(&BindGroupDescriptor {
        label: Some(label),
        layout,
        entries: &entries,
    })
}

pub fn layout(device: &Device, label: &str, types: &[BindingType]) -> BindGroupLayout {
    let entries: Vec<_> = types
        .iter()
        .enumerate()
        .map(|(i, &ty)| BindGroupLayoutEntry {
            binding: i as u32,
            visibility: if matches!(ty, BindingType::Buffer { .. }) {
                ShaderStages::VERTEX_FRAGMENT
            } else {
                ShaderStages::FRAGMENT
            },
            ty,
            count: None,
        })
        .collect();
    device.create_bind_group_layout(&BindGroupLayoutDescriptor {
        label: Some(label),
        entries: &entries,
    })
}

pub const IMAGE: BindingType = BindingType::Texture {
    sample_type: TextureSampleType::Float { filterable: true },
    view_dimension: TextureViewDimension::D2,
    multisampled: false,
};
pub const SAMPLER: BindingType = BindingType::Sampler(SamplerBindingType::Filtering);

pub fn shader(device: &Device, name: &str, wgsl: &'static str) -> ShaderModule {
    device.create_shader_module(ShaderModuleDescriptor {
        label: Some(name),
        source: ShaderSource::Wgsl(wgsl.into()),
    })
}

pub struct Pipeline<'a> {
    pub module: &'a ShaderModule,
    pub layouts: &'a [&'a BindGroupLayout],
    pub buffers: &'a [VertexBufferLayout<'a>],
    pub vertex: &'a str,
    pub fragment: Option<&'a str>,
    pub format: TextureFormat,
    pub depth: Option<bool>,
    pub alpha: bool,
}

impl Pipeline<'_> {
    pub fn build(&self, device: &Device, label: &str) -> RenderPipeline {
        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: self.layouts,
            push_constant_ranges: &[],
        });
        let colors = [Some(ColorTargetState {
            format: self.format,
            blend: self.alpha.then_some(BlendState::ALPHA_BLENDING),
            write_mask: ColorWrites::ALL,
        })];
        device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&layout),
            vertex: VertexState {
                module: self.module,
                entry_point: Some(self.vertex),
                buffers: self.buffers,
                compilation_options: Default::default(),
            },
            fragment: self.fragment.map(|fs| FragmentState {
                module: self.module,
                entry_point: Some(fs),
                targets: &colors,
                compilation_options: Default::default(),
            }),
            primitive: PrimitiveState::default(),
            multisample: MultisampleState::default(),
            depth_stencil: self.depth.map(|write| DepthStencilState {
                format: DEPTH,
                depth_write_enabled: write,
                depth_compare: CompareFunction::LessEqual,
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multiview: None,
            cache: None,
        })
    }
}

// Decode only the RGB8 source images checked into Assets. Keep at most one
// decoded layer in CPU memory, even for the material arrays.
fn paintings(
    device: &Device,
    queue: &Queue,
    name: &str,
    images: &[&[u8]],
    mips: bool,
) -> Result<TextureView> {
    let mut texture: Option<Texture> = None;
    for (layer, bytes) in images.iter().enumerate() {
        let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info()?;
        let (width, height) = reader.info().size();
        let levels = if mips {
            1 + width.max(height).ilog2()
        } else {
            1
        };
        let image = texture.get_or_insert_with(|| {
            device.create_texture(&TextureDescriptor {
                label: Some(name),
                size: Extent3d {
                    width,
                    height,
                    depth_or_array_layers: images.len() as u32,
                },
                mip_level_count: levels,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: COLOR,
                usage: TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
        });
        ensure!(
            image.width() == width && image.height() == height,
            "{name} layer dimensions"
        );
        let mut rgb = vec![0; reader.output_buffer_size().unwrap_or_default()];
        let info = reader.next_frame(&mut rgb)?;
        ensure!(
            info.color_type == png::ColorType::Rgb && info.bit_depth == png::BitDepth::Eight,
            "{name} expected RGB8"
        );
        let mut texels = Vec::with_capacity((width * height) as usize);
        for &[r, g, b] in rgb.as_chunks::<3>().0 {
            texels.push([r, g, b, 255]);
        }
        drop(rgb);
        write_mips(queue, image, layer as u32, texels);
    }
    Ok(texture
        .expect("one or more layers")
        .create_view(&TextureViewDescriptor::default()))
}

fn write_mips(queue: &Queue, image: &Texture, layer: u32, mut texels: Vec<[u8; 4]>) {
    let (mut width, mut height) = (image.width(), image.height());
    let levels = image.mip_level_count();
    for level in 0..levels {
        queue.write_texture(
            TexelCopyTextureInfo {
                texture: image,
                mip_level: level,
                origin: Origin3d {
                    x: 0,
                    y: 0,
                    z: layer,
                },
                aspect: TextureAspect::All,
            },
            bytemuck::cast_slice(&texels),
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: None,
            },
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        if level + 1 == levels {
            break;
        }
        let w = width as usize;
        let h = height as usize;
        width = (width / 2).max(1);
        height = (height / 2).max(1);
        for y in 0..height as usize {
            for x in 0..width as usize {
                let i = 2 * y * w + 2 * x;
                let right = usize::from(w > 1);
                let below = if h > 1 { w } else { 0 };
                let pixels = [
                    texels[i],
                    texels[i + right],
                    texels[i + below],
                    texels[i + right + below],
                ];
                texels[y * width as usize + x] = std::array::from_fn(|c| {
                    ((u16::from(pixels[0][c])
                        + u16::from(pixels[1][c])
                        + u16::from(pixels[2][c])
                        + u16::from(pixels[3][c])
                        + 2)
                        / 4) as u8
                });
            }
        }
        texels.truncate((width * height) as usize);
    }
}

pub fn atlas(
    device: &Device,
    queue: &Queue,
    name: &str,
    size: (u32, u32),
    texels: Vec<[u8; 4]>,
) -> TextureView {
    let image = device.create_texture(&TextureDescriptor {
        label: Some(name),
        size: Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1 + size.0.max(size.1).ilog2(),
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: COLOR,
        usage: TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    write_mips(queue, &image, 0, texels);
    image.create_view(&TextureViewDescriptor::default())
}

pub fn materials(
    device: &Device,
    queue: &Queue,
    shadow: &TextureView,
    signs: &TextureView,
) -> Result<(BindGroupLayout, BindGroup)> {
    macro_rules! paint {
        ($name:literal) => {
            include_bytes!(concat!("../../../Assets/paint/", $name, ".png")).as_slice()
        };
    }
    let wardrobe = paintings(
        device,
        queue,
        "Winter",
        &[
            paint!("Boots"),
            paint!("Hat"),
            paint!("Jacket"),
            paint!("Mittens"),
            paint!("Pants"),
            paint!("PlayerHead"),
        ],
        true,
    )?;
    let polar = paintings(
        device,
        queue,
        "polar",
        &[include_bytes!("../../../Assets/polar.png")],
        false,
    )?;
    let gouache = paintings(device, queue, "Gouache", &[paint!("Gouache")], true)?;
    let color = paintings(
        device,
        queue,
        "SurfaceColor",
        &[paint!("SurfaceColor")],
        true,
    )?;
    let normal = paintings(
        device,
        queue,
        "SurfaceNormal",
        &[paint!("SurfaceNormal")],
        true,
    )?;
    let orm = paintings(device, queue, "SurfaceORM", &[paint!("SurfaceORM")], true)?;
    let expressions = paintings(device, queue, "Expressions", &[paint!("Expressions")], true)?;
    let wrap = SamplerDescriptor {
        address_mode_u: AddressMode::Repeat,
        address_mode_v: AddressMode::Repeat,
        ..Default::default()
    };
    let linear = device.create_sampler(&SamplerDescriptor {
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        mipmap_filter: FilterMode::Linear,
        ..wrap.clone()
    });
    let nearest = device.create_sampler(&wrap);
    let comparison = device.create_sampler(&SamplerDescriptor {
        compare: Some(CompareFunction::LessEqual),
        min_filter: FilterMode::Linear,
        mag_filter: FilterMode::Linear,
        ..Default::default()
    });
    let layout = layout(
        device,
        "surface materials",
        &[
            BindingType::Texture {
                sample_type: TextureSampleType::Float { filterable: true },
                view_dimension: TextureViewDimension::D2Array,
                multisampled: false,
            },
            IMAGE,
            IMAGE,
            IMAGE,
            IMAGE,
            IMAGE,
            SAMPLER,
            SAMPLER,
            BindingType::Texture {
                sample_type: TextureSampleType::Depth,
                view_dimension: TextureViewDimension::D2,
                multisampled: false,
            },
            BindingType::Sampler(SamplerBindingType::Comparison),
            IMAGE,
            IMAGE,
        ],
    );
    use BindingResource::{Sampler as S, TextureView as V};
    let group = bind(
        device,
        &layout,
        "surface materials",
        &[
            V(&wardrobe),
            V(&polar),
            V(&gouache),
            V(&color),
            V(&normal),
            V(&orm),
            S(&linear),
            S(&nearest),
            V(shadow),
            S(&comparison),
            V(&expressions),
            V(signs),
        ],
    );
    Ok((layout, group))
}
