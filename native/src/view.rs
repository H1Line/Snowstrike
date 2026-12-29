//! Camera and throw animation in the original 1152 × 648 viewport.
pub mod actor;
use crate::{
    movement::Motion,
    player::{Player, WIND_MIN},
    throws::Guide,
    weapons::{Firearm, Gun, Slot},
};
use glam::{EulerRot, Mat3, Mat4, Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

pub const VIEW: Vec2 = vec2(1152., 648.);
pub const CENTER: Vec2 = vec2(576., 324.);
pub const ZOOMS: [f32; 3] = [2., 4., 6.];
pub const GRIP_TWIST: f32 = -0.84035;
pub const CUFF: Vec3 = vec3(0., -0.022, 0.122);
pub const FOREARM: f32 = 0.424;
pub const UPPER_ARM: f32 = 0.50;
pub const ELBOW_Z: f32 = CUFF.z + FOREARM;
const SHOULDER: Vec3 = vec3(0.385, -0.38, -0.045);
const PALM_CENTER: Vec3 = vec3(-0.1425, -0.022, -0.097);

// Shared by the first-person mittens and the Winter character rig.
pub fn fore_end(item: Firearm) -> f32 {
    let Firearm::Gun(gun) = item else {
        return 0.214;
    };
    [
        0.112, 0.206, 0.162, 0.183, 0.254, 0.212, 0.159, 0., 0.273, 0.115,
    ][gun as usize]
}

pub fn wide(item: Firearm) -> bool {
    matches!(
        item,
        Firearm::Rocket | Firearm::Gun(Gun::Avalanche | Gun::Snowstorm | Gun::Lobber)
    )
}

pub fn smooth(a: f32, b: f32, t: f32) -> f32 {
    let v = ((t - a) / (b - a)).clamp(0., 1.);
    v * v * (3. - 2. * v)
}

fn blend(a: f32, b: f32, speed: f32, dt: f32) -> f32 {
    a + (b - a) * (1. - (-dt * speed).exp())
}

pub fn rotation(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::YXZ, y, x, z)
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub eye: Vec3,
    pub orientation: Quat,
    pub fov: f32,
}

impl Camera {
    pub fn projection(self) -> Mat4 {
        Mat4::perspective_rh(self.fov.to_radians(), VIEW.x / VIEW.y, 0.04, 4000.)
            * Mat4::from_rotation_translation(self.orientation, self.eye).inverse()
    }

    /// Project without clipping the sides. Edge markers need to know which
    /// edge was crossed even when the target is outside the viewport.
    pub fn project(self, point: Vec3, near: f32) -> Option<Vec2> {
        let v = self.orientation.inverse() * (point - self.eye);
        if v.z >= -near {
            return None;
        }
        let pixels = CENTER.y / ((self.fov.to_radians() * 0.5).tan() * -v.z);
        Some(CENTER + vec2(v.x, -v.y) * pixels)
    }

    pub fn screen(self, point: Vec3) -> Option<Vec2> {
        let at = self.project(point, 0.04)?;
        (at.cmpge(Vec2::ZERO).all() && at.cmplt(VIEW).all()).then_some(at)
    }
}

/// UI/throw_guide.gd draws a Bezier in screen space, anchored at the projected
/// contact. It is not a second ballistic simulation.
#[derive(Clone, Debug)]
pub struct ArcGuide {
    pub path: [Vec2; 41],
    pub alpha: f32,
    pub marker: Option<[Vec2; 12]>,
}

