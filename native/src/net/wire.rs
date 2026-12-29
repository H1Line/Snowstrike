//! Native ENet framing. Input records match the original byte layout.
//! Snapshots use typed Rust values instead of engine-specific Variant objects.
use anyhow::{Context, Result, ensure};
use flate2::{Compression, Decompress, FlushDecompress, Status, write::ZlibEncoder};
use ruzstd::{
    decoding::FrameDecoder,
    encoding::{CompressionLevel, compress_to_vec},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{collections::BTreeMap, io::Write};

use crate::{
    arena::timber::Action,
    simulation::Event,
    training::{Message, mega::Request, room::Registration},
};

pub(super) const VERSION: u32 = u32::from_be_bytes(*b"SSN1");
pub(super) const CONTROL: u8 = 0;
pub(super) const INPUT: u8 = 1;
pub(super) const STATE: u8 = 2;
pub(super) const TRANSITION: u8 = 3;
pub(super) const FX: u8 = 4;
pub(super) const CHANNELS: usize = 5;

pub(super) const MAX_SNAPSHOT: usize = 262_144;
pub(super) const PART: usize = 1120;
const HEADER: usize = 6;
const MAX_PARTS: usize = 240;
const LAG: u32 = 9;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ActionRequest {
    Start,
    Warmup,
    Kick(i32),
    Build(Action, f32, f32),
    Supply(Request),
    Pickup(u32),
    Deflect(u64, usize),
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) enum ClientMessage {
    Join(Registration),
    Request { serial: u32, action: ActionRequest },
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) enum Notice {
    Refused(String),
    Feedback { tick: u32, event: Event },
    Feed { tick: u32, message: Message },
}

pub(super) fn encode<T: Serialize>(message: &T) -> Result<Vec<u8>> {
    let bytes = postcard::to_allocvec(message).context("Не удалось записать пакет")?;
    ensure!(bytes.len() <= MAX_SNAPSHOT, "Слишком большой пакет");
    Ok(bytes)
}

pub(super) fn decode<T: DeserializeOwned>(data: &[u8]) -> Result<T> {
    ensure!(data.len() <= MAX_SNAPSHOT, "Слишком большой пакет");
    let (message, extra) = postcard::take_from_bytes(data).context("Неверный формат пакета")?;
    ensure!(extra.is_empty(), "Лишние данные в пакете");
    Ok(message)
}

/// The first four bytes identify the recipient. ENet delivers this full
/// transition reliably on its own channel, even if a newer state races it.
pub(super) fn transition(raw: &[u8]) -> Result<Vec<u8>> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(raw)?;
    Ok(encoder.finish()?)
}

pub(super) fn read_transition(packet: &[u8]) -> Result<(i32, Vec<u8>)> {
    ensure!(
        packet.len() > 4 && packet.len() <= MAX_PARTS * PART,
        "Неверный размер перехода"
    );
    let id = i32::from_le_bytes(packet[..4].try_into().unwrap());
    ensure!(id > 0, "Неверный номер игрока");
    let mut decoder = Decompress::new(true);
    let mut bytes = Vec::with_capacity(MAX_SNAPSHOT + 1);
    let status = decoder.decompress_vec(&packet[4..], &mut bytes, FlushDecompress::Finish)?;
    ensure!(
        status == Status::StreamEnd
            && !bytes.is_empty()
            && bytes.len() <= MAX_SNAPSHOT
            && decoder.total_in() as usize == packet.len() - 4,
        "Неверный размер состояния"
    );
    Ok((id, bytes))
}

/// Each ordinary snapshot is independent. A lost fragment never stalls the
/// next frame. The final little-endian word bounds decoded output.
pub(super) fn fragments(stamp: u32, raw: &[u8]) -> Result<Vec<Vec<u8>>> {
    ensure!(
        !raw.is_empty() && raw.len() <= MAX_SNAPSHOT,
        "Неверный размер состояния"
    );
    let mut bytes = compress_to_vec(raw, CompressionLevel::Fastest);
    bytes.extend_from_slice(&(raw.len() as u32).to_le_bytes());
    let count = bytes.len().div_ceil(PART);
    ensure!(count <= MAX_PARTS, "Состояние не помещается в пакеты");
    Ok(bytes
        .chunks(PART)
        .enumerate()
        .map(|(index, data)| {
            let mut part = Vec::with_capacity(data.len() + HEADER);
            part.extend_from_slice(&stamp.to_le_bytes());
            part.extend_from_slice(&[index as u8, count as u8]);
            part.extend_from_slice(data);
            part
        })
        .collect())
}

fn unpack(data: &[u8]) -> Result<Vec<u8>> {
    ensure!(
        data.len() >= 8 && data.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]),
        "Неизвестный формат состояния"
    );
    let (frame, tail) = data.split_at(data.len() - 4);
    let len = u32::from_le_bytes(tail.try_into().unwrap()) as usize;
    ensure!(
        (1..=MAX_SNAPSHOT).contains(&len),
        "Слишком большое состояние"
    );
    let mut output = vec![0; len];
    let mut decoder = FrameDecoder::new();
    decoder.set_max_window_size(MAX_SNAPSHOT as u64);
    ensure!(
        decoder.decode_all(frame, &mut output)? == len,
        "Неполное состояние"
    );
    Ok(output)
}

struct Partial {
    pieces: Vec<Option<Vec<u8>>>,
    received: usize,
}

#[derive(Default)]
pub(super) struct Assembler {
    pending: BTreeMap<u32, Partial>,
    newest: u32,
}

