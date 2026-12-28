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

#[derive(Default)]
pub struct Actor {
    pub current: Playback,
    pub previous: Playback,
    air: bool,
    landing: f32,
    shots: u32,
    pub recoil: f32,
    pub reload: f32,
}

impl Actor {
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
