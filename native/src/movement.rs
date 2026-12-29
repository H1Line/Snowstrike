//! Movement/motion.gd and tuning.gd, advanced once per physics tick.
pub mod transit;
use crate::{
    DT,
    arena::{Arena, Surface},
    player::Player,
};
use glam::{Vec2, Vec3, vec2, vec3};

pub const DASH_COOLDOWN: u8 = 75;
const WALK: f32 = 4.5;
const SPRINT: f32 = 7.3;
const BOOST: f32 = 3.5;
pub(crate) const GRAVITY: f32 = 23.;
const CAP: f32 = 18.5;
const JUMP: f32 = 8.5;
const CROUCH: f32 = 2.7;
const STEP: f32 = 0.47;
const FLOOR: f32 = std::f32::consts::FRAC_1_SQRT_2;
const TICK: f32 = DT as f32;

#[derive(Default, Debug, Clone, Copy)]
pub struct Movement {
    /// Local X and Z, with forward along -Z.
    pub wish: Vec2,
    pub run: bool,
    pub duck: bool,
    pub jump: bool,
    pub jump_pressed: bool,
    pub dash_pressed: bool,
    pub board: bool,
    pub grab: bool,
    pub grab_pressed: bool,
}

#[derive(Default, Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Climb {
    window: u8,
    frame: u8,
    start: Vec3,
    finish: Vec3,
    release: bool,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Motion {
    pub transit: transit::Transit,
    pub landing_speed: f32,
    pub grounded: bool,
    pub landed: bool,
    pub jumped: bool,
    pub air_dash: bool,
    pub dash_ticks: u8,
    pub dash_cooldown: u8,
    pub slide: f64,
    pub ice: bool,
    pub wall: Vec3,
    pub slope: Vec3,
    #[serde(skip)]
    pub(crate) bridge: Option<usize>,
    sprint_ticks: u8,
    jump_buffer: u8,
    prev_jump: bool,
    prev_duck: bool,
    grace: f64,
    wall_cd: f64,
    climb: Climb,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            transit: Default::default(),
            landing_speed: 0.,
            grounded: false,
            landed: false,
            jumped: false,
            air_dash: true,
            dash_ticks: 0,
            dash_cooldown: 0,
            slide: 0.,
            ice: false,
            wall: Vec3::ZERO,
            slope: Vec3::Y,
            bridge: None,
            sprint_ticks: 0,
            jump_buffer: 0,
            prev_jump: false,
            prev_duck: false,
            grace: 0.,
            wall_cd: 0.,
            climb: Climb::default(),
        }
    }
}

fn flat(v: Vec3) -> Vec3 {
    vec3(v.x, 0., v.z)
}

