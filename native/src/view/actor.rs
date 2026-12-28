//! Third-person motion and weapon animation. Advance even on frames without a draw.
use super::ThrowPose;
use crate::{movement::Motion, player::Player, throws::Kind, weapons::Slot};
use glam::Vec2;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Action {
    #[default]
    Idle,
    Left,
    Right,
    Run,
    Walk,
    Jump,
    Fall,
    Land,
    CrouchIdle,
    CrouchWalk,
    Slide,
    AirDash,
    Zipline,
}

#[derive(Default, Clone, Copy)]
pub struct Locomotion {
    pub air: bool,
    pub sliding: bool,
    pub dash: bool,
    pub climbing: Vec2,
    pub riding: bool,
}

impl From<&Motion> for Locomotion {
    fn from(m: &Motion) -> Self {
        Self {
            air: !m.grounded,
            sliding: m.slide > 0.,
            dash: m.dash_ticks > 0,
            climbing: m.climb_pose(),
            riding: m.transit.ride.is_some(),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Playback {
    pub action: Action,
    pub time: f32,
}

/// Indices in the 4×4 portrait atlas, in Player/expression.gd order.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Face {
    #[default]
    Rest,
    Half,
    Closed,
    Left,
    Right,
    Smile,
    Grin,
    Laugh,
    Focus,
    Strain,
    Throw,
    Hit,
    Wide,
    Squint,
    BlinkFocus,
    HalfSmile,
}

impl Face {
    fn idle(time: f32, menu: bool, focused: bool, fast: bool) -> Self {
        let t = time.rem_euclid(12.6);
        let blink = (t - 1.82).abs().min((t - 5.01).abs()).min((t - 9.78).abs());
        if menu {
            if t > 2.06 && t < 2.86 {
                return Self::Left;
            }
            if t > 7.72 && t < 8.39 {
                return Self::Right;
            }
            if t > 4.22 && t < 5.84 {
                if blink < 0.075 {
                    return Self::Laugh;
                }
                if blink < 0.13 {
                    return Self::HalfSmile;
                }
                if t > 4.52 && t < 5.57 {
                    return Self::Grin;
                }
                return Self::Smile;
            }
        } else if fast {
            return Self::Wide;
        }
        if blink < 0.041 {
            if focused {
                Self::BlinkFocus
            } else {
                Self::Closed
            }
        } else if blink < 0.091 {
            if focused { Self::Squint } else { Self::Half }
        } else if focused {
            Self::Focus
        } else {
            Self::Rest
        }
    }
}

#[derive(Default)]
pub struct Actor {
    pub current: Playback,
    pub previous: Playback,
    air: bool,
    landing: f32,
    shots: u32,
    pub recoil: f32,
    pub reload: f32,
    pub portrait: bool,
    pub face: Face,
    pub yaw: Option<f32>,
    pub lower: f32,
    pub climbing: Vec2,
    pub arc: ThrowPose,
    age: f32,
    hurt: f32,
    cast: f32,
    hp: u8,
    item: Option<(Slot, Kind)>,
}

impl Actor {
    pub fn portrait(p: &Player, time: f32, rank: usize) -> Self {
        Self {
            portrait: true,
            face: Face::idle(time + rank as f32 * 0.7, true, !p.guns.throwable(), false),
            current: Playback {
                action: Action::Idle,
                time: time + 0.05 + rank as f32 * 0.22,
            },
            ..Default::default()
        }
    }

    pub fn show_item(&self, p: &Player) -> bool {
        self.current.action != Action::Zipline
            && self.climbing.x < 0.2
            && (!p.guns.throwable() || (self.arc.time > 0.67 && p.guns.refill <= 0.))
    }

    fn expression(&mut self, p: &Player, m: Locomotion, fired: bool, dt: f32) -> Face {
        self.hurt = (self.hurt - dt).max(0.);
        self.cast = (self.cast - dt).max(0.);
        if p.hp < self.hp {
            self.hurt = 0.34;
            self.cast = 0.;
        }
        self.hp = p.hp;
        if fired && p.guns.throwable() {
            self.cast = 0.32;
        }
        if self.hurt > 0. {
            return if self.hurt > 0.19 {
                Face::Hit
            } else if self.hurt > 0.08 {
                Face::Strain
            } else {
                Face::Focus
            };
        }
        if self.cast > 0. {
            return if self.cast > 0.16 {
                Face::Throw
            } else if self.cast > 0.08 {
                Face::Strain
            } else {
                Face::Focus
            };
        }
        let draw = p.hand.draw_amount();
        if draw > 0.01 {
            return if draw > 0.88 {
                Face::Strain
            } else {
                Face::Focus
            };
        }
        Face::idle(
            self.age + (p.id % 10) as f32,
            false,
            !p.guns.throwable() || m.sliding || p.duck,
            m.dash || m.riding,
        )
    }

    fn locomotion(&mut self, p: &Player, m: Locomotion, dt: f32) -> Action {
        if self.air && !m.air && p.velocity.length() < 2. {
            self.landing = 0.21;
        }
        self.air = m.air;
        self.landing = (self.landing - dt).max(0.);
        let yaw = self.yaw.get_or_insert(p.yaw);
        let turn = (p.yaw - *yaw + PI).rem_euclid(TAU) - PI;
        *yaw += turn * (1. - (-dt * 22.).exp());
        let velocity = p.velocity.rotate_y(-*yaw);
        let speed = velocity.with_y(0.).length();
        if m.riding {
            Action::Zipline
        } else if m.sliding {
            Action::Slide
        } else if m.dash {
            Action::AirDash
        } else if m.air {
            if velocity.y > 0. {
                Action::Jump
            } else {
                Action::Fall
            }
        } else if self.landing > 0. {
            Action::Land
        } else if p.duck {
            if speed > 0.5 {
                Action::CrouchWalk
            } else {
                Action::CrouchIdle
            }
        } else if speed < 0.5 {
            Action::Idle
        } else if velocity.x.abs() > velocity.z.abs() * 1.25 {
            if velocity.x < 0. {
                Action::Left
            } else {
                Action::Right
            }
        } else if speed > 5.3 {
            Action::Run
        } else {
            Action::Walk
        }
    }

    pub fn advance(&mut self, p: &Player, m: Locomotion, dt: f32) {
        self.age += dt;
        if p.hp == 0 {
            *self = Self {
                age: self.age,
                shots: p.hand.shots,
                ..Default::default()
            };
            return;
        }
        let fired = p.hand.shots > self.shots;
        self.shots = p.hand.shots;
        self.face = self.expression(p, m, fired, dt);
        let action = self.locomotion(p, m, dt);
        if action != self.current.action {
            self.previous = self.current;
            self.current = Playback { action, time: 0. };
        }
        self.current.time += dt;
        self.previous.time += dt;
        if action == Action::Slide {
            self.current.time = self.current.time.min(0.46);
        }
        let crouch = matches!(action, Action::CrouchIdle | Action::CrouchWalk);
        self.lower = (self.lower + if crouch { dt * 8. } else { -dt * 8. }).clamp(0., 1.);
        self.climbing = m.climbing;
        let item = (
            p.guns.slot,
            if p.guns.slot == Slot::Hands {
                p.hand.kind
            } else {
                Kind::Snow
            },
        );
        if self.item != Some(item) {
            self.item = Some(item);
            self.recoil = 0.;
            self.reload = 0.;
            self.arc = ThrowPose::default();
        }
        if m.riding || m.climbing.x >= 0.2 {
            return;
        }
        if p.guns.throwable() {
            self.arc.advance(dt, p.hand.draw_amount(), fired);
        } else {
            let rate = if p.guns.slot == Slot::Blade {
                1. / 0.55
            } else {
                6.
            };
            self.recoil = if fired {
                1.
            } else {
                (self.recoil - dt * rate).max(0.)
            };
            let filling = if p.guns.refill > 0. { 1. } else { 0. };
            self.reload += (filling - self.reload) * (1. - (-dt * 12.).exp());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::WIND_MAX;
    use glam::Vec3;

    const STEP: f32 = 1. / 60.;

    #[test]
    fn directional_blending_follows_the_shortest_turn_and_preserves_playback() {
        let mut p = Player::new(0, 0, Vec3::ZERO, PI - 0.05);
        let mut a = Actor::default();
        for (v, action) in [
            (Vec3::ZERO, Action::Idle),
            (Vec3::Z, Action::Walk),
            (Vec3::Z * 5.4, Action::Run),
            (Vec3::X, Action::Left),
            (-Vec3::X, Action::Right),
        ] {
            let last = a.current;
            p.velocity = v;
            a.advance(&p, Locomotion::default(), STEP);
            assert_eq!(a.current.action, action);
            assert_eq!(a.previous.action, last.action);
            assert_eq!(a.previous.time, last.time + STEP);
            assert_eq!(a.current.time, STEP);
            p.yaw = -PI + 0.05;
            assert!((a.yaw.unwrap() - PI).abs() <= 0.051);
        }
        assert!(a.yaw.unwrap() > PI);
    }

    #[test]
    fn crouch_slide_dash_and_landing_follow_motion_timers() {
        let mut p = Player::new(0, 0, Vec3::ZERO, 0.);
        let mut a = Actor::default();
        let mut m = Locomotion::default();
        p.duck = true;
        a.advance(&p, m, STEP);
        assert_eq!(a.current.action, Action::CrouchIdle);
        assert_eq!(a.lower, STEP * 8.);
        p.velocity.z = -6.;
        for _ in 0..7 {
            a.advance(&p, m, STEP);
        }
        assert_eq!(a.lower, 1.);
        assert_eq!(a.current.action, Action::CrouchWalk);
        m.sliding = true;
        for _ in 0..40 {
            a.advance(&p, m, STEP);
        }
        assert_eq!(a.current.action, Action::Slide);
        assert_eq!(a.current.time, 0.46);
        assert_eq!(a.lower, 0.);
        p.duck = false;
        m.sliding = false;
        m.air = true;
        p.velocity = Vec3::Y;
        a.advance(&p, m, STEP);
        assert_eq!(a.current.action, Action::Jump);
        m.dash = true;
        a.advance(&p, m, STEP);
        assert_eq!(a.current.action, Action::AirDash);
        assert_eq!(a.face, Face::Wide);
        m.dash = false;
        p.velocity = -Vec3::Y;
        a.advance(&p, m, STEP);
        assert_eq!(a.current.action, Action::Fall);
        p.velocity = Vec3::ZERO;
        m.air = false;
        for _ in 0..12 {
            a.advance(&p, m, STEP);
            assert_eq!(a.current.action, Action::Land);
        }
        a.advance(&p, m, STEP);
        assert_eq!(a.current.action, Action::Idle);
    }

    #[test]
    fn damage_overrides_a_cast_and_an_empty_hand_stays_hidden_until_ready() {
        let mut p = Player::new(0, 0, Vec3::ZERO, 0.);
        let mut a = Actor::default();
        let m = Locomotion::default();
        p.hand.wind = WIND_MAX;
        a.advance(&p, m, STEP);
        assert_eq!(a.face, Face::Strain);
        assert!(a.show_item(&p));
        p.hand.wind = 0;
        p.hand.shots = 1;
        a.advance(&p, m, STEP);
        assert_eq!(a.face, Face::Throw);
        p.hp -= 10;
        for tick in 2..=23 {
            a.advance(&p, m, STEP);
            assert_eq!(a.show_item(&p), tick > 18);
            let expected = match tick {
                2..=10 => Face::Hit,
                11..=17 => Face::Strain,
                18..=22 => Face::Focus,
                _ => Face::Rest,
            };
            assert_eq!(a.face, expected, "tick {tick}");
        }
        p.guns.refill = 0.1;
        assert!(!a.show_item(&p));
        p.hp = 0;
        a.advance(&p, m, STEP);
        assert!(a.yaw.is_none());
        p.hp = 100;
        p.guns.refill = 0.;
        a.advance(&p, m, STEP);
        assert_eq!(a.face, Face::Rest);
        assert_eq!(a.arc.time, 1.);
        assert!(a.show_item(&p));
    }

    #[test]
    fn riding_and_climbing_free_the_hands() {
        let p = Player::new(0, 0, Vec3::ZERO, 0.);
        let mut a = Actor::default();
        let mut m = Locomotion {
            riding: true,
            ..Default::default()
        };
        a.advance(&p, m, STEP);
        assert_eq!(a.current.action, Action::Zipline);
        assert_eq!(a.face, Face::Wide);
        assert!(!a.show_item(&p));
        m.riding = false;
        for (phase, visible) in [(0.8, false), (0.2, false), (0.19, true)] {
            m.climbing.x = phase;
            a.advance(&p, m, STEP);
            assert_eq!(a.show_item(&p), visible);
        }
    }
}
