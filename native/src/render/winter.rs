//! Read the supplied Winter GLB directly. Keep the third-person skeleton and
//! the wrist-local view rig on one set of source vertices and bind poses.
use super::mesh::Mesh;
use anyhow::{Context, Result, ensure};
use glam::{Mat4, Quat, Vec3, vec3};
use gltf::animation::util::ReadOutputs;
use snowstrike::{
    player::Player,
    view::actor::{Action, Actor, Playback},
    view::{ELBOW_Z, Hands, UPPER_ARM, fore_end, rotation, smooth, wide},
    weapons::{Firearm, Gun},
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const LAYERS: [&str; 6] = ["Boots", "Hat", "Jacket", "Mittens", "Pants", "PlayerHead"];
const FINGERS: [&str; 6] = [
    "Forearm.R",
    "Hand.R",
    "Fingers.R",
    "FingersTip.R",
    "Thumb.R",
    "ThumbTip.R",
];
const WRIST: u8 = 40;
const ELBOW: u8 = 46;
const ICON: u8 = 47;

pub type Bones = [[[f32; 4]; 4]; 64];

#[derive(Clone, Copy, Debug)]
struct Transform {
    scale: Vec3,
    rotation: Quat,
    offset: Vec3,
}

impl Transform {
    fn matrix(self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.offset)
    }
}

enum Keys {
    Offset(Vec<Vec3>),
    Scale(Vec<Vec3>),
    Rotation(Vec<Quat>),
}

struct Track {
    joint: usize,
    times: Vec<f32>,
    keys: Keys,
    step: bool,
}

struct Clip {
    duration: f32,
    tracks: Vec<Track>,
}

impl Clip {
    fn read(animation: gltf::Animation<'_>, data: &[u8], nodes: &[usize]) -> Result<Self> {
        let mut tracks = Vec::new();
        let mut duration = 0_f32;
        for channel in animation.channels() {
            let Some(joint) = nodes
                .iter()
                .position(|&n| n == channel.target().node().index())
            else {
                continue;
            };
            let reader = channel.reader(|_| Some(data));
            let times: Vec<_> = reader.read_inputs().context("missing key times")?.collect();
            duration = duration.max(*times.last().context("empty animation track")?);
            let keys = match reader.read_outputs().context("missing keys")? {
                ReadOutputs::Translations(data) => {
                    Keys::Offset(data.map(Vec3::from_array).collect())
                }
                ReadOutputs::Scales(data) => Keys::Scale(data.map(Vec3::from_array).collect()),
                ReadOutputs::Rotations(data) => Keys::Rotation(
                    data.into_f32()
                        .map(|q| Quat::from_array(q).normalize())
                        .collect(),
                ),
                ReadOutputs::MorphTargetWeights(_) => continue,
            };
            let step = channel.sampler().interpolation() == gltf::animation::Interpolation::Step;
            tracks.push(Track {
                joint,
                times,
                keys,
                step,
            });
        }
        ensure!(duration > 0., "empty animation clip");
        Ok(Self { duration, tracks })
    }

    fn sample(&self, local: &mut [Transform], playback: Playback) {
        let t = match playback.action {
            Action::Jump | Action::Fall | Action::Land => playback.time.min(self.duration),
            _ => playback.time.rem_euclid(self.duration),
        };
        for track in &self.tracks {
            let i = track
                .times
                .partition_point(|&key| key <= t)
                .saturating_sub(1);
            let j = (i + 1).min(track.times.len() - 1);
            let amount = if track.step || i == j {
                0.
            } else {
                (t - track.times[i]) / (track.times[j] - track.times[i])
            };
            let tr = &mut local[track.joint];
            match &track.keys {
                Keys::Offset(k) => tr.offset = k[i].lerp(k[j], amount),
                Keys::Scale(k) => tr.scale = k[i].lerp(k[j], amount),
                Keys::Rotation(k) => tr.rotation = k[i].slerp(k[j], amount),
            }
        }
    }
}

pub struct Rig {
    rest: Vec<Transform>,
    parents: Vec<Option<usize>>,
    inverse_bind: Vec<Mat4>,
    clips: [Clip; 8],
    pub pivots: [Vec3; 6],
    arms: [Arm; 2],
    chest: usize,
}

#[derive(Clone, Copy)]
struct Arm {
    clavicle: usize,
    shoulder: usize,
    forearm: usize,
    hand: usize,
    side: f32,
}