impl ArcGuide {
    pub fn project(camera: Camera, guide: Guide, ticks: u8) -> Option<Self> {
        if ticks < WIND_MIN {
            return None;
        }
        let end = camera.screen(guide.point)?;
        let offset = guide.point - camera.eye;
        let distance = offset.length();
        let size = (distance * 0.075).clamp(0.56, 1.);
        let top = end.y - (50. + 82. * size);
        let start = vec2(817., 562.);
        let a = vec2(690., top + 30.);
        let b = vec2(end.x, top - 34.);
        let path = std::array::from_fn(|i| {
            let t = i as f32 / 40.;
            let s = 1. - t;
            start * s * s * s + 3. * a * s * s * t + 3. * b * s * t * t + end * t * t * t
        });
        let marker = (guide.normal != Vec3::ZERO).then(|| {
            let facing = guide.normal.dot(offset.normalize_or_zero()).abs();
            let radius = (150. / distance.max(0.1)).clamp(7., 16.);
            let ellipse = vec2(radius, radius * (0.28 + 0.72 * facing));
            std::array::from_fn(|i| end + Vec2::from_angle(TAU * i as f32 / 12.) * ellipse)
        });
        Some(Self {
            path,
            alpha: smooth(5., 10., f32::from(ticks)),
            marker,
        })
    }

    pub fn mark(&self) -> Option<Vec2> {
        self.marker.as_ref().map(|_| self.path[40])
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ThrowPose {
    pub lift: f32,
    pub time: f32,
    peak: f32,
}

impl Default for ThrowPose {
    fn default() -> Self {
        Self {
            lift: 0.,
            time: 1.,
            peak: 0.,
        }
    }
}

impl ThrowPose {
    pub fn advance(&mut self, dt: f32, draw: f32, release: bool) {
        if release {
            self.peak = self.lift;
            self.time = 0.;
        }
        self.time = (self.time + dt / 0.46).min(1.);
        self.lift = if self.time >= 1. {
            blend(self.lift, draw, if draw > 0. { 32. } else { 21. }, dt)
        } else {
            self.peak * (1. - smooth(0.03, 0.46, self.time))
        };
    }

    fn wrist(self) -> Vec3 {
        let idle = vec3(0.452, -0.395, -0.724);
        let raised = vec3(0.568, 0.01, -0.54);
        if self.time >= 1. {
            return idle.lerp(raised, self.lift);
        }
        let start = idle.lerp(raised, self.peak);
        let low = vec3(0.186, -0.38, -0.72);
        if self.time >= 0.43 {
            return low.lerp(idle, smooth(0.43, 1., self.time));
        }
        let through = vec3(0.504, -0.057, -0.713);
        let b = vec3(through.x, low.y + 0.23, through.z);
        let t = smooth(0., 0.43, self.time);
        let s = 1. - t;
        start * s * s * s + 3. * through * s * s * t + 3. * b * s * t * t + low * t * t * t
    }
}

pub fn palm_frame(normal: Vec3, fingers: Vec3) -> Quat {
    let x = -normal.normalize();
    let y = fingers.cross(normal).normalize();
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y))).normalize()
}

/// Camera-space transforms for the Winter mesh. The cuff stays on the wrist
/// through the overhand arc. Only the upper sleeve bends around the elbow.
#[derive(Clone, Copy, Debug)]
pub struct Hands {
    pub left: Mat4,
    pub right: Mat4,
    pub sleeve: Mat4,
    pub upper: Mat4,
    pub ball: Mat4,
    pub visible: bool,
    pub squeeze: f32,
    pub wind: f32,
}

