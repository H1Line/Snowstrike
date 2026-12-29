//! The renderer and the Outskirts scenery placement pass use the same
//! compressed surfaces. Keep just the local bounding boxes after loading.
use super::Part;
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use ruzstd::decoding::FrameDecoder;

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

pub struct Buffers<'a> {
    pub positions: &'a [[u8; 12]],
    pub frames: &'a [[u8; 8]],
    pub attributes: &'a [[u8; 20]],
    pub indices: &'a [[u8; 2]],
}

impl Part {
    pub fn read_mesh<T>(self, read: impl FnOnce(Buffers<'_>) -> Result<T>) -> Result<T> {
        let raw = decompress(self.mesh())?;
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
        let bounds = take(&mut cursor, 24)?;
        let min = Vec3::from_array(floats(bounds));
        let size = Vec3::from_array(floats(&bounds[12..]));
        ensure!(
            min.is_finite() && size.is_finite() && size.min_element() >= 0.,
            "invalid mesh bounds"
        );
        key(&mut cursor, b"uv_scale", 50)?;
        take(&mut cursor, 16)?;
        let packed = stream(&mut cursor, b"index_data")?;
        key(&mut cursor, b"index_count", 3)?;
        let len = integer(&mut cursor)?;
        ensure!(
            len.is_multiple_of(3) && len * 2 == packed.len(),
            "bad index buffer"
        );

        let indices = packed.as_chunks::<2>().0;
        ensure!(
            indices
                .iter()
                .all(|&pair| usize::from(u16::from_le_bytes(pair)) < count),
            "bad triangle index"
        );
        let (positions, normals) = data.split_at(count * 12);
        let _ = self.template().bounds.set((min, size));
        read(Buffers {
            positions: positions.as_chunks::<12>().0,
            frames: normals.as_chunks::<8>().0,
            attributes: attrs.as_chunks::<20>().0,
            indices,
        })
    }

    pub fn bounds(self) -> Result<(Vec3, Vec3)> {
        let bounds = &self.template().bounds;
        if bounds.get().is_none() {
            self.read_mesh(|_| Ok(()))?;
        }
        bounds.get().copied().context("missing mesh bounds")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
