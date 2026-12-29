//! Read the original palette, surface finish and tangent frames for town props.
use super::mesh::{Mesh, Vertex};
use anyhow::{Result, ensure};
use glam::{Vec3, vec3};
use snowstrike::arena::Part;

fn floats<const N: usize>(bytes: &[u8]) -> [f32; N] {
    let chunks = bytes.as_chunks::<4>().0;
    std::array::from_fn(|i| f32::from_le_bytes(chunks[i]))
}

fn octahedral(x: f32, y: f32) -> Vec3 {
    let z = 1. - x.abs() - y.abs();
    let fold = |n: f32| n - n.signum() * (-z).max(0.);
    vec3(fold(x), fold(y), z).normalize()
}

fn tangent_frame(bytes: &[u8]) -> ([f32; 3], [f32; 4]) {
    let [nx, ny, tx, ty] = std::array::from_fn(|i| {
        f32::from(u16::from_le_bytes([bytes[2 * i], bytes[2 * i + 1]])) * (2. / 65535.) - 1.
    });
    // The second octahedral pair stores the bitangent sign in the high bit of Y.
    let tangent = octahedral(tx, ty.abs() * 2. - 1.).extend(ty.signum());
    (octahedral(nx, ny).to_array(), tangent.to_array())
}

pub fn load(part: Part) -> Result<Mesh> {
    part.read_mesh(|data| {
        let indices = data
            .indices
            .iter()
            .map(|&pair| u32::from(u16::from_le_bytes(pair)))
            .collect();
        let mut vertices = Vec::with_capacity(data.positions.len());
        for (i, attr) in data.attributes.iter().enumerate() {
            let (normal, tangent) = tangent_frame(&data.frames[i]);
            let v = Vertex {
                position: floats(&data.positions[i]),
                normal,
                uv: floats(&attr[4..]),
                finish: floats(&attr[12..]),
                color: std::array::from_fn(|j| f32::from(attr[j]) / 255.),
                joints: [0; 4],
                // Static district meshes share the skin weight slot with animated models.
                weights: tangent,
            };
            ensure!(
                Vec3::from_array(v.position).is_finite()
                    && v.uv.iter().chain(&v.finish).all(|n| n.is_finite()),
                "non-finite vertex"
            );
            vertices.push(v);
        }
        Ok(Mesh { vertices, indices })
    })
}

pub const LABEL_SIZE: u32 = 1024;
pub type Regions = std::collections::BTreeMap<&'static str, [f32; 4]>;
pub struct Signs {
    pub texels: Vec<[u8; 4]>,
    pub regions: Regions,
}