impl Hands {
    /// Move the aperture to the projectile axis, keeping the support hand on the barrel.
    pub fn gun(gun: impl Into<Firearm>, refill: f64, view: &View) -> Self {
        let gun = gun.into();
        let wide = wide(gun);
        let compact = matches!(gun, Firearm::Gun(Gun::Frost | Gun::Guided));
        let kick = (PI * (1. - view.action).powf(0.55)).sin();
        let fill = view.fill;
        let aim = view.aim;
        let tuck = view.tucked * (1. - aim);
        let progress = match gun {
            Firearm::Gun(g) => (1. - refill / g.reload_time()).clamp(0., 1.) as f32,
            Firearm::Rocket => 1.,
        };
        let insert = (PI * progress).sin() * fill;
        let pos = vec3(
            0.255,
            if wide { -0.255 } else { -0.236 },
            if compact { -0.561 } else { -0.598 },
        ) + view.sway
            + vec3(
                -0.041 * fill,
                0.012 * kick - 0.069 * tuck,
                0.046 * kick + 0.116 * tuck,
            );
        let angles = vec3(
            0.018 + kick * if compact { 0.104 } else { 0.068 } - 0.53 * tuck + 0.1 * fill,
            0.164 + fill * 0.31,
            -0.076 - 0.44 * fill - 0.16 * tuck + 0.028 * kick,
        );
        let rest_y = match gun {
            Firearm::Gun(Gun::Blizzard | Gun::Icicle) => 0.201 * 0.72,
            Firearm::Gun(Gun::Polar) => 0.226 * 0.72,
            _ if wide => 0.237 * 0.60,
            _ => 0.186 * 0.72,
        };
        let depth = if gun == Firearm::Gun(Gun::Polar) {
            0.324
        } else {
            (if wide { 0.56 } else { 0.48 }) - 0.018 * kick
        };
        let pos = pos.lerp(vec3(0., -rest_y, -depth), aim);
        let angles = angles * (1. - aim);
        let angle = rotation(angles.x, angles.y, angles.z);
        let item = Mat4::from_scale_rotation_translation(
            Vec3::splat(if wide { 0.60 } else { 0.72 }),
            angle,
            pos,
        );
        let right = Mat4::from_rotation_translation(
            angle * rotation(0.71, 0.43, 1.22),
            item.transform_point3(vec3(0.049, -0.152, 0.105)),
        );
        let support = vec3(
            if wide { -0.149 } else { -0.093 },
            if wide { -0.176 } else { -0.11 },
            -fore_end(gun),
        );
        let left = Mat4::from_rotation_translation(
            angle * rotation(0.115 + 0.54 * insert, -0.38, -0.88 + insert * 0.52),
            item.transform_point3(support.lerp(vec3(-0.064, -0.22, 0.024), insert))
                + vec3(-0.044, -0.066, 0.022) * (PI * insert).sin(),
        );
        Self {
            left,
            right,
            sleeve: right,
            upper: Mat4::IDENTITY,
            ball: item,
            visible: true,
            squeeze: 0.46,
            wind: 0.,
        }
    }

    fn solve(
        wrist: Vec3,
        wind: f32,
        cast: f32,
        sway: Vec3,
        grip: Option<Quat>,
    ) -> (Mat4, Mat4, Mat4) {
        let reach = wrist - SHOULDER;
        let axis = reach.normalize();
        let pole = vec3(0.64, -1., 0.15).lerp(vec3(1., -1.10, -0.95), wind);
        let outward = (pole - axis * pole.dot(axis)).normalize();
        let along =
            (reach.length_squared() + UPPER_ARM.powi(2) - FOREARM.powi(2)) / (2. * reach.length());
        let elbow =
            SHOULDER + axis * along + outward * (UPPER_ARM.powi(2) - along.powi(2)).max(0.).sqrt();
        let back = (elbow - wrist).normalize();

        let ready = rotation(0.415, 0.33, -1.085);
        let raised = palm_frame(vec3(-1., 0.19, -1.), vec3(0.07, 1., 0.12));
        let follow = palm_frame(vec3(-0.16, -0.95, -0.37), vec3(-0.39, 0.08, -1.));
        let mut hand = ready
            .slerp(raised, smooth(0., 0.76, wind))
            .slerp(follow, cast)
            .normalize();
        let bend = Quat::from_rotation_arc(hand * Vec3::Z, back);
        let angle = bend.angle_between(Quat::IDENTITY);
        let limit = 20_f32.to_radians();
        if let Some(grip) = grip {
            hand = grip;
        } else if angle > limit {
            hand = bend.slerp(Quat::IDENTITY, limit / angle) * hand;
        }
        let right = Mat4::from_rotation_translation(hand, wrist + sway - hand * CUFF);
        let sleeve_q = hand.inverse() * Quat::from_rotation_arc(hand * Vec3::Z, back) * hand;
        let sleeve = Mat4::from_rotation_translation(sleeve_q, CUFF - sleeve_q * CUFF);
        let upper = (hand * sleeve_q).inverse() * (SHOULDER - elbow).normalize();
        let upper_q = Quat::from_rotation_arc(Vec3::Z, upper);
        let joint = vec3(0., -0.022, ELBOW_Z);
        let bend = Mat4::from_rotation_translation(upper_q, joint - upper_q * joint);
        (right, right * sleeve, bend)
    }

