use super::{Arena, Block, Outskirts, Shape, Surface};
use crate::{
    arena::{Part, town::Placement},
    movement::transit::{Cable, Pad},
};
use Part::*;
use glam::{Mat3, Vec2, Vec3, Vec3Swizzles, vec2, vec3};
use std::{collections::HashMap, f32::consts::FRAC_PI_2};

#[derive(Clone, Copy)]
struct Rect {
    lo: Vec2,
    hi: Vec2,
}

impl Rect {
    fn new(center: Vec3, size: Vec2) -> Self {
        Self {
            lo: center.xz() - size * 0.5,
            hi: center.xz() + size * 0.5,
        }
    }
    fn overlaps(self, other: Self) -> bool {
        self.lo.cmplt(other.hi).all() && self.hi.cmpgt(other.lo).all()
    }
    fn cells(self) -> impl Iterator<Item = (i32, i32)> {
        let first = (self.lo / 12.).floor().as_ivec2();
        let last = (self.hi / 12.).floor().as_ivec2();
        (first.x..=last.x).flat_map(move |x| (first.y..=last.y).map(move |y| (x, y)))
    }
}

#[derive(Default)]
struct Footprints(HashMap<(i32, i32), Vec<Rect>>);

impl Footprints {
    fn occupy(&mut self, area: Rect) {
        for cell in area.cells() {
            self.0.entry(cell).or_default().push(area);
        }
    }

    fn arrange(&mut self, rect: Rect) -> Option<Vec3> {
        for (x, z) in [
            (0., 0.),
            (3., 0.),
            (-3., 0.),
            (0., 3.),
            (0., -3.),
            (5., 5.),
            (-5., -5.),
            (5., -5.),
            (-5., 5.),
        ] {
            let offset = vec2(x, z);
            let area = Rect {
                lo: rect.lo + offset - Vec2::splat(0.36),
                hi: rect.hi + offset + Vec2::splat(0.36),
            };
            if area.lo.min_element() < -209. || area.hi.max_element() > 209. {
                continue;
            }
            if area.cells().any(|key| {
                self.0
                    .get(&key)
                    .is_some_and(|others| others.iter().any(|&other| area.overlaps(other)))
            }) {
                continue;
            }
            self.occupy(area);
            return Some(vec3(x, 0., z));
        }
        None
    }
}

pub(super) struct Item {
    part: Part,
    pub pose: Placement,
    pub fixed: bool,
    pub ground_light: bool,
    pub fence: bool,
    loose: Option<Rect>,
}

pub(super) struct Builder<'a> {
    map: &'a mut Arena,
    items: Vec<Item>,
    yaw: f32,
    occupied: Footprints,
}

impl<'a> Builder<'a> {
    pub fn new(map: &'a mut Arena) -> Self {
        Self {
            map,
            items: Vec::new(),
            yaw: 0.,
            occupied: Footprints::default(),
        }
    }

    pub fn build(mut self) {
        self.occupied
            .occupy(Rect::new(Vec3::ZERO, Vec2::splat(14.)));
        for i in 0..4 {
            self.yaw = i as f32 * FRAC_PI_2;
            let size = if i % 2 == 0 {
                vec2(52., 12.)
            } else {
                vec2(12., 52.)
            };
            self.occupied
                .occupy(Rect::new(vec3(0., 0., 194.).rotate_y(self.yaw), size));
            self.quarter(i);
        }
        self.yaw = 0.;
        self.solid(vec3(0., 9., 0.), vec3(2.24, 18., 2.24));
        for j in 0..4 {
            let yaw = j as f32 * FRAC_PI_2;
            self.prop(Cover1, vec3(0., 0., 5.).rotate_y(yaw), yaw).fixed = true;
            self.prop(Drums, vec3(3., 0., 3.).rotate_y(yaw), 0.).fixed = true;
        }
        self.arrange();
    }

    pub fn prop(&mut self, part: Part, at: Vec3, angle: f32) -> &mut Item {
        let pose = Placement {
            at: at.rotate_y(self.yaw),
            angles: Vec3::Y * (self.yaw + angle),
            scale: Vec3::ONE,
        };
        self.items.push(Item {
            part,
            pose,
            fixed: false,
            ground_light: false,
            fence: false,
            loose: None,
        });
        self.items.last_mut().unwrap()
    }

    pub fn ground(&mut self, part: Part, x: f32, z: f32) -> &mut Item {
        self.prop(part, vec3(x, 0., z), 0.)
    }