pub struct Winter {
    pub rig: Rig,
    pub parts: Vec<Mesh>,
    pub left: [Mesh; 2],
    pub right: [Mesh; 2],
    pub icon: Mesh,
}

fn wrist_position(p: Vec3, side: f32) -> Vec3 {
    let v = p - vec3(side * 1.89, 2.92, 0.17);
    vec3(-side * v.y, v.z, -side * v.x) * 0.38 - Vec3::Z * 0.029
}

fn arm(source: &Mesh, side: f32, jacket: bool, joints: &[usize; 6]) -> Mesh {
    let mut mesh = Mesh::default();
    let mut remap = vec![None; source.vertices.len()];
    for tri in source.indices.as_chunks::<3>().0 {
        if tri
            .iter()
            .any(|&i| source.vertices[i as usize].position[0] * side < 0.87)
        {
            continue;
        }
        for &i in tri {
            let index = *remap[i as usize].get_or_insert_with(|| {
                let mut v = source.vertices[i as usize];
                let mut pos = wrist_position(Vec3::from(v.position), side);
                let [x, y, z] = v.normal;
                v.normal = [-side * y, z, -side * x];
                if jacket && side < 0. {
                    let z = pos.z;
                    if z > 0.245 {
                        pos.z = ELBOW_Z + UPPER_ARM * (z - 0.245) / (0.3548 - 0.245);
                    } else if z > 0.141 {
                        pos.z = 0.141 + (ELBOW_Z - 0.141) * (z - 0.141) / (0.245 - 0.141);
                    }
                    let w = smooth(0.183, 0.309, z);
                    v.weights = [1. - w, w, 0., 0.];
                    v.joints = [0, ELBOW, 0, 0];
                } else {
                    if jacket {
                        pos.z += (pos.z - 0.141).max(0.) * 3.1;
                    } else {
                        v.uv[0] = 0.103 + 0.016 * (TAU * v.uv[0]).cos();
                    }
                    if side < 0. {
                        v.joints = v.joints.map(|id| {
                            WRIST + joints.iter().position(|&j| j == id as usize).unwrap_or(0) as u8
                        });
                    } else {
                        v.joints = [0; 4];
                        v.weights = [1., 0., 0., 0.];
                    }
                }
                v.position = pos.to_array();
                mesh.vertices.push(v);
                mesh.vertices.len() as u32 - 1
            });
            mesh.indices.push(index);
        }
    }
    mesh
}