    pub fn overhand(
        p: &Player,
        m: &Motion,
        pose: ThrowPose,
        sway: Vec3,
        run: f32,
        palm: Vec3,
    ) -> Self {
        let wind = pose.lift;
        let cast = smooth(0., 0.4, pose.time) * (1. - smooth(0.42, 0.99, pose.time));
        let (right, sleeve, upper) = Self::solve(pose.wrist(), wind, cast, sway, None);
        let mut left_pos =
            vec3(-0.455, -0.398, -0.732) + sway + vec3(0.04, 0.043 + 0.033 * run, -0.104) * wind;
        let mut left_rotation = vec3(0.52, -0.30, -0.56);
        let climb = m.climb_pose();
        left_pos = left_pos.lerp(vec3(-0.31, -0.08 - 0.32 * climb.y, -0.76) + sway, climb.x);
        left_rotation = left_rotation.lerp(vec3(0.30 + 0.43 * climb.y, -0.21, -0.86), climb.x);
        let left = Mat4::from_rotation_translation(
            rotation(left_rotation.x, left_rotation.y, left_rotation.z),
            left_pos,
        );
        let squeeze = smooth(0.55, 0.79, pose.time);
        let palm_rotation = Quat::from_rotation_y(0.068 * squeeze * (1. - smooth(0., 0.76, wind)));
        let position = right.transform_point3(palm + palm_rotation * PALM_CENTER);
        let basis = if p.hand.kind.is_grenade() {
            rotation(-0.16 - 0.46 * wind, 0.32 + wind * 0.3, -0.13)
        } else {
            Quat::from_mat4(&right) * palm_rotation * Quat::from_rotation_y(GRIP_TWIST)
        };
        let ball = Mat4::from_scale_rotation_translation(Vec3::splat(0.81), basis, position);
        Self {
            left,
            right,
            sleeve,
            upper,
            ball,
            visible: pose.time > 0.82 && p.throwable_available(),
            squeeze,
            wind,
        }
    }

    pub fn slash(action: f32) -> (f32, f32) {
        let time = 1. - action;
        let swing = smooth(0., 0.24, time) * (1. - smooth(0.59, 1., time));
        (swing, smooth(0.24, 0.59, time))
    }

    pub fn icicle(action: f32, sway: Vec3, palm: Vec3) -> Self {
        let (swing, t) = Self::slash(action);
        let s = 1. - t;
        let cut = vec3(-0.035, 0.035, -0.66) * s * s * s
            + 3. * vec3(0.065, -0.03, -0.83) * s * s * t
            + 3. * vec3(0.44, -0.21, -0.85) * s * t * t
            + vec3(0.66, -0.32, -0.61) * t * t * t;
        let wrist = vec3(0.548, -0.297, -0.691).lerp(cut, swing);
        let rest = vec3(-1., 0.145, -0.225).normalize();
        let edge = vec3(-0.82, 0.55, 0.09)
            .normalize()
            .slerp(vec3(-0.54, -0.74, -0.39).normalize(), t);
        let blade = rest.slerp(edge, swing).normalize();
        let back = vec3(0., -0.71, 1.);
        let back = (back - blade * blade.dot(back)).normalize();
        let grip = Quat::from_rotation_z(-5_f32.to_radians() * (1. - swing))
            * Quat::from_mat3(&Mat3::from_cols(blade.cross(back), blade, back));
        let (right, sleeve, upper) = Self::solve(wrist, 0., swing, sway, Some(grip));
        let left = Mat4::from_rotation_translation(
            rotation(0.43, -0.55, -0.39 - PI * 0.5),
            vec3(-0.419, -0.343, -0.815) + sway + vec3(-0.091, -0.04, 0.097) * swing,
        );
        let position = right.transform_point3(palm + vec3(-0.056, 0.109, -0.115));
        let ball = Mat4::from_scale_rotation_translation(vec3(0.9, 1.08, 0.9), grip, position);
        Self {
            left,
            right,
            sleeve,
            upper,
            ball,
            visible: true,
            squeeze: 1.,
            wind: 0.,
        }
    }
}

