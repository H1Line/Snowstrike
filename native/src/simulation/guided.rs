//! Guided pistol. Acquire once, then steer until the target escapes or deflects.
use super::Simulation;
use crate::{
    DT,
    arena::Arena,
    player::Player,
    random::Random,
    throws::{Ball, Kind},
    view::smooth,
};
use glam::Vec3;

pub const RESPONSE_COUNT: usize = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Warning {
    pub id: u64,
    pub challenge: usize,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Lock {
    id: u64,
    target: i32,
    distance: f32,
    challenge: Option<usize>,
}

pub(super) fn chest(p: &Player) -> Vec3 {
    p.position + Vec3::Y * (p.pose().height * 0.61)
}

impl Simulation {
    pub(super) fn acquire(&mut self, arena: &Arena, players: &[Player], index: usize) {
        let ball = &self.balls[index];
        let start = ball.position;
        let forward = ball.velocity.normalize();
        let mut best = 11_f32.to_radians().cos();
        let mut target = None;
        for p in players {
            if p.team == ball.shot.team || p.hp == 0 {
                continue;
            }
            let mut point = chest(p);
            let distance = start.distance(point);
            if distance < 7. {
                // At close range a head-level shot is still inside the cone.
                point.y = (start.y + forward.y * distance).clamp(p.position.y + 0.34, p.eye().y);
            }
            let offset = point - start;
            let score = forward.dot(offset.normalize_or_zero());
            if score <= best
                || offset.length_squared() > 60. * 60.
                || self.obscured(start, point)
                || arena.ray(start, point, false).is_some()
            {
                continue;
            }
            best = score;
            target = Some((p.id, offset.length()));
        }
        let Some((target, distance)) = target else {
            return;
        };
        let ball = &mut self.balls[index];
        let risk = 0.35 * (1. - smooth(1., 7., distance));
        if self.random.unit() < risk {
            ball.velocity = (Vec3::NEG_Y + forward * 0.2).normalize() * ball.velocity.length();
            ball.gravity = 12.;
        } else {
            self.serial += 1;
            ball.lock = Some(Lock {
                id: self.serial,
                target,
                distance,
                challenge: None,
            });
        }
    }

    pub fn warning(&self, player: &Player) -> Option<Warning> {
        self.balls
            .iter()
            .filter_map(|ball| {
                let lock = ball.lock?;
                if lock.target != player.id {
                    return None;
                }
                let warning = Warning {
                    id: lock.id,
                    challenge: lock.challenge?,
                    kind: ball.shot.kind,
                };
                Some((ball.position.distance_squared(player.position), warning))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, warning)| warning)
    }

    pub fn deflect(&mut self, target: i32, id: u64, challenge: usize) -> bool {
        let Some(ball) = self.balls.iter_mut().find(|ball| {
            ball.lock.is_some_and(|lock| {
                lock.id == id && lock.target == target && lock.challenge == Some(challenge)
            })
        }) else {
            return false;
        };
        ball.lock = None;
        let side = ball.velocity.cross(Vec3::Y).normalize_or_zero();
        ball.velocity = (side + Vec3::Y * 0.65).normalize() * ball.velocity.length();
        ball.gravity = 12.;
        true
    }
}

impl Ball {
    pub(crate) fn valid_lock(&self) -> bool {
        self.lock.is_none_or(|lock| {
            lock.distance.is_finite() && lock.challenge.is_none_or(|n| n < RESPONSE_COUNT)
        })
    }

    pub(super) fn guide(&mut self, players: &[Player], random: &mut Random) {
        let Some(mut lock) = self.lock.take() else {
            return;
        };
        let Some(p) = players
            .iter()
            .find(|p| p.id == lock.target && p.hp > 0 && p.team != self.shot.team)
        else {
            return;
        };
        let offset = chest(p) - self.position;
        let distance = offset.length();
        let dot = self.velocity.dot(offset);
        let angle = self.velocity.cross(offset).length().atan2(dot);
        if dot <= 0. || (distance > lock.distance && angle > 38_f32.to_radians()) {
            return;
        }
        lock.distance = distance;
        if lock.challenge.is_none() && distance <= 24. {
            lock.challenge = Some(random.range(0, RESPONSE_COUNT as u32 - 1) as usize);
        }
        let turn = (f64::from(angle) * (1. - (-8. * DT).exp())).min(2.45 * DT);
        let mut speed = f64::from(self.velocity.length());
        if speed > 17. {
            speed = (speed - 10. * DT).max(17.);
        }
        speed = (speed * (-0.52 * turn).exp()).max(9.);
        let fraction = turn as f32 / angle.max(0.00001);
        self.velocity = self
            .velocity
            .normalize()
            .slerp(offset.normalize(), fraction)
            * speed as f32;
        self.lock = Some(lock);
    }
}
