//! Six-byte records shared with Maps/timber.gd. Only the host edits wood,
//! resolves its supports and awards points. Clients rebuild solid cover.
use super::{Key, Kind, Piece, Timber};
use anyhow::{Context, Result, ensure};
use glam::IVec3;
use std::collections::HashSet;

const RECORD: usize = 6;
// Networking/session.gd limits the entire decompressed match snapshot.
const MAX_SNAPSHOT: usize = 262_144;

impl Piece {
    fn record(self) -> [u8; RECORD] {
        let cell = self.key.cell;
        [
            (cell.x + 128) as u8,
            cell.y as u8,
            (cell.z + 128) as u8,
            self.key.kind as u8,
            self.mask,
            self.hp,
        ]
    }

    fn read([x, y, z, tag, mask, hp]: [u8; RECORD]) -> Result<Self> {
        let &kind = Kind::ALL.get(tag as usize).context("unknown timber kind")?;
        ensure!(mask < kind.variants(), "invalid timber mask");
        ensure!(
            mask != 0 || matches!(kind, Kind::Stairs | Kind::Roof),
            "empty timber panel"
        );
        ensure!((1..=kind.hp()).contains(&hp), "invalid timber health");
        let cell = IVec3::new(i32::from(x) - 128, i32::from(y), i32::from(z) - 128);
        let piece = Self {
            key: Key { cell, kind },
            mask,
            hp,
            team: None,
            rooted: false,
        };
        ensure!(piece.in_bounds(), "timber outside map");
        Ok(piece)
    }
}

impl Timber {
    pub fn snapshot(&self) -> &[u8] {
        self.snapshot.get_or_init(|| {
            let mut data = Vec::with_capacity(self.pieces.len() * RECORD);
            for piece in &self.pieces {
                data.extend(piece.record());
            }
            data
        })
    }

    /// Replace the client replica atomically. Reject the entire snapshot on
    /// a bad record so the visible pieces and collision index stay in sync.
    pub fn read_snapshot(&mut self, data: &[u8]) -> Result<()> {
        let (records, tail) = data.as_chunks::<RECORD>();
        ensure!(
            data.len() <= MAX_SNAPSHOT && tail.is_empty(),
            "bad timber snapshot size"
        );
        if self.replica && self.snapshot() == data {
            return Ok(());
        }
        let mut pieces = Vec::with_capacity(records.len());
        let mut keys = HashSet::with_capacity(records.len());
        for &record in records {
            let piece = Piece::read(record)?;
            let key = piece.key;
            ensure!(
                keys.insert(key) && !key.conflict().is_some_and(|other| keys.contains(&other)),
                "conflicting timber pieces"
            );
            pieces.push(piece);
        }
        let same_shape = self.replica
            && self.pieces.len() == pieces.len()
            && self
                .pieces
                .iter()
                .zip(&pieces)
                .all(|(a, b)| a.key == b.key && a.mask == b.mask);
        self.replica = true;
        self.pieces = pieces;
        self.cooldown.clear();
        self.joints.clear();
        self.snapshot = data.to_vec().into();
        if !same_shape {
            self.rebuild_collision();
        }
        Ok(())
    }
}