pub struct View {
    pub camera: Camera,
    pub pose: ThrowPose,
    pub timer: f32,
    pub sway: Vec3,
    pub run: f32,
    pub action: f32,
    pub fill: f32,
    pub tucked: f32,
    pub aim: f32,
    pub zoom: f32,
    pub scope_index: usize,
    pub aiming: bool,
    aim_progress: f32,
    focus: i32,
    height: f32,
    step: f32,
    last_y: f32,
    stairs: f32,
    change: f32,
    stride: f32,
    jump: f32,
    turn: Vec2,
    angles: Vec2,
    last_shots: u32,
    last_kind: crate::throws::Kind,
    last_slot: Slot,
}

impl View {
    pub fn new(p: &Player) -> Self {
        Self {
            camera: Camera {
                eye: p.eye(),
                orientation: rotation(p.pitch, p.yaw, 0.),
                fov: 75.,
            },
            pose: ThrowPose::default(),
            timer: 0.,
            sway: Vec3::ZERO,
            run: 0.,
            action: 0.,
            fill: 0.,
            tucked: 0.,
            aim: 0.,
            zoom: 1.,
            scope_index: 0,
            aiming: false,
            aim_progress: 0.,
            focus: p.id,
            height: if p.duck { 0.98 } else { 1.57 },
            step: 0.,
            last_y: p.position.y,
            stairs: 0.,
            change: 0.23,
            stride: 0.,
            jump: 0.,
            turn: Vec2::ZERO,
            angles: vec2(p.yaw, p.pitch),
            last_shots: p.hand.shots,
            last_kind: p.hand.kind,
            last_slot: p.guns.slot,
        }
    }

    pub fn cancel_aim(&mut self) {
        self.aiming = false;
        self.aim_progress = 0.;
        self.aim = 0.;
        self.zoom = 1.;
    }

    fn update_aim(&mut self, p: &Player, dt: f32) {
        if p.hp == 0 || p.guns.firearm().is_none() {
            self.cancel_aim();
            return;
        }
        let direction = if self.aiming && p.guns.refill <= 0. {
            1.
        } else {
            -1.
        };
        self.aim_progress = (self.aim_progress + direction * dt * 6.5).clamp(0., 1.);
        self.aim = smooth(0., 1., self.aim_progress);
        self.zoom = if p.guns.current() == Some(Gun::Polar) {
            1. + (ZOOMS[self.scope_index] - 1.) * self.aim
        } else {
            1.
        };
    }