impl Signs {
    pub fn new() -> Result<Self> {
        use ab_glyph::{Font, FontRef, ScaleFont, point};
        use snowstrike::arena::{district::District, outskirts::Outskirts};
        let font = FontRef::try_from_slice(include_bytes!("../../../Assets/fonts/Inter.ttf"))?;
        let mut regions = Regions::new();
        let dim = LABEL_SIZE as usize;
        let mut texels = vec![[0, 0, 0, 0]; dim * dim];
        let (mut x, mut y, mut row_height) = (0, 0, 0);
        for sign in District::signs().iter().chain(Outskirts::signs()) {
            if regions.contains_key(sign.text) {
                continue;
            }
            // Label3D used the engine's default font. Fit the bundled Inter
            // outlines to the original advances (pixels at 94 and 54 pt).
            let mut scale = ab_glyph::PxScale::from(
                sign.size * font.height_unscaled() / font.units_per_em().unwrap(),
            );
            let natural: f32 = sign
                .text
                .chars()
                .map(|ch| font.as_scaled(scale).h_advance(font.glyph_id(ch)))
                .sum();
            let advance = match sign.text {
                "A" | "B" => 62.,
                "C" => 60.,
                "D" => 69.,
                "ГСК  •  98" => 411.,
                "КОТЕЛЬНАЯ" => 561.,
                "ШКОЛА  № 98" => 641.,
                "ЛЕДОВАЯ ТРАССА" => 475.,
                "ЦЕХ СБОРКИ" => 340.,
                "ПОЛИГОН ХУА" => 394.,
                "МЕТЕОСТАНЦИЯ" => 443.,
                _ => natural,
            };
            scale.x *= advance / natural.max(1.);
            let scaled = font.as_scaled(scale);
            let mut glyphs = Vec::new();
            let mut pen = 0.;
            for ch in sign.text.chars() {
                let id = font.glyph_id(ch);
                if let Some(glyph) =
                    font.outline_glyph(id.with_scale_and_position(scale, point(pen, 0.)))
                {
                    glyphs.push(glyph);
                }
                pen += scaled.h_advance(id);
            }
            let border = (sign.outline * 0.25).round() as usize;
            let pad = border + 4;
            let w = pen.ceil() as usize + 2 * pad;
            let h = sign.size as usize + 2 * pad;
            if x + w > dim {
                y += row_height + 8;
                x = 0;
                row_height = 0;
            }
            row_height = row_height.max(h);
            ensure!(w <= dim && y + h <= dim, "district label atlas overflow");
            let mut ink = vec![0u8; w * h];
            for g in glyphs {
                let bounds = g.px_bounds();
                let left = pad as i32 + bounds.min.x as i32;
                let top = (h as f32 * 0.5 + sign.size * 0.39 + bounds.min.y).round() as i32;
                g.draw(|x, y, coverage| {
                    let x = (x as i32 + left) as usize;
                    let y = (y as i32 + top) as usize;
                    if x < w && y < h {
                        ink[y * w + x] = ink[y * w + x].max((coverage * 255.).round() as u8);
                    }
                });
            }
            // Rasterize the rounded outline along horizontal spans.
            for row in 0..h {
                for col in 0..w {
                    let alpha = ink[row * w + col];
                    if alpha == 0 {
                        continue;
                    }
                    for dy in -(border as i32)..=border as i32 {
                        let j = (row as i32 + dy) as usize;
                        if j >= h {
                            continue;
                        }
                        let dx = (border * border - (dy * dy) as usize).isqrt();
                        let start = (y + j) * dim + x;
                        let line = &mut texels
                            [start + col.saturating_sub(dx)..=start + (col + dx).min(w - 1)];
                        for pixel in line {
                            pixel[3] = pixel[3].max(alpha);
                        }
                    }
                }
            }
            for (i, &value) in ink.iter().enumerate() {
                let dest = &mut texels[(y + i / w) * dim + x + i % w];
                let blend = value as f32 / 255.;
                for (j, ch) in dest[..3].iter_mut().enumerate() {
                    *ch = ((1. - blend) * f32::from(sign.edge[j]) + blend * f32::from(sign.tint[j]))
                        .round() as u8;
                }
            }
            regions.insert(sign.text, [x as f32, y as f32, w as f32, h as f32]);
            x += w + 8;
        }
        Ok(Self { texels, regions })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context;
    #[test]
    fn original_town_meshes_and_atlas_coordinates() -> Result<()> {
        let (mut vertices, mut indices) = (0, 0);
        for &part in Part::ALL {
            let mesh = load(part).with_context(|| format!("{part:?}"))?;
            vertices += mesh.vertices.len();
            indices += mesh.indices.len();
            if part == Part::Gate {
                let v = mesh.vertices[606];
                assert!(Vec3::from(v.position).distance(vec3(2.995, 3.980512, 0.1264)) < 0.00001);
                assert!(Vec3::from(v.normal).distance(vec3(0.69503, 0.718981, 0.000065)) < 0.00001);
                assert!((v.uv[0] + 0.103607).abs() < 0.00001);
                assert_eq!(v.finish, [0.5625, 1.]);
            } else if part == Part::Garage0 {
                let t = glam::Vec4::from_array(mesh.vertices[0].weights);
                assert!(t.truncate().distance(Vec3::NEG_X) < 0.0001);
                assert_eq!(t.w, 1.);
                let v = mesh.vertices[2841];
                assert_eq!(v.color, [1., 223. / 255., 138. / 255., 0.]);
            }
            let (min, size) = part.bounds()?;
            for v in &mesh.vertices {
                let position = Vec3::from_array(v.position);
                assert!(position.cmpge(min - Vec3::splat(1e-4)).all());
                assert!(position.cmple(min + size + Vec3::splat(1e-4)).all());
                let tangent = glam::Vec4::from_array(v.weights);
                assert_eq!(tangent.w.abs(), 1.);
                assert!(tangent.truncate().is_normalized());
                assert!(
                    Vec3::from(v.normal).dot(tangent.truncate()).abs() < 0.001,
                    "{part:?} at {:?}",
                    v.position
                );
            }
        }
        assert_eq!((vertices, indices), (227703, 356244));
        Ok(())
    }
}