impl Winter {
    pub fn load() -> Result<Self> {
        let doc = gltf::Gltf::from_slice(include_bytes!("../../../Assets/models/winter.glb"))?;
        let data = doc.blob.as_deref().context("Winter buffer")?;
        let skin = doc.skins().next().context("Winter skin")?;
        let names: Vec<_> = skin
            .joints()
            .map(|j| j.name().unwrap_or_default())
            .collect();
        let nodes: Vec<_> = skin.joints().map(|j| j.index()).collect();
        ensure!(
            nodes.len() < WRIST as usize,
            "unexpected Winter joint count"
        );
        let joint = |name: &str| {
            names
                .iter()
                .position(|&n| n == name)
                .with_context(|| format!("missing Winter joint {name}"))
        };
        let mut parents = vec![None; nodes.len()];
        let mut rest = Vec::new();
        for (i, node) in skin.joints().enumerate() {
            for child in node.children() {
                if let Some(j) = nodes.iter().position(|&n| n == child.index()) {
                    ensure!(i < j, "Winter joint order changed");
                    parents[j] = Some(i);
                }
            }
            let (t, r, s) = node.transform().decomposed();
            rest.push(Transform {
                scale: Vec3::from(s),
                offset: Vec3::from(t),
                rotation: Quat::from_array(r).normalize(),
            });
        }
        let inverse_bind: Vec<_> = skin
            .reader(|_| Some(data))
            .read_inverse_bind_matrices()
            .context("Winter inverse bind")?
            .map(|m| Mat4::from_cols_array_2d(&m))
            .collect();
        ensure!(inverse_bind.len() == nodes.len(), "Winter bind count");
        let mut joints = [0; 6];
        for (slot, name) in joints.iter_mut().zip(FINGERS) {
            *slot = joint(name)?;
        }
        let pivots =
            joints.map(|j| wrist_position(inverse_bind[j].inverse().w_axis.truncate(), -1.));
        let clip = |name: &str| {
            let animation = doc
                .animations()
                .find(|a| a.name() == Some(name))
                .with_context(|| format!("missing Winter clip {name}"))?;
            Clip::read(animation, data, &nodes)
        };
        let arm_joints = |suffix: &str, side| -> Result<Arm> {
            Ok(Arm {
                clavicle: joint(&format!("Clavicle.{suffix}"))?,
                shoulder: joint(&format!("UpperArm.{suffix}"))?,
                forearm: joint(&format!("Forearm.{suffix}"))?,
                hand: joint(&format!("Hand.{suffix}"))?,
                side,
            })
        };
        let rig = Rig {
            clips: [
                clip("Idle")?,
                clip("StrafeLeft")?,
                clip("StrafeRight")?,
                clip("Run")?,
                clip("Walk")?,
                clip("Jump_InPlace")?,
                clip("Fall")?,
                clip("Land")?,
            ],
            pivots,
            arms: [arm_joints("L", 1.)?, arm_joints("R", -1.)?],
            chest: joint("Chest")?,
            rest,
            parents,
            inverse_bind,
        };
        let mut parts = Vec::new();
        for layer in LAYERS {
            let model = doc
                .nodes()
                .find(|n| n.name() == Some(layer))
                .and_then(|n| n.mesh())
                .context("Winter part")?;
            parts.push(Mesh::primitive(
                model.primitives().next().context("Winter primitive")?,
                data,
            )?);
        }
        let make_arm = |side| {
            [
                arm(&parts[2], side, true, &joints),
                arm(&parts[3], side, false, &joints),
            ]
        };
        let left = make_arm(1.);
        let right = make_arm(-1.);
        let mut icon = right[1].clone();
        for v in &mut icon.vertices {
            v.joints = v.joints.map(|j| j - WRIST + ICON);
        }
        for part in &mut parts {
            for v in &mut part.vertices {
                v.joints = v.joints.map(|j| j + 1);
            }
        }
        Ok(Self {
            rig,
            parts,
            left,
            right,
            icon,
        })
    }
}

impl Rig {
    fn grip(&self, bones: &mut Bones, base: u8, s: f32, wind: f32, fist: bool) {
        let y = Quat::from_rotation_y;
        let x = Quat::from_rotation_x;
        let z = Quat::from_rotation_z;
        let rot = if fist {
            [
                Quat::IDENTITY,
                Quat::IDENTITY,
                y(0.66),
                y(1.56),
                x(-0.42) * z(1.16),
                z(0.68),
            ]
        } else {
            [
                Quat::IDENTITY,
                y(0.068 * s * (1. - smooth(0., 0.76, wind))),
                y(0.22 * s),
                y(1.32 * s),
                x(-0.365 * s) * z(1.18 * s) * x(-0.04 * s),
                z(0.58 * s),
            ]
        };
        let scale = if fist {
            [
                Vec3::ONE,
                vec3(1.09, 1.05, 1.16),
                vec3(0.92, 1., 1.16),
                vec3(0.88, 1., 1.3),
                vec3(1., 1.12, 1.),
                Vec3::ONE,
            ]
        } else {
            [
                Vec3::ONE,
                vec3(1. - 0.12 * s, 1., 1.),
                vec3(1. - 0.16 * s, 1., 1. + 0.82 * s),
                vec3(1. - 0.4 * s, 1., 1. + 1.25 * s),
                vec3(1., 1. + 0.61 * s, 1.),
                Vec3::ONE,
            ]
        };
        let mut pose = [Mat4::IDENTITY; 6];
        for (i, parent) in [0, 0, 1, 2, 1, 4].into_iter().enumerate() {
            let at = self.pivots[i];
            pose[i] = pose[parent]
                * Mat4::from_scale_rotation_translation(scale[i], rot[i], at)
                * Mat4::from_translation(-at);
            bones[base as usize + i] = pose[i].to_cols_array_2d();
        }
    }

    pub fn hands(&self, bones: &mut Bones, hands: &Hands, icicle: bool) {
        self.grip(bones, WRIST, hands.squeeze, hands.wind, icicle);
        self.grip(bones, ICON, 1., 0., false);
        bones[ELBOW as usize] = hands.upper.to_cols_array_2d();
    }