    pub fn update(&mut self, p: &Player, m: &Motion, dt: f32, fov: f32, bob: bool, fx: bool) {
        if self.focus != p.id {
            let (timer, fov, scope) = (self.timer, self.camera.fov, self.scope_index);
            *self = Self::new(p);
            self.timer = timer;
            self.camera.fov = fov;
            self.scope_index = scope;
        }
        self.update_aim(p, dt);
        self.timer += dt;
        let mut angles = vec2(p.yaw, p.pitch);
        if p.id < 0 {
            let mut delta = angles - self.angles;
            delta.x = (delta.x + PI).rem_euclid(TAU) - PI;
            angles = self.angles + delta * (1. - (-dt * 24.).exp());
        }
        let speed = vec2(p.velocity.x, p.velocity.z).length();
        self.step += speed * dt * 1.52;
        let bump = if bob && m.grounded {
            self.step.sin() * (speed / 8.).min(1.) * 0.037
        } else {
            0.
        };
        self.height = blend(self.height, if p.duck { 0.98 } else { 1.57 }, 17., dt);
        let dy = p.position.y - self.last_y;
        if m.grounded && dy.abs() > 0.115 && dy.abs() < 0.52 && !m.landed {
            self.stairs = (self.stairs - dy).clamp(-0.4, 0.4);
        }
        self.last_y = p.position.y;
        self.stairs = blend(self.stairs, 0., 17., dt);
        self.camera.eye =
            p.position + Vec3::Y * (self.height + bump * (1. - self.aim) + self.stairs);
        self.camera.orientation = rotation(
            angles.y,
            angles.x,
            if fx && m.slide > 0. { 0.057 } else { 0. },
        );
        if p.hp == 0 {
            self.camera.eye.y = p.position.y + 2.35;
            self.camera.orientation = rotation(-0.24, angles.x, 0.);
        }
        let mut boost = if m.slide > 0. {
            2.5
        } else {
            ((speed - 7.) * 0.2).clamp(0., 1.2)
        };
        boost = boost.max(4. * (f32::from(m.dash_ticks) / 6.).min(1.));
        let mut target = fov;
        if self.zoom > 1. {
            target = 2.
                * ((fov.to_radians() * 0.5).tan() / self.zoom)
                    .atan()
                    .to_degrees();
        }
        if fx && p.hp > 0 {
            target += boost * (1. - self.aim);
        }
        self.camera.fov = blend(
            self.camera.fov,
            target,
            if self.aim > 0. { 30. } else { 12. },
            dt,
        );

        if p.hand.kind != self.last_kind || p.guns.slot != self.last_slot {
            self.last_slot = p.guns.slot;
            self.last_kind = p.hand.kind;
            self.angles = angles;
            self.change = 0.23;
            self.action = 0.;
        }
        self.change = (self.change - dt).max(0.);
        self.fill = blend(self.fill, if p.guns.refill > 0. { 1. } else { 0. }, 13., dt);
        let dip = (self.change * PI / 0.46).sin() * 0.21 + self.fill * 0.065;
        let step = if bob && m.grounded && m.slide <= 0. {
            (speed / 9.).min(1.)
        } else {
            0.
        };
        self.stride += dt * (speed * 1.82).clamp(3., 17.);
        self.run = blend(self.run, step, 8., dt);
        self.jump = blend(
            self.jump,
            if bob {
                (p.velocity.y * 0.003).clamp(-0.036, 0.026)
            } else {
                0.
            },
            10.,
            dt,
        );
        let delta = vec2(
            (angles.x - self.angles.x + PI).rem_euclid(TAU) - PI,
            self.angles.y - angles.y,
        );
        self.angles = angles;
        let turn = if bob {
            (delta / dt.max(0.001)).clamp_length_max(5.) * 0.004
        } else {
            Vec2::ZERO
        };
        self.turn = self.turn.lerp(turn, 1. - (-dt * 15.).exp());
        self.sway = vec3(
            (self.stride * 0.5).sin() * self.run * 0.022 + self.turn.x,
            self.stride.sin().abs() * 0.017 * self.run + (self.timer * 2.75).sin() * 0.003
                - self.jump
                - dip
                + self.turn.y,
            0.,
        );
        let release = p.hand.shots > self.last_shots;
        if release {
            self.action = 1.;
        }
        let recovery = match p.guns.firearm() {
            Some(Firearm::Gun(gun)) => (gun.stats().delay as f32).min(0.28),
            Some(Firearm::Rocket) => 0.28,
            None if p.guns.throwable() => 0.465,
            None => 0.55,
        };
        self.action = (self.action - dt / recovery).max(0.);
        self.pose
            .advance(dt, p.hand.draw_amount(), release && p.guns.throwable());
        self.last_shots = p.hand.shots;
    }
}
