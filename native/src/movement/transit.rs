//! Transit on the authored district and outskirts routes (Movement/transit.gd).
use super::{CAP, CROUCH, DT, GRAVITY, JUMP, Motion, Movement, SPRINT, TICK, WALK, flat};
use crate::{arena::Arena, player::Player};
use glam::{Vec3, vec3};

#[derive(Default)]
pub struct Routes {
    pub pads: Vec<Pad>,
    pub lines: Vec<Cable>,
    pub section: u8,
    pub previous: Option<u8>,
}

impl Routes {
    pub fn is_empty(&self) -> bool {
        self.pads.is_empty() && self.lines.is_empty()
    }

    fn allowed(&self, section: u8) -> bool {
        self.section == section || self.previous == Some(section)
    }

    pub fn near_line(&self, position: Vec3) -> Option<Ride> {
        for (i, line) in self.lines.iter().enumerate() {
            if self.allowed(line.section) {
                for (j, &post) in line.ends.iter().enumerate() {
                    if position.distance(post) <= Cable::RADIUS {
                        return Some(Ride {
                            index: i,
                            target: 1 - j,
                            fraction: j as f32,
                            stage: Stage::Board,
                        });
                    }
                }
            }
        }
        None
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Pad {
    pub section: u8,
    pub origin: Vec3,
    /// An absent destination is an Outskirts trampoline with a glider.
    pub landing: Option<Vec3>,
}

impl Pad {
    fn radius(&self) -> f32 {
        if self.landing.is_some() { 1.38 } else { 1.6 }
    }

    pub fn launch_velocity(&self, from: Vec3) -> Vec3 {
        let Some(to) = self.landing else {
            return Vec3::Y * 44.;
        };
        let delta = to - from;
        let apex = delta.y.max(0.) + 3.6;
        let duration = (2. * apex / GRAVITY).sqrt() + (2. * (apex - delta.y) / GRAVITY).sqrt();
        // Quantize the duration, compensating for gravity on the first step.
        let duration = (duration.max(flat(delta).length() / CAP) / TICK).ceil() * TICK;
        delta / duration + Vec3::Y * (GRAVITY * (duration + TICK) * 0.5)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Cable {
    pub section: u8,
    pub ends: [Vec3; 2],
    pub wire: [Vec3; 2],
    pub speed: f32,
}

impl Cable {
    const RADIUS: f32 = 2.46;
    const HEIGHT: f32 = 3.25;
    const RANGE: f32 = 12.;

    fn mount(&self, fraction: f32) -> Vec3 {
        self.ends[0].lerp(self.ends[1], fraction) + Vec3::Y * Self::HEIGHT
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Stage {
    Lift,
    Board,
    Cross,
    Lower,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Ride {
    pub index: usize,
    pub target: usize,
    pub fraction: f32,
    pub stage: Stage,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Transit {
    pub ride: Option<Ride>,
    pub gliding: bool,
    pub flight: u16,
    #[serde(skip)]
    pub highlight: Option<usize>,
    last_pad: Option<usize>,
    pad_delay: f64,
    pub(crate) ride_delay: f64,
    release_required: bool,
    use_ticks: u8,
    tap_ticks: u8,
    #[serde(skip)]
    grace: u8,
}

// Closest points on two finite segments. Neither segment is degenerate.
fn closest(a: Vec3, u: Vec3, b: Vec3, v: Vec3) -> (Vec3, Vec3) {
    let offset = a - b;
    let uu = u.length_squared();
    let vv = v.length_squared();
    let uv = u.dot(v);
    let av = offset.dot(v);
    let au = offset.dot(u);
    let det = uu * vv - uv * uv;
    let mut s = if det > 0. {
        ((uv * av - vv * au) / det).clamp(0., 1.)
    } else {
        0.
    };
    let t = (av + s * uv) / vv;
    if !(0.0..=1.0).contains(&t) {
        s = ((uv * t.clamp(0., 1.) - au) / uu).clamp(0., 1.);
    }
    (a + u * s, b + v * t.clamp(0., 1.))
}

impl Transit {
    pub(super) fn valid_on(&self, map: &Arena) -> bool {
        self.last_pad.is_none_or(|i| i < map.transit.pads.len())
            && self.pad_delay.is_finite()
            && self.ride_delay.is_finite()
            && self.ride.is_none_or(|r| {
                r.index < map.transit.lines.len()
                    && r.target < 2
                    && (0.0..=1.0).contains(&r.fraction)
            })
    }

    pub fn aimed(&self, p: &Player, map: &Arena, grabbing: bool) -> Option<Ride> {
        if self.ride.is_some() || self.ride_delay > 0. {
            return None;
        }
        let eye = p.eye();
        let look = p.direction();
        let mut best = None;
        let mut error = f32::INFINITY;
        for (i, line) in map.transit.lines.iter().enumerate() {
            if !map.transit.allowed(line.section) {
                continue;
            }
            let [from, to] = line.wire;
            let span = to - from;
            if span.length_squared() < 0.01 {
                continue;
            }
            let (on_ray, point) = closest(eye, look * Cable::RANGE, from, span);
            let distance = eye.distance(point);
            if distance > Cable::RANGE || (point - eye).dot(look) <= 0. {
                continue;
            }
            let mut margin = 0.2 + distance * 0.034;
            if grabbing {
                margin += (p.velocity.length() * 0.13).clamp(0.12, 1.15);
            }
            let miss = on_ray.distance(point) / margin;
            if miss >= error || miss > 1. || map.ray(eye, point, false).is_some() {
                continue;
            }
            // Mount over the player, even if they aimed further down the span.
            let fraction = ((eye - from).dot(span) / span.length_squared()).clamp(0., 1.);
            let travel = line.mount(fraction) - p.position;
            let height = p.pose().height;
            let mut stage = Stage::Board;
            if map.sweep(p.position, height, travel).is_some() {
                let up = Vec3::Y * travel.y;
                if travel.y <= 0.
                    || map.sweep(p.position, height, up).is_some()
                    || map.sweep(p.position + up, height, travel - up).is_some()
                {
                    continue;
                }
                stage = Stage::Lift;
            }
            let mut target = usize::from(fraction < 0.5);
            if fraction.min(1. - fraction) * span.length() > Cable::RADIUS {
                let along = span.normalize();
                let forward = look.dot(along);
                let speed = p.velocity.dot(along);
                if forward.abs() > 0.08 {
                    target = usize::from(forward > 0.);
                } else if speed.abs() > 1. {
                    target = usize::from(speed > 0.);
                }
            }
            best = Some(Ride {
                index: i,
                target,
                fraction,
                stage,
            });
            error = miss;
        }
        best
    }

    pub fn clear_input(&mut self) {
        self.highlight = None;
        self.grace = 0;
        self.tap_ticks = 0;
    }

    pub fn update_highlight(&mut self, p: &Player, map: &Arena) {
        self.grace = self.grace.saturating_sub(1);
        if let Some(ride) = self.aimed(p, map, false) {
            self.highlight = Some(ride.index);
            self.grace = 9;
        } else if self.grace == 0 || self.aimed(p, map, true).map(|r| r.index) != self.highlight {
            self.highlight = None;
            self.grace = 0;
        }
    }

    fn board(&mut self, p: &Player, map: &Arena, input: Movement) -> bool {
        if !input.board {
            self.release_required = false;
        }
        if input.board && !self.release_required && self.ride.is_none() {
            self.use_ticks = 14;
        } else {
            self.use_ticks = self.use_ticks.saturating_sub(1);
        }
        if input.grab_pressed {
            self.tap_ticks = 11;
        }
        let grab = if self.tap_ticks > 0 && self.ride.is_none() {
            if !input.grab {
                self.tap_ticks -= 1;
            }
            self.aimed(p, map, self.highlight.is_some())
        } else {
            None
        };
        self.ride_delay = (self.ride_delay - DT).max(0.);
        self.pad_delay = (self.pad_delay - DT).max(0.);
        if let Some(i) = self.last_pad {
            let pad = map.transit.pads[i];
            if flat(p.position - pad.origin).length_squared() > pad.radius().powi(2) {
                self.last_pad = None;
            }
        }
        if self.ride.is_some() {
            self.tap_ticks = 0;
            return false;
        }
        if self.ride_delay > 0. {
            return false;
        }
        let end = if self.use_ticks > 0 {
            map.transit.near_line(p.position)
        } else {
            None
        };
        if let Some(ride) = grab.or(end) {
            self.ride = Some(ride);
            self.use_ticks = 0;
            self.release_required = true;
            self.flight = 0;
            self.gliding = false;
            self.clear_input();
            return true;
        }
        false
    }
}

impl Motion {
    fn launch_pad(&mut self, p: &mut Player, map: &Arena) {
        if !self.grounded || self.transit.pad_delay > 0. {
            return;
        }
        for (i, pad) in map.transit.pads.iter().enumerate() {
            if Some(i) == self.transit.last_pad
                || !map.transit.allowed(pad.section)
                || p.position.distance_squared(pad.origin) >= pad.radius().powi(2)
            {
                continue;
            }
            self.transit.last_pad = Some(i);
            self.transit.pad_delay = 1.5;
            self.transit.gliding = pad.landing.is_none();
            p.velocity = pad.launch_velocity(p.position);
            if !self.transit.gliding {
                self.transit.flight = (2. * p.velocity.y / GRAVITY / TICK).ceil() as u16 + 3;
                self.sprint_ticks = 0;
            }
            self.leave_ground();
            self.slide = 0.;
            break;
        }
    }

    pub(super) fn transit_tick(
        &mut self,
        p: &mut Player,
        map: &Arena,
        input: Movement,
        jump_edge: bool,
    ) -> bool {
        let boarding = self.transit.board(p, map, input);
        let Some(mut ride) = self.transit.ride else {
            self.launch_pad(p, map);
            return false;
        };
        let route = map.transit.lines[ride.index];
        if !map.transit.allowed(route.section) {
            self.transit.ride = None;
            return false;
        }
        let jump = !boarding && jump_edge;
        let post = route.ends[ride.target];
        let mut end = post + Vec3::Y * Cable::HEIGHT;
        if matches!(ride.stage, Stage::Board | Stage::Lift) {
            let mut mount = route.mount(ride.fraction);
            if ride.stage == Stage::Lift {
                if mount.y - p.position.y > 0.01 {
                    mount = p.position.with_y(mount.y);
                } else {
                    ride.stage = Stage::Board;
                }
            }
            if ride.stage == Stage::Lift || p.position.distance(mount) > 0.26 {
                end = mount;
            } else {
                ride.stage = Stage::Cross;
            }
        }
        if ride.stage == Stage::Cross && p.position.distance(end) < 0.26 {
            ride.stage = Stage::Lower;
        }
        if ride.stage == Stage::Lower {
            end = post + Vec3::Y * 0.1;
        }
        if jump || (ride.stage != Stage::Lift && p.position.distance(end) < 0.26) {
            self.transit.ride = None;
            self.transit.ride_delay = 0.45;
            self.transit.release_required = input.board;
            if jump {
                p.velocity = flat(p.velocity) * 0.4 + Vec3::Y * JUMP;
            } else {
                let pace = if input.duck {
                    CROUCH
                } else if input.run {
                    SPRINT
                } else {
                    WALK
                };
                let slow = if p.cold > 0. { 0.55 } else { 1. };
                p.velocity = vec3(input.wish.x, 0., input.wish.y)
                    .clamp_length_max(1.)
                    .rotate_y(p.yaw)
                    * pace
                    * slow;
            }
            return false;
        }
        let delta = end - p.position;
        p.velocity = delta.normalize_or_zero() * route.speed.min(delta.length() / TICK);
        let blocked = self.move_and_slide(p, map);
        if p.duck
            && !input.duck
            && map
                .sweep(p.position, p.pose().height, Vec3::Y * 0.68)
                .is_none()
        {
            p.duck = false;
        }
        self.transit.ride = if blocked || (ride.stage == Stage::Lower && self.grounded) {
            None
        } else {
            Some(ride)
        };
        self.leave_ground();
        self.slide = 0.;
        self.wall = Vec3::ZERO;
        self.ice = false;
        self.landed = false;
        self.jumped = false;
        true
    }
}