    // Winter's joints are in tree order. A turn at the shoulder moves all
    // of its descendants, leaving the other arm and the locomotion clip intact.
    fn adjust(&self, global: &mut [Mat4], index: usize, change: Mat4) {
        global[index] = change * global[index];
        for i in index + 1..global.len() {
            if self.parents[i].is_none_or(|parent| parent < index) {
                break;
            }
            global[i] = change * global[i];
        }
    }

    fn aim_bone(&self, global: &mut [Mat4], index: usize, direction: Vec3) {
        if direction.length_squared() < 1e-10 {
            return;
        }
        let frame = global[index];
        let at = frame.w_axis.truncate();
        let q = Quat::from_rotation_arc(frame.y_axis.truncate().normalize(), direction.normalize());
        self.adjust(
            global,
            index,
            Mat4::from_rotation_translation(q, at - q * at),
        );
    }

    fn reach(&self, global: &mut [Mat4], arm: Arm, goal: Vec3) {
        let shoulder = global[arm.shoulder].w_axis.truncate();
        let dir = (goal - shoulder).normalize_or_zero();
        let pole = vec3(arm.side, -1.7, -0.3);
        let out = (pole - dir * dir.dot(pole)).normalize_or_zero();
        let distance = (goal - shoulder).length().min(1.11);
        let along = (distance * distance + 0.42 * 0.42 - 0.71 * 0.71) / (2. * distance).max(0.1);
        let elbow = dir * along + out * (0.42 * 0.42 - along * along).max(0.001).sqrt();
        self.aim_bone(global, arm.shoulder, elbow);
        for i in [arm.forearm, arm.hand] {
            self.aim_bone(global, i, goal - global[i].w_axis.truncate());
        }
    }

    fn gun_pose(
        &self,
        global: &mut [Mat4],
        p: &Player,
        actor: &Actor,
        gun: Firearm,
        rig: Mat4,
    ) -> Mat4 {
        let [left, right] = self.arms;
        self.aim_bone(global, left.clavicle, vec3(0.48, -0.04, 0.36));
        self.aim_bone(global, right.clavicle, vec3(-0.56, -0.04, 0.18));
        let compact = matches!(gun, Firearm::Gun(Gun::Frost | Gun::Flurry | Gun::Guided));
        let tilt = (p.pitch - actor.reload * 0.24 + actor.recoil * 0.09).clamp(-0.85, 0.85);
        let aim = rotation(tilt, 0.16, -0.05 - 0.42 * actor.reload);
        let chest = rig.transform_point3(global[self.chest].w_axis.truncate());
        let receiver = chest
            + vec3(
                0.046,
                0.113 + 0.102 * tilt.sin() - 0.025 * actor.reload,
                (if compact { -0.346 } else { -0.38 })
                    + 0.018 * actor.recoil
                    + tilt.sin() * if tilt < 0. { 0.078 } else { 0.051 },
            );
        let mut item = Mat4::from_scale_rotation_translation(
            Vec3::splat(if compact { 0.71 } else { 0.60 }),
            aim,
            receiver,
        );
        let grip = vec3(
            if wide(gun) { -0.149 } else { -0.112 },
            if wide(gun) { -0.158 } else { -0.125 },
            -fore_end(gun) * 0.44,
        )
        .lerp(vec3(-0.088, -0.195, 0.021), actor.reload);
        let shoulder = rig.transform_point3(global[left.shoulder].w_axis.truncate());
        let delta = item.transform_point3(grip) - shoulder;
        item.w_axis += (delta.clamp_length_max(1.11 * 0.322) - delta).extend(0.);
        let anchors = rig.inverse() * item;
        self.reach(
            global,
            right,
            anchors.transform_point3(vec3(0.068, -0.16, 0.135)),
        );
        self.reach(global, left, anchors.transform_point3(grip));
        item
    }

