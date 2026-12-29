//! Drone approach, placement preview and five-rocket salvo from Maps/supply_art.gd.
use super::{Batches, Instance, Layer, Library, Mesh, PAINT, Scene, rgb, smooth};
use crate::interface::delivery::{DeliveryUi, Screen};
use glam::{Mat4, Quat, Vec3, vec3};
use snowstrike::{
    throws::Kind,
    training::{
        Training,
        mega::{
            Fireworks, Mega, Stage,
            supply::{FUSE, OFFSETS, RADIUS},
        },
    },
};
use std::{
    f32::consts::{FRAC_PI_2, PI, TAU},
    ops::Range,
};

pub(super) struct Models {
    parcel: Range<u32>,
    drone: Range<u32>,
    rotor: Range<u32>,
    launcher: Range<u32>,
    trail: Range<u32>,
}

fn tint(hex: u32) -> [f32; 4] {
    Vec3::from(rgb(hex)).extend(1.).to_array()
}

impl Models {
    pub(super) fn new(library: &mut Library) -> Self {
        Self {
            parcel: library.add(&Mesh::parcel()),
            drone: library.add(&Mesh::drone()),
            rotor: library.add(&Mesh::rotor()),
            launcher: library.add(&Mesh::launcher()),
            trail: library.add(&Mesh::flare()),
        }
    }

    fn parcel(&self, b: &mut Batches, pos: Vec3, drone: Option<Vec3>, time: f32) {
        b.push(
            Layer::World,
            &self.parcel,
            Instance::new(Mat4::from_translation(pos), PAINT, 0.),
        );
        let Some(at) = drone else {
            return;
        };
        b.push(
            Layer::World,
            &self.drone,
            Instance::new(Mat4::from_translation(at), PAINT, 0.),
        );
        for j in 0..4 {
            let axis = vec3(1.43, 0.654, 1.43).rotate_y(j as f32 * FRAC_PI_2);
            let yaw = time * if j % 2 == 1 { 41. } else { -41. };
            let pose = Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), at + axis);
            b.push(Layer::World, &self.rotor, Instance::new(pose, PAINT, 0.));
        }
    }

    pub(super) fn stage(
        &self,
        b: &mut Batches,
        g: &Training,
        mega: &Mega,
        ui: &DeliveryUi,
        cube: &Range<u32>,
    ) {
        let s = &mega.supply;
        let ring = |b: &mut Batches, pos: Vec3, radius: f32, color: u32| {
            for j in 0..24 {
                let yaw = j as f32 * TAU / 24.;
                let at = pos + vec3(radius, 0.08, 0.).rotate_y(yaw);
                let pose = Mat4::from_scale_rotation_translation(
                    vec3(0.13, 0.12, radius * 0.21),
                    Quat::from_rotation_y(yaw),
                    at,
                );
                b.push(Layer::Effect, cube, Instance::unlit(pose, tint(color)));
            }
        };
        for package in &s.orders {
            match package.stage {
                Stage::Flight | Stage::Box => {
                    let mut at = package.position;
                    let mut left = (package.time - g.time) as f32;
                    if package.stage == Stage::Flight {
                        let Some(p) = g.players.iter().find(|p| p.id == package.owner) else {
                            continue;
                        };
                        at = p.position;
                        left = left.max(0.);
                    }
                    let high = at.with_y(48_f32.max(at.y + 12.));
                    let origin =
                        package
                            .origin
                            .rotate_y(if package.id % 2 == 1 { FRAC_PI_2 } else { 0. });
                    let duration = package.duration as f32;
                    let pos = origin
                        .lerp(high, smooth(0., duration - 3., duration - left))
                        .lerp(at, smooth(0., 3., 3. - left));
                    let drone = (left > -3.)
                        .then(|| pos.lerp(high, smooth(0., 3., -left)) + Vec3::Y * 1.85);
                    self.parcel(b, pos, drone, g.time as f32);
                }
                Stage::Ready => {
                    let pose = Mat4::from_translation(package.position);
                    b.push(Layer::World, &self.launcher, Instance::new(pose, PAINT, 0.));
                }
                Stage::Bag if ui.placing && package.owner == g.players[0].id => {
                    if let Some(pos) = s.site(&g.arena, &g.players[0], g.players[0].yaw) {
                        ring(b, pos, 1., 0x4cfaff);
                    }
                }
                _ => {}
            }
        }
        for shot in &s.shots {
            ring(b, shot.aim, RADIUS, 0xec473d);
            let t = ((g.time - shot.time) / FUSE).clamp(0., 1.) as f32;
            for offset in OFFSETS {
                let spread = offset * (0.14 + (t * PI).sin() * 1.25);
                let delta = shot.aim + offset * 0.86 - shot.start;
                let pos =
                    shot.start + spread + delta * smooth(0., 1., t) + Vec3::Y * 220. * t * (1. - t);
                let speed = delta * 6. * t * (1. - t) + Vec3::Y * 220. * (1. - 2. * t);
                let rot = speed
                    .try_normalize()
                    .map_or(Quat::IDENTITY, |dir| Quat::from_rotation_arc(Vec3::Y, dir));
                let pose = Mat4::from_rotation_translation(rot, pos);
                b.push(Layer::World, &self.trail, Instance::new(pose, PAINT, 0.));
            }
        }
        if g.settings.fx {
            for fx in &mega.fireworks {
                fireworks(b, fx, cube);
            }
        }
    }
}

