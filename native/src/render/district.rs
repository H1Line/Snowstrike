//! The single-surface, indexed meshes in Maps/District are already palette
//! coloured. Read their compressed vertex streams without running an importer.
use super::mesh::{Mesh, Vertex};
use anyhow::{Context, Result, ensure};
use glam::{Vec3, vec3};
use ruzstd::decoding::FrameDecoder;
use snowstrike::arena::Part;

fn take<'a>(input: &mut &'a [u8], size: usize) -> Result<&'a [u8]> {
    input.split_off(..size).context("truncated district mesh")
}

fn integer(input: &mut &[u8]) -> Result<usize> {
    Ok(u32::from_le_bytes(take(input, 4)?.try_into()?) as usize)
}

fn decompress(mut bytes: &[u8]) -> Result<Vec<u8>> {
    ensure!(
        take(&mut bytes, 4)? == b"RSCC" && integer(&mut bytes)? == 2,
        "expected Zstandard mesh"
    );
    let block = integer(&mut bytes)?;
    let len = integer(&mut bytes)?;
    ensure!(
        block == 4096 && (1..=4 * 1024 * 1024).contains(&len),
        "unexpected mesh length"
    );
    // All blocks are independent Zstandard frames. Validate the block table
    // and feed the concatenated frames to one bounded decoder.
    let mut compressed = 0usize;
    for _ in 0..=len / block {
        compressed = compressed
            .checked_add(integer(&mut bytes)?)
            .context("bad frame lengths")?;
    }
    let frames = take(&mut bytes, compressed)?;
    ensure!(bytes == b"RSCC", "unexpected mesh footer");
    let mut decoder = FrameDecoder::new();
    decoder.set_max_window_size(1 << 20);
    let mut buf = vec![0; len];
    ensure!(
        decoder.decode_all(frames, &mut buf)? == len,
        "mesh size mismatch"
    );
    Ok(buf)
}

fn key(input: &mut &[u8], name: &[u8], kind: usize) -> Result<()> {
    ensure!(
        integer(input)? == 5
            && integer(input)? == name.len() + 1
            && take(input, name.len())? == name
            && take(input, 1)? == [0]
            && integer(input)? == kind,
        "bad district surface field"
    );
    Ok(())
}

fn stream<'a>(input: &mut &'a [u8], name: &[u8]) -> Result<&'a [u8]> {
    key(input, name, 31)?;
    let len = integer(input)?;
    let data = take(input, len)?;
    take(input, (4 - len % 4) % 4)?;
    Ok(data)
}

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
    let raw = decompress(part.mesh())?;
    let header = raw.get(..512).context("missing ArrayMesh header")?;
    let start = header
        .windows(7)
        .position(|k| k == b"format\0")
        .context("missing format")?;
    let mut cursor = &raw[start.checked_sub(8).context("bad format offset")?..];
    key(&mut cursor, b"format", 40)?;
    ensure!(
        integer(&mut cursor)? == 0x103f && integer(&mut cursor)? == 8,
        "unexpected vertex format"
    );
    key(&mut cursor, b"primitive", 3)?;
    ensure!(integer(&mut cursor)? == 3, "expected triangles");
    let data = stream(&mut cursor, b"vertex_data")?;
    key(&mut cursor, b"vertex_count", 3)?;
    let count = integer(&mut cursor)?;
    let attrs = stream(&mut cursor, b"attribute_data")?;
    ensure!(
        (1..65536).contains(&count) && data.len() == count * 20 && attrs.len() == count * 20,
        "bad vertex buffers"
    );
    key(&mut cursor, b"aabb", 15)?;
    take(&mut cursor, 24)?;
    key(&mut cursor, b"uv_scale", 50)?;
    take(&mut cursor, 16)?;
    let packed = stream(&mut cursor, b"index_data")?;
    key(&mut cursor, b"index_count", 3)?;
    let len = integer(&mut cursor)?;
    ensure!(
        len.is_multiple_of(3) && len * 2 == packed.len(),
        "bad index buffer"
    );
    let indices: Vec<_> = packed
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| u16::from_le_bytes(pair) as u32)
        .collect();
    ensure!(
        indices.iter().all(|&index| index < count as u32),
        "bad triangle index"
    );
    let (positions, normals) = data.split_at(count * 12);
    let mut vertices = Vec::with_capacity(count);
    for (i, attr) in attrs.as_chunks::<20>().0.iter().enumerate() {
        let (normal, tangent) = tangent_frame(&normals[8 * i..]);
        let v = Vertex {
            position: floats(&positions[12 * i..]),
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
        use snowstrike::arena::district::District;
        let font = FontRef::try_from_slice(include_bytes!("../../../Assets/fonts/Inter.ttf"))?;
        let mut regions = Regions::new();
        let dim = LABEL_SIZE as usize;
        let mut texels = vec![[0, 0, 0, 0]; dim * dim];
        let mut y = 0;
        for sign in District::signs() {
            if regions.contains_key(sign.text) {
                continue;
            }
            let scale = sign.size * font.height_unscaled() / font.units_per_em().unwrap();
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
            let border = sign.outline as usize;
            let pad = border + 4;
            let w = pen.ceil() as usize + 2 * pad;
            let h = sign.size as usize + 2 * pad;
            ensure!(w <= dim && y + h <= dim, "district label atlas overflow");
            let mut ink = vec![0u8; w * h];
            for g in glyphs {
                let bounds = g.px_bounds();
                let left = pad as i32 + bounds.min.x as i32;
                let top = (h as f32 * 0.5 + sign.size * 0.36 + bounds.min.y).round() as i32;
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
                        let start = (y + j) * dim;
                        let line = &mut texels
                            [start + col.saturating_sub(dx)..=start + (col + dx).min(w - 1)];
                        for pixel in line {
                            pixel[3] = pixel[3].max(alpha);
                        }
                    }
                }
            }
            for (i, &value) in ink.iter().enumerate() {
                let dest = &mut texels[(y + i / w) * dim + i % w];
                let blend = value as f32 / 255.;
                for (j, ch) in dest[..3].iter_mut().enumerate() {
                    *ch = ((1. - blend) * f32::from(sign.edge[j]) + blend * f32::from(sign.tint[j]))
                        .round() as u8;
                }
            }
            regions.insert(sign.text, [0., y as f32, w as f32, h as f32]);
            y += h + 8;
        }
        Ok(Self { texels, regions })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
            for v in &mesh.vertices {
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

    #[test]
    fn malformed_mesh_containers_are_rejected() {
        let mesh = Part::Gate.mesh();
        for n in [0, 5, 16, 63, mesh.len() - 1] {
            assert!(decompress(&mesh[..n]).is_err());
        }
        let mut bad = mesh.to_vec();
        bad[12..16].fill(255);
        assert!(decompress(&bad).is_err());
    }
}