impl Assembler {
    pub fn discard_through(&mut self, stamp: u32) {
        self.pending.retain(|&s, _| s > stamp);
    }

    pub fn receive(&mut self, part: &[u8], last: Option<u32>) -> Result<Option<(u32, Vec<u8>)>> {
        ensure!(
            (HEADER + 1..=HEADER + PART).contains(&part.len()),
            "Неверный размер фрагмента"
        );
        let stamp = u32::from_le_bytes(part[..4].try_into().unwrap());
        if last.is_some_and(|s| stamp <= s) || self.newest.saturating_sub(stamp) > LAG {
            return Ok(None);
        }
        let index = part[4] as usize;
        let count = part[5] as usize;
        let data = &part[HEADER..];
        ensure!(
            index < count && count <= MAX_PARTS && (index + 1 == count || data.len() == PART),
            "Неверный номер фрагмента"
        );
        self.newest = self.newest.max(stamp);
        self.pending.retain(|&s, _| self.newest - s <= LAG);
        let frame = self.pending.entry(stamp).or_insert_with(|| Partial {
            pieces: vec![None; count],
            received: 0,
        });
        ensure!(
            frame.pieces.len() == count,
            "Несогласованное число фрагментов"
        );
        if let Some(old) = &frame.pieces[index] {
            ensure!(old == data, "Содержимое фрагмента изменилось");
            return Ok(None);
        }
        frame.pieces[index] = Some(data.to_vec());
        frame.received += 1;
        if frame.received != count {
            return Ok(None);
        }
        let frame = self.pending.remove(&stamp).unwrap();
        let mut bytes = Vec::with_capacity(count * PART);
        for piece in frame.pieces.into_iter().flatten() {
            bytes.extend_from_slice(&piece);
        }
        Ok(Some((stamp, unpack(&bytes)?)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn random_data(len: usize) -> Vec<u8> {
        let mut rng = crate::random::Random::new(19898);
        (0..len).map(|_| rng.range(0, 255) as u8).collect()
    }
    #[test]
    fn reorder_duplicates_missing_frames_and_both_compression_formats() -> Result<()> {
        for len in [3, 3500, 20_000, MAX_SNAPSHOT] {
            let raw = random_data(len);
            let mut transition_packet = 42_i32.to_le_bytes().to_vec();
            transition_packet.extend(transition(&raw)?);
            let (id, original) = read_transition(&transition_packet)?;
            assert_eq!(id, 42);
            assert_eq!(original, raw);
            let mut a = Assembler::default();
            let parts = fragments(900, &raw)?;
            if len > PART {
                assert!(parts.len() > 1);
            }
            for part in parts.iter().skip(1).rev() {
                assert!(a.receive(part, None)?.is_none());
                assert!(a.receive(part, None)?.is_none());
            }
            let (stamp, bytes) = a.receive(&parts[0], None)?.unwrap();
            assert_eq!(stamp, 900);
            assert_eq!(bytes, raw);
            assert!(a.receive(&parts[0], Some(900))?.is_none());
        }
        Ok(())
    }

    #[test]
    fn bounded_assemblies_even_when_a_part_never_arrives() -> Result<()> {
        let mut a = Assembler::default();
        let mut parts = fragments(0, &random_data(3400))?;
        for s in 1_u32..500 {
            parts[0][..4].copy_from_slice(&s.to_le_bytes());
            assert!(a.receive(&parts[0], None)?.is_none());
            assert!(a.pending.len() <= 10);
        }
        assert!(a.receive(&parts[1], None)?.is_none());
        let next = fragments(500, &[1; 1200])?;
        assert_eq!(a.receive(&next[0], None)?.unwrap().1, [1; 1200]);
        a.discard_through(500);
        assert!(a.pending.is_empty());
        Ok(())
    }

    #[test]
    fn reject_invalid_lengths_counts_mixed_frames_and_trailing_data() -> Result<()> {
        let mut a = Assembler::default();
        let parts = fragments(4, &random_data(5200))?;
        assert!(a.receive(&parts[0], None)?.is_none());
        let mut bad = parts[0].clone();
        bad[5] += 1;
        assert!(a.receive(&bad, None).is_err());
        bad = parts[0].clone();
        bad[HEADER] ^= 1;
        assert!(a.receive(&bad, None).is_err());
        assert!(a.receive(&parts[0][..HEADER + 2], None).is_err());
        assert!(a.receive(&[], None).is_err());
        assert!(a.receive(&[0; HEADER + PART + 1], None).is_err());
        assert!(a.receive(&[1, 0, 0, 0, 1, 1, 0], None).is_err());
        for len in [0_u32, 5, MAX_SNAPSHOT as u32 + 1] {
            let mut z = fragments(6, &[0; 200])?.remove(0);
            let n = z.len();
            z[n - 4..].copy_from_slice(&len.to_le_bytes());
            assert!(a.receive(&z, None).is_err());
        }
        let mut zip = 1_i32.to_le_bytes().to_vec();
        zip.extend(transition(&[1; 200])?);
        assert!(read_transition(&zip[..zip.len() - 1]).is_err());
        zip.push(42);
        assert!(read_transition(&zip).is_err());
        zip.truncate(4);
        zip.extend(transition(&vec![1; MAX_SNAPSHOT + 1])?);
        assert!(read_transition(&zip).is_err());
        assert!(decode::<ClientMessage>(&[255]).is_err());
        assert!(decode::<u8>(&[0, 1]).is_err());
        Ok(())
    }
}