impl Scene {
    pub(super) fn tablet(&mut self, ui: &DeliveryUi, time: f32) {
        if ui.screen != Screen::Tablet {
            return;
        }
        // Orthographic portrait centred at 1.03 m. A 528×640 crop is shown twice per model.
        let focus = Vec3::Y * 1.03;
        let camera = Mat4::from_scale(Vec3::splat(2. / 3.12))
            * Mat4::from_rotation_x((2.32_f32 / 5.).atan())
            * Mat4::from_translation(-focus);
        for (i, yaw) in ui.angles(time).into_iter().enumerate() {
            let (mesh, base) = if i == 0 {
                (&self.supply.launcher, Mat4::IDENTITY)
            } else {
                (
                    &self.orbs[Kind::Healing as usize],
                    super::uniform_scale(focus, 9.),
                )
            };
            let pose = camera * base * Mat4::from_rotation_y(yaw);
            self.batches
                .push(Layer::Tablet(i), mesh, Instance::new(pose, PAINT, 3.));
        }
    }
}

fn fireworks(b: &mut Batches, fx: &Fireworks, cube: &Range<u32>) {
    // Generate the same directions on every frame, independently of bot RNG.
    let mut seed = 9832_u32;
    let mut rand = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as f32 / u32::MAX as f32
    };
    for side in [-1_f32, 0., 1.] {
        let color = tint(if side == 0. {
            0xffcc55
        } else {
            [0xff544c, 0x49e6ff][fx.team as usize]
        });
        let apex = fx.center + vec3(side * 2.7, 7. - side.abs() * 2., side);
        for i in 0..24 {
            let emit = 0.64 * 0.95 * i as f32 / 24.;
            let age = fx.age - emit;
            let v = Vec3::Y.rotate_x(rand() * 0.20944).rotate_y(TAU * rand()) * 1.8 * rand();
            if (0.0..0.64).contains(&age) {
                let t = 1. - (1. - (emit / 0.52).min(1.)).powi(2);
                let pos = fx.center.lerp(apex, t) + v * age - Vec3::Y * 2. * age * age;
                b.push(
                    Layer::Effect,
                    cube,
                    Instance::unlit(super::uniform_scale(pos, 0.105), color),
                );
            }
        }
        let age = fx.age - 0.52;
        for _ in 0..76 {
            let y = rand() * 2. - 1.;
            let radial = Vec3::Z.rotate_y(TAU * rand());
            let dir = Vec3::Y * y + radial * (1. - y * y).sqrt();
            let speed = 4. + rand() * 3.;
            if age >= 0. {
                let pos = apex + dir * speed * age - Vec3::Y * 4. * age * age;
                let pose = Mat4::from_scale_rotation_translation(
                    vec3(0.1, 0.18, 0.1),
                    Quat::from_rotation_arc(Vec3::Y, dir),
                    pos,
                );
                b.push(Layer::Effect, cube, Instance::unlit(pose, color));
            }
        }
    }
}