    pub fn actor(&self, bones: &mut Bones, p: &Player, actor: &Actor) -> (Mat4, Mat4) {
        let mut local = self.rest.clone();
        let clip = |state: Playback, pose: &mut [Transform]| {
            self.clips[state.action as usize].sample(pose, state)
        };
        clip(actor.current, &mut local);
        if actor.current.time < 0.105 && actor.current.action != actor.previous.action {
            let weight = actor.current.time / 0.105;
            let mut last = self.rest.clone();
            clip(actor.previous, &mut last);
            for (now, old) in local.iter_mut().zip(last) {
                now.offset = old.offset.lerp(now.offset, weight);
                now.rotation = old.rotation.slerp(now.rotation, weight);
                now.scale = old.scale.lerp(now.scale, weight);
            }
        }
        let mut global = vec![Mat4::IDENTITY; local.len()];
        for (i, transform) in local.iter().enumerate() {
            global[i] = self.parents[i].map_or(Mat4::IDENTITY, |parent| global[parent])
                * transform.matrix();
        }
        let world = Mat4::from_rotation_translation(Quat::from_rotation_y(p.yaw), p.position);
        let rig = Mat4::from_scale_rotation_translation(
            Vec3::splat(0.322),
            Quat::from_rotation_y(PI),
            Vec3::Y * 0.003,
        );
        let item = if let Some(gun) = p.guns.firearm() {
            self.gun_pose(&mut global, p, actor, gun, rig)
        } else {
            let arm = self.arms[1];
            let goal = if actor.portrait {
                vec3(-1.32, 2.77, 1.03)
            } else {
                global[self.chest].w_axis.truncate() + vec3(-0.77, -0.32 + p.pitch * 0.23, 0.84)
            };
            self.reach(&mut global, arm, goal);
            let hand = global[arm.hand];
            let ready = Mat4::from_rotation_translation(
                Quat::from_rotation_x(FRAC_PI_2 + 0.09),
                hand.w_axis.truncate(),
            );
            self.adjust(&mut global, arm.hand, ready * hand.inverse());
            let ball = rig.transform_point3(ready.transform_point3(vec3(0., 0.27, -0.427)));
            Mat4::from_scale_rotation_translation(Vec3::splat(1.08), Quat::IDENTITY, ball)
        };
        for (i, m) in global.iter().enumerate() {
            bones[i + 1] = (*m * self.inverse_bind[i]).to_cols_array_2d();
        }
        (world * rig, world * item)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_bot_guns_have_finite_grips_and_distinct_reload_poses() {
        let winter = Winter::load().unwrap();
        let mut p = Player::new(-1, 1, Vec3::ZERO, FRAC_PI_2);
        let mut bones = [Mat4::IDENTITY.to_cols_array_2d(); 64];
        for gun in Gun::ALL {
            let mut actor = Actor::default();
            p.guns = snowstrike::weapons::Arsenal::from_guns([gun]);
            p.guns.slot = gun.slot();
            p.guns.refill = 0.;
            p.hand.shots = 0;
            actor.advance(&p, false, 0.1);
            let (_, rest) = winter.rig.actor(&mut bones, &p, &actor);
            p.hand.shots += 1;
            actor.advance(&p, false, 0.01);
            assert_eq!(actor.recoil, 1.);
            p.guns.refill = 1.;
            actor.advance(&p, false, 0.3);
            let (_, reload) = winter.rig.actor(&mut bones, &p, &actor);
            assert_eq!(actor.recoil, 0.);
            assert!(actor.reload > 0.95);
            assert!(rest.is_finite() && reload.is_finite());
            assert!(bones.iter().flatten().flatten().all(|v| v.is_finite()));
            assert!(reload.w_axis.distance(rest.w_axis) > 0.02);
        }
    }

    #[test]
    fn winter_weights_pivots_and_animation() {
        let winter = Winter::load().unwrap();
        assert_eq!(winter.rig.rest.len(), 39);
        assert!(winter.rig.pivots[1].distance(vec3(-0.00076, -0.02128, 0.07094)) < 0.00001);
        for mesh in winter.left.iter().chain(&winter.right).chain(&winter.parts) {
            assert!(!mesh.indices.is_empty());
            for v in &mesh.vertices {
                assert!(v.joints.iter().all(|&id| id < 64));
                assert!((v.weights.iter().sum::<f32>() - 1.).abs() < 0.001);
            }
        }
        let mut p = Player::new(2, 1, Vec3::ZERO, FRAC_PI_2);
        let mut bones = [Mat4::IDENTITY.to_cols_array_2d(); 64];
        for speed in [0., 5., -5.] {
            p.velocity.z = speed;
            let mut actor = Actor::default();
            for _ in 0..60 {
                actor.advance(&p, false, 1. / 60.);
                let (_, held) = winter.rig.actor(&mut bones, &p, &actor);
                assert!(held.is_finite() && held.w_axis.y > 0. && held.w_axis.y < 2.);
            }
        }
    }
}
