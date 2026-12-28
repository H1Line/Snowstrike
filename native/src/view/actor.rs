//! Third-person motion and weapon animation. Advance even on frames without a draw.
use crate::player::Player;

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

    pub fn advance(&mut self, p: &Player, air: bool, dt: f32) {
        if p.hp == 0 {
            *self = Self::default();
            self.shots = p.hand.shots;
            return;
        }
        if self.air && !air && p.velocity.length() < 2. {
            self.landing = 0.21;
        }
        self.air = air;
        self.landing = (self.landing - dt).max(0.);
        let velocity = p.velocity.rotate_y(-p.yaw);
        let speed = velocity.with_y(0.).length();
        let action = if air {
            if velocity.y > 0. {
                Action::Jump
            } else {
                Action::Fall
            }
        } else if self.landing > 0. {
            Action::Land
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
        };
        if action != self.current.action {
            self.previous = self.current;
            self.current = Playback { action, time: 0. };
        }
        self.current.time += dt;
        self.previous.time += dt;
        self.recoil = if p.hand.shots > self.shots {
            1.
        } else {
            (self.recoil - dt * 6.).max(0.)
        };
        self.shots = p.hand.shots;
        let filling = if p.guns.refill > 0. { 1. } else { 0. };
        self.reload += (filling - self.reload) * (1. - (-dt * 12.).exp());
    }
}