fn smooth(step: f32) -> f32 {
    let x = step.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

impl Climb {
    fn lift_ticks(&self) -> u8 {
        ((self.finish.y - self.start.y) * 5.).ceil().clamp(4., 11.) as u8
    }

    fn begin(&mut self, p: &Player, map: &Arena) -> bool {
        let forward = Vec3::NEG_Z.rotate_y(p.yaw);
        let height = p.pose().height;
        let feet = p.position;
        for distance in [0.46, 0.72, 0.97] {
            let probe = feet + forward * distance;
            let Some(top) = map.ray(probe + Vec3::Y * 2.08, probe + Vec3::Y * 0.15, false) else {
                continue;
            };
            if top.normal.y < 0.8 {
                continue;
            }
            let shoulder = vec3(feet.x, top.point.y - 0.12, feet.z);
            let Some(face) = map.ray(shoulder, shoulder + forward * 0.93, false) else {
                continue;
            };
            if face.normal.dot(forward) > -0.58 || face.normal.y.abs() > 0.28 {
                continue;
            }
            let end = face.point - flat(face.normal).normalize() * 0.44;
            let Some(floor) = map.ray(end + Vec3::Y * 0.21, end, false) else {
                continue;
            };
            let rise = floor.point.y - feet.y;
            if floor.normal.y < 0.8 || !(0.15..=2.08).contains(&rise) {
                continue;
            }
            let lift = Vec3::Y * (rise + 0.06);
            let across = flat(end - feet);
            if map.sweep(feet, height, lift).is_some()
                || map.sweep(feet + lift, height, across).is_some()
            {
                continue;
            }
            self.start = feet;
            self.finish = feet + lift + across;
            self.frame = 1;
            self.window = 0;
            return true;
        }
        false
    }
}

impl Motion {
    pub(crate) fn valid_on(&self, map: &Arena) -> bool {
        self.climb.frame <= 19
            && self.climb.start.is_finite()
            && self.climb.finish.is_finite()
            && self.slope.is_finite()
            && self.wall.is_finite()
            && self.slide.is_finite()
            && self.grace.is_finite()
            && self.wall_cd.is_finite()
            && self.landing_speed.is_finite()
            && self.transit.valid_on(map)
    }

    pub(crate) fn leave_ground(&mut self) {
        self.grounded = false;
        self.grace = 0.;
    }

    pub(crate) fn on_warp(&mut self) {
        self.climb.frame = 0;
        self.slide = 0.;
        self.dash_ticks = 0;
        self.leave_ground();
    }

    pub fn climb_pose(&self) -> Vec2 {
        let c = &self.climb;
        if c.frame == 0 {
            return Vec2::ZERO;
        }
        let t = f32::from(c.frame - 1) / f32::from(c.lift_ticks() + 8);
        vec2(
            smooth(t / 0.20) * (1. - smooth((t - 0.59) / 0.41)),
            smooth((t - 0.16) / 0.52),
        )
    }

    fn climb_tick(&mut self, p: &mut Player, map: &Arena, jump: bool) {
        self.jump_buffer = 0;
        self.wall = Vec3::ZERO;
        self.grace = 0.;
        self.grounded = false;
        self.landed = false;
        self.jumped = false;
        self.ice = false;
        self.slide = 0.;
        self.sprint_ticks = 0;
        self.dash_ticks = 0;
        p.velocity = Vec3::ZERO;
        let c = &mut self.climb;
        let up = c.lift_ticks();
        let high = vec3(c.start.x, c.finish.y, c.start.z);
        let next = if c.frame <= up {
            c.start
                .lerp(high, smooth(f32::from(c.frame) / f32::from(up)))
        } else {
            high.lerp(c.finish, smooth(f32::from(c.frame - up) / 8.))
        };
        let delta = next - p.position;
        if delta.length() > 0.5 || map.sweep(p.position, p.pose().height, delta).is_some() {
            c.frame = 0;
            return;
        }
        p.position = next;
        c.frame += 1;
        if c.frame > up + 8 {
            c.frame = 0;
            c.release = jump;
            p.velocity = Vec3::NEG_Y * 5.;
            self.move_and_slide(p, map);
        }
    }

    pub fn tick(&mut self, p: &mut Player, map: &Arena, input: Movement) {
        self.bridge = None;
        self.landing_speed = 0.;
        self.dash_ticks = self.dash_ticks.saturating_sub(1);
        self.dash_cooldown = self.dash_cooldown.saturating_sub(1);
        self.jump_buffer = self.jump_buffer.saturating_sub(1);
        let jump = input.jump || input.jump_pressed;
        let jump_edge = jump && !self.prev_jump;
        let duck_edge = input.duck && !self.prev_duck;
        self.prev_jump = jump;
        self.prev_duck = input.duck;
        if self.climb.frame > 0 {
            self.climb_tick(p, map, jump);
            return;
        }
        if !map.transit.is_empty() && self.transit_tick(p, map, input, jump_edge) {
            self.jump_buffer = 0;
            self.climb.window = 0;
            self.sprint_ticks = 0;
            return;
        }
        self.climb.window = self.climb.window.saturating_sub(1);
        if !jump {
            self.climb.release = false;
        }
        if jump_edge || input.jump_pressed {
            let second = self.climb.window > 0;
            self.climb.window = if second { 0 } else { 26 };
            if !self.climb.release {
                self.jump_buffer = 6;
            }
            if second
                && !self.transit.gliding
                && self.transit.flight == 0
                && !p.duck
                && !input.duck
                && self.climb.begin(p, map)
            {
                self.climb_tick(p, map, jump);
                return;
            }
        }

        let wish = vec3(input.wish.x, 0., input.wish.y)
            .clamp_length_max(1.)
            .rotate_y(p.yaw);
        let moving = wish.length_squared() > 1e-10;
        let slow = if p.cold > 0. { 0.55 } else { 1. };
        let speed = if input.run { SPRINT } else { WALK };
        let mut h = flat(p.velocity);
        let mut vy = p.velocity.y;
        p.duck = input.duck
            || (p.duck
                && map
                    .sweep(p.position, p.pose().height, Vec3::Y * 0.68)
                    .is_some());
        self.slide = if p.duck {
            (self.slide - DT).max(0.)
        } else {
            0.
        };
        self.wall_cd = (self.wall_cd - DT).max(0.);
        self.jumped = false;
        if self.grounded {
            if self.landed && !self.ice && jump {
                h = h.clamp_length_max((SPRINT + BOOST) * 1.08);
            }
            self.air_dash = true;
            self.grace = 0.085;
            let buffered = self.sprint_ticks > 0 && moving && h.length() > 1.;
            if (self.landed && p.duck && h.length() >= WALK - 0.05)
                || (duck_edge && (h.length() > 5.5 || buffered))
            {
                self.slide = 0.84;
                let carry = if buffered {
                    h.length().max(SPRINT * slow)
                } else {
                    h.length()
                };
                h = h.normalize_or_zero() * carry.max((carry + BOOST).min((SPRINT + BOOST) * slow));
                self.sprint_ticks = 0;
            }
        } else {
            self.grace = (self.grace - DT).max(0.);
        }
        self.sprint_ticks = self.sprint_ticks.saturating_sub(1);
        if !self.climb.release && self.grace > 0. && (self.jump_buffer > 0 || (jump && !p.duck)) {
            vy = JUMP;
            if self.slide > 0. {
                h = h.normalize_or_zero()
                    * h.length()
                        .max((h.length() * 1.08).min((SPRINT + BOOST) * 1.08 * slow));
                vy += 0.7;
            }
            self.grace = 0.;
            self.slide = 0.;
            self.jumped = true;
        } else if !self.grounded
            && !self.transit.gliding
            && self.transit.flight == 0
            && jump_edge
            && self.wall_cd <= 0.
            && self.wall.length() > 0.5
        {
            h += self.wall * (9. - h.dot(self.wall));
            self.wall_cd = 0.33;
            vy = JUMP;
            self.jumped = true;
        }
        if self.jumped {
            self.jump_buffer = 0;
        }

        let uphill = self.ice && wish.dot(self.slope) < -0.001;
        if self.grounded && !self.jumped && (!self.ice || uphill) && self.slide <= 0. {
            let target = wish * (if p.duck { CROUCH } else { speed }) * slow;
            let rate = if !moving {
                120.
            } else if !p.duck
                && h.dot(wish) > target.length() + 0.01
                && h.normalize_or_zero().dot(wish) > 0.96
            {
                20.
            } else {
                56.
            };
            h = h.move_towards(target, rate * TICK);
        } else if self.transit.flight == 0 {
            if self.grounded && !self.jumped {
                h = h.move_towards(Vec3::ZERO, TICK * if self.ice { 2.2 } else { 4. });
                h += flat(self.slope) * TICK * 33.;
            } else if self.wall_cd <= 0. && moving && h.length_squared() > 0.01 {
                let angle = h.cross(wish).y.atan2(h.dot(wish));
                if angle.abs() < 2.36 {
                    let turn = 5.5 * TICK * if self.dash_ticks > 0 { 1.65 } else { 1. };
                    h = h.rotate_y((angle * 0.19).clamp(-turn, turn));
                }
            }
            let add = speed * slow - h.dot(wish);
            if add > 0. {
                h += wish * add.min(21. * TICK);
            }
        }
        if (!self.grounded || self.jumped)
            && !self.transit.gliding
            && input.dash_pressed
            && self.air_dash
            && self.dash_cooldown == 0
        {
            self.transit.flight = 0;
            h += (if moving {
                wish
            } else {
                Vec3::NEG_Z.rotate_y(p.yaw)
            }) * 8.5;
            vy = vy.max(0.);
            self.air_dash = false;
            self.dash_ticks = 12;
            self.dash_cooldown = DASH_COOLDOWN;
        }
        if self.transit.flight == 0 {
            h = h.clamp_length_max(CAP * slow);
        }
        vy = (vy - GRAVITY * TICK).max(-40.);
        if self.transit.gliding {
            h = flat(p.velocity).move_towards(wish * 20., 42. * TICK);
            vy = vy.max(if input.duck { -11. } else { -2. });
        }
        p.velocity = h + Vec3::Y * vy;
        if self.grounded && !self.jumped && h.length_squared() > 1. {
            self.try_step(p, map, h);
        }
        let blocked = self.move_and_slide(p, map);
        if self.landed && !self.transit.gliding && self.transit.flight == 0 {
            self.landing_speed = (-vy).max(0.);
        }
        if self.grounded {
            self.transit.gliding = false;
        }
        self.transit.flight = if self.grounded || blocked {
            0
        } else {
            self.transit.flight.saturating_sub(1)
        };
        if self.grounded && input.run && !p.duck && moving && h.length() > 5.5 {
            self.sprint_ticks = 90;
        } else if self.grounded && (p.duck || flat(p.velocity).length_squared() < 0.01) {
            self.sprint_ticks = 0;
        }
    }

    fn try_step(&self, p: &mut Player, map: &Arena, h: Vec3) {
        let advance = h.normalize() * (h.length() * TICK).max(0.17);
        let height = p.pose().height;
        let Some(hit) = map.sweep(p.position, height, advance) else {
            return;
        };
        if hit.normal.y <= -0.2 || hit.normal.y >= 0.7 {
            return;
        }
        let step = Vec3::Y * STEP;
        let probe = h.normalize() * advance.length().max(0.38);
        if map.sweep(p.position, height, step).is_none()
            && map.sweep(p.position + step, height, probe).is_none()
            && let Some(floor) = map.sweep(p.position + step + probe, height, -step)
            && floor.normal.y > 0.72
        {
            let rise = STEP * (1. - floor.fraction);
            if rise > 0.015 {
                p.position.y += rise + 0.002;
                return;
            }
        }
        if hit.normal.y.abs() < 0.2 && advance.length() * hit.fraction < 0.012 {
            let side = flat(hit.normal).normalize();
            p.velocity -= side * h.dot(side).min(0.);
        }
    }

    /// True on wall or ceiling contact, including contacts with no horizontal component.
    fn move_and_slide(&mut self, p: &mut Player, map: &Arena) -> bool {
        let mut blocked = false;
        let was_grounded = self.grounded;
        self.grounded = false;
        self.ice = false;
        self.wall = Vec3::ZERO;
        self.slope = Vec3::Y;
        let height = p.pose().height;
        let mut travel = p.velocity * TICK;
        if !map.pieces.is_empty() {
            p.position = map.resolve_overlaps(p.position, height);
        }
        for _ in 0..6 {
            if travel.length_squared() < 1e-12 {
                break;
            }
            let Some(hit) = map.sweep(p.position, height, travel) else {
                p.position += travel;
                break;
            };
            let n = hit.normal;
            p.position += travel * hit.fraction;
            travel *= 1. - hit.fraction;
            if n.y >= FLOOR {
                self.grounded = true;
                self.slope = n;
                self.bridge = hit.bridge.or(self.bridge);
                self.ice = hit.surface == Surface::Ice;
                let planar = flat(travel);
                travel = (planar - n * n.dot(planar)).normalize_or_zero() * planar.length();
                p.velocity.y = 0.;
            } else {
                blocked = true;
                if n.y > -FLOOR {
                    self.wall = flat(n).normalize_or_zero();
                    // CharacterBody3D preserves the fall speed while sliding
                    // across a wall, including rounded roof-edge contacts.
                    p.velocity -= self.wall * p.velocity.dot(self.wall).min(0.);
                    travel -= self.wall * travel.dot(self.wall).min(0.);
                } else {
                    p.velocity -= n * p.velocity.dot(n).min(0.);
                }
                travel -= n * travel.dot(n).min(0.);
            }
        }
        if !self.grounded
            && was_grounded
            && p.velocity.y <= 0.
            && let Some(floor) = map.sweep(p.position, height, Vec3::NEG_Y * 0.34)
            && floor.normal.y >= FLOOR
        {
            p.position.y -= floor.fraction * 0.34;
            p.velocity.y = 0.;
            self.grounded = true;
            self.slope = floor.normal;
            self.bridge = floor.bridge;
            self.ice = floor.surface == Surface::Ice;
        }
        self.landed = !was_grounded && self.grounded;
        blocked
    }
}
