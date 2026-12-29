//! Player-built structures on Outskirts (Maps/timber.gd).
mod geometry;
mod placement;
mod snapshot;
pub use geometry::{Geometry, Triangle, prism};

use super::{Arena, Block, Surface, spatial::Spatial};
use crate::player::Player;
use glam::{IVec3, Vec3};
use std::{collections::HashMap, f32::consts::FRAC_PI_2, sync::OnceLock};

const GRID: f64 = 2.7;
pub const CELL: f32 = GRID as f32;
pub const HALF: f32 = CELL * 0.5;
const REACH: f32 = 8.;
const NORTH: Vec3 = Vec3::NEG_Z;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Action {
    Wall,
    Floor,
    Stairs,
    Roof,
    Edit,
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Kind {
    Wall,
    Floor,
    Stairs,
    Roof,
    Side,
}

impl Kind {
    pub const ALL: [Self; 5] = [
        Self::Wall,
        Self::Floor,
        Self::Stairs,
        Self::Roof,
        Self::Side,
    ];

    pub const fn variants(self) -> u8 {
        if matches!(self, Self::Stairs) { 4 } else { 16 }
    }

    pub const fn hp(self) -> u8 {
        if matches!(self, Self::Wall | Self::Side) {
            72
        } else {
            54
        }
    }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Key {
    pub cell: IVec3,
    pub kind: Kind,
}

impl Key {
    pub fn location(self) -> Vec3 {
        // The script multiplies the integer coordinates in double precision.
        // Rounding before that step shifts seams at the far end of the grid.
        (self.cell.as_dvec3() * GRID).as_vec3()
    }

    fn conflict(self) -> Option<Self> {
        let kind = match self.kind {
            Kind::Roof => Kind::Stairs,
            Kind::Stairs => Kind::Roof,
            _ => return None,
        };
        Some(Self { kind, ..self })
    }

    fn target(p: &Player, action: Action, direction: Vec3, turn: u8) -> Self {
        let forward = NORTH.rotate_y(f32::from(turn) * FRAC_PI_2).round();
        let kind = match action {
            Action::Wall if forward.x != 0. => Kind::Side,
            Action::Wall => Kind::Wall,
            Action::Floor => Kind::Floor,
            Action::Stairs => Kind::Stairs,
            Action::Roof => Kind::Roof,
            Action::Edit => unreachable!(),
        };
        let mut point = p.position;
        if action == Action::Wall {
            point += forward * 0.55;
        } else {
            if direction.y > -0.6 {
                point += forward * CELL;
            }
            if direction.y > 0.53 {
                point.y += CELL;
            }
        }
        let mut cell = (point.as_dvec3() / GRID).round().as_ivec3();
        cell.y = cell.y.max(0);
        // Share the edge key when looking at a wall from the opposite side.
        if kind == Kind::Wall && forward.z > 0. {
            cell.z += 1;
        }
        if kind == Kind::Side && forward.x > 0. {
            cell.x += 1;
        }
        Self { kind, cell }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub key: Key,
    pub mask: u8,
    pub hp: u8,
    /// The builder's team is only available to the host for salvage awards.
    pub team: Option<u8>,
    rooted: bool,
}

impl Piece {
    pub fn geometry(self) -> &'static Geometry {
        self.key.kind.geometry(self.mask)
    }
    fn anchors(self) -> impl Iterator<Item = IVec3> {
        self.geometry().anchors(self.key)
    }
    fn in_bounds(self) -> bool {
        self.anchors().all(|point| {
            point.x.abs() <= 310 && point.z.abs() <= 310 && (0..=112).contains(&point.y)
        })
    }
    fn blocks(self) -> impl Iterator<Item = Block> {
        self.geometry().blocks(self.key, self.mask)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    pub piece: Piece,
    pub sector: usize,
}

#[derive(Default)]
pub struct Timber {
    pieces: Vec<Piece>,
    joints: HashMap<IVec3, Vec<usize>>,
    cooldown: HashMap<i32, u32>,
    blocks: Vec<Block>,
    index: Spatial,
    replica: bool,
    snapshot: OnceLock<Vec<u8>>,
}

impl Timber {
    pub fn pieces(&self) -> &[Piece] {
        &self.pieces
    }

    pub fn get(&self, key: Key) -> Option<&Piece> {
        self.pieces.iter().find(|p| p.key == key)
    }

    pub(super) fn candidates(&self, lo: Vec3, hi: Vec3) -> impl Iterator<Item = &Block> {
        self.index.query(&self.blocks, lo, hi)
    }

    fn link(&mut self, i: usize) {
        let piece = self.pieces[i];
        for point in piece.anchors() {
            self.joints.entry(point).or_default().push(i);
        }
    }

    fn rebuild_joints(&mut self) {
        self.joints.clear();
        for i in 0..self.pieces.len() {
            self.link(i);
        }
    }

    fn rebuild_collision(&mut self) {
        self.blocks.clear();
        self.blocks
            .extend(self.pieces.iter().copied().flat_map(Piece::blocks));
        self.index = Spatial::new(&self.blocks);
    }

    // Traverse all pieces sharing a vertex with grounded wood. Cycles without
    // a path to a root must fall too. Only the original hit earns salvage.
    fn replace(&mut self, key: Key, replacement: Option<Piece>) {
        self.pieces.retain(|p| p.key != key);
        self.pieces.extend(replacement);
        self.rebuild_joints();
        let mut supported = vec![false; self.pieces.len()];
        let mut stack: Vec<_> = self
            .pieces
            .iter()
            .enumerate()
            .filter_map(|(i, p)| p.rooted.then_some(i))
            .collect();
        while let Some(i) = stack.pop() {
            if std::mem::replace(&mut supported[i], true) {
                continue;
            }
            for point in self.pieces[i].anchors() {
                stack.extend(
                    self.joints[&point]
                        .iter()
                        .copied()
                        .filter(|&j| !supported[j]),
                );
            }
        }
        if supported.contains(&false) {
            let mut keep = supported.into_iter();
            self.pieces.retain(|_| keep.next().unwrap());
            self.rebuild_joints();
        }
        self.rebuild_collision();
        self.snapshot.take();
    }

    pub(crate) fn damage(&mut self, key: Key, power: u8) -> Option<u8> {
        let piece = self.pieces.iter_mut().find(|p| p.key == key)?;
        let team = piece.team?;
        self.snapshot.take();
        piece.hp = piece.hp.saturating_sub(power);
        if piece.hp > 0 {
            return None;
        }
        self.replace(key, None);
        Some(team)
    }
}

impl Arena {
    pub fn aim_timber(&self, origin: Vec3, dir: Vec3) -> Option<Selection> {
        let timber = &self.outskirts.as_ref()?.timber;
        let mut best = self
            .ray(origin, origin + dir * REACH, false)
            .map_or(REACH, |hit| origin.distance(hit.point) + 0.14);
        let mut found = None;
        for &piece in timber.pieces() {
            let local = origin - piece.key.location();
            if local.length_squared() > 144. {
                continue;
            }
            for (sector, group) in piece.geometry().sectors.iter().enumerate() {
                for &triangle in group {
                    if let Some(distance) = geometry::distance(local, dir, triangle)
                        && distance < best
                    {
                        best = distance;
                        found = Some(Selection { piece, sector });
                    }
                }
            }
        }
        found
    }

    fn new_piece(&self, p: &Player, action: Action, yaw: f32, dir: Vec3) -> Option<Piece> {
        let turn = ((yaw / FRAC_PI_2).round() as i32).rem_euclid(4) as u8;
        let key = Key::target(p, action, dir, turn);
        let timber = &self.outskirts.as_ref()?.timber;
        if timber.get(key).is_some() || key.conflict().is_some_and(|k| timber.get(k).is_some()) {
            return None;
        }
        let mut point = key.location() + Vec3::Y * HALF;
        if matches!(key.kind, Kind::Wall | Kind::Side) {
            point -= key.kind.axis() * HALF;
        }
        if self
            .ray(p.eye(), point, false)
            .is_some_and(|h| !matches!(h.surface, Surface::Timber(_)))
        {
            return None;
        }
        Some(Piece {
            key,
            mask: if key.kind == Kind::Stairs { turn } else { 15 },
            hp: key.kind.hp(),
            team: Some(p.team),
            rooted: false,
        })
    }

    pub(crate) fn build(
        &mut self,
        players: &[Player],
        p: &Player,
        action: Action,
        yaw: f32,
        pitch: f32,
        tick: u32,
    ) -> bool {
        let Some(level) = &mut self.outskirts else {
            return false;
        };
        if level.timber.replica {
            return false;
        }
        let next = level.timber.cooldown.entry(p.id).or_default();
        if tick < *next {
            return false;
        }
        *next = tick + 1;
        let dir = NORTH.rotate_x(pitch).rotate_y(yaw);
        let edit = action == Action::Edit;
        let mut piece = if edit {
            let Some(Selection { mut piece, sector }) = self.aim_timber(p.eye(), dir) else {
                return false;
            };
            piece.mask = if piece.key.kind == Kind::Stairs {
                sector as u8
            } else {
                piece.mask ^ (1 << sector)
            };
            if piece.mask == 0 && !matches!(piece.key.kind, Kind::Roof | Kind::Stairs) {
                self.outskirts
                    .as_mut()
                    .unwrap()
                    .timber
                    .replace(piece.key, None);
                return true;
            }
            piece.rooted = false;
            piece
        } else if let Some(new) = self.new_piece(p, action, yaw, dir) {
            new
        } else {
            return false;
        };
        if !self
            .outskirts
            .as_ref()
            .unwrap()
            .timber
            .valid(self, &mut piece, players, p, edit)
        {
            return false;
        }
        let timber = &mut self.outskirts.as_mut().unwrap().timber;
        if edit {
            timber.replace(piece.key, Some(piece));
        } else {
            let i = timber.pieces.len();
            timber.pieces.push(piece);
            timber.link(i);
            timber.blocks.extend(piece.blocks());
            timber.index = Spatial::new(&timber.blocks);
            timber.snapshot.take();
        }
        true
    }
}