    pub fn turn(&mut self, part: Part, x: f32, z: f32, yaw: f32) -> &mut Item {
        self.prop(part, vec3(x, 0., z), yaw)
    }

    pub fn solid(&mut self, at: Vec3, size: Vec3) {
        let at = at.rotate_y(self.yaw);
        self.occupied.occupy(Rect::new(at, Vec2::splat(4.)));
        self.map.blocks.push(Block {
            shape: Shape::Wall(self.yaw),
            ..Block::solid(at, size, Surface::Snow)
        });
    }

    pub fn flats(&mut self, x: f32, z: f32) {
        self.ground(Flats, x, z);
        self.map.blocks.push(Block {
            shape: Shape::Wall(self.yaw),
            ..Block::solid(
                vec3(x, 8.605, z).rotate_y(self.yaw),
                vec3(32., 17.21, 12.),
                Surface::Snow,
            )
        });
    }

    pub fn pad(&mut self, at: Vec3, target: Vec3) {
        let start = at + Vec3::Y * 0.04;
        let delta = target - at;
        self.prop(Boost, start, (-delta.x).atan2(-delta.z));
        self.map.transit.pads.push(Pad {
            section: 0,
            origin: start.rotate_y(self.yaw),
            landing: Some(target.rotate_y(self.yaw)),
        });
    }

    pub fn trampoline(&mut self, at: Vec3) {
        self.map.transit.pads.push(Pad {
            section: 0,
            origin: at.rotate_y(self.yaw) + Vec3::Y * 0.04,
            landing: None,
        });
    }

    pub fn zip(&mut self, a: Vec3, b: Vec3, speed: f32) {
        self.prop(Anchor, a, 0.);
        self.prop(Anchor, b, 0.);
        let delta = b - a;
        let wire = self.prop(Part::Cable, a + Vec3::Y * 4.45, delta.x.atan2(delta.z));
        wire.pose.angles.x = -delta.y.atan2(delta.xz().length());
        wire.pose.scale.z = delta.length();
        let ends = [a.rotate_y(self.yaw), b.rotate_y(self.yaw)];
        self.map.transit.lines.push(Cable {
            section: 0,
            ends,
            wire: ends.map(|at| at + Vec3::Y * 4.45),
            speed,
        });
    }

    fn arrange(mut self) {
        for h in Outskirts::hills().iter().filter(|h| !h.distant) {
            self.occupied.occupy(Rect::new(h.center, h.size.xz()));
        }
        for pad in &self.map.transit.pads {
            self.occupied.occupy(Rect::new(pad.origin, Vec2::splat(6.)));
            if let Some(landing) = pad.landing {
                self.occupied.occupy(Rect::new(landing, Vec2::splat(4.)));
            }
        }
        let playable = Rect::new(Vec3::ZERO, Vec2::splat(super::HALF * 2.));
        // Resolve loose scenery only after all four quarters share a single
        // footprint. Transit meshes are children of their route, not the town.
        for item in &mut self.items {
            if matches!(item.part, Part::Cable | Anchor | Boost) {
                continue;
            }
            let (min, size) = item.part.bounds().expect("checked town mesh");
            let transform = item.pose.matrix();
            let center = transform.transform_point3(min + size * 0.5);
            let area = Rect::new(center, (Mat3::from_mat4(transform).abs() * size).xz());
            if !area.overlaps(playable) {
                continue;
            }
            if !item.fixed
                && item.pose.at.y == 0.
                && matches!(
                    item.part,
                    Birch
                        | Fir
                        | Spruce
                        | Lamp
                        | Stock
                        | Drums
                        | Seat
                        | Tyres
                        | Snowbank
                        | Snowman
                        | Cover1
                        | Pennant
                )
            {
                item.loose = Some(area);
            } else {
                self.occupied.occupy(area);
            }
        }
        for mut item in self.items {
            if let Some(rect) = item.loose {
                let Some(offset) = self.occupied.arrange(rect) else {
                    continue;
                };
                item.pose.at += offset;
            }
            let start = self.map.blocks.len();
            self.map.place(item.part, item.pose, None);
            if item.fence {
                // The continuous wall handles collision along the outer border.
                self.map.blocks.truncate(start);
            }
            if matches!(item.part, Flats | Boiler | School | Tower) {
                self.map.pieces.last_mut().unwrap().distance = 350.;
            }
            if item.ground_light {
                self.map.lights.last_mut().unwrap().ground = true;
            }
        }
    }
}
