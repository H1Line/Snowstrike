//! Remote poses share a jitter buffer. The authoritative simulation never
//! moves its collision bodies to these interpolated positions.
use crate::{HZ, player::Player};
use glam::Vec3;
use std::{
    collections::{HashMap, VecDeque},
    f32::consts::{PI, TAU},
};

#[derive(Clone, Copy)]
struct Pose {
    tick: f64,
    feet: Vec3,
    velocity: Vec3,
    yaw: f32,
    pitch: f32,
    alive: bool,
    warp: u32,
}

impl Pose {
    fn new(tick: u32, p: &Player) -> Self {
        Self {
            tick: f64::from(tick),
            feet: p.position,
            velocity: p.velocity,
            yaw: p.yaw,
            pitch: p.pitch,
            alive: p.hp > 0,
            warp: p.warp_count,
        }
    }

    fn lerp(self, b: Self, weight: f32) -> Self {
        let angle = (b.yaw - self.yaw + PI).rem_euclid(TAU) - PI;
        Self {
            feet: self.feet.lerp(b.feet, weight),
            velocity: self.velocity.lerp(b.velocity, weight),
            yaw: self.yaw + angle * weight,
            pitch: self.pitch + (b.pitch - self.pitch) * weight,
            ..self
        }
    }
}

#[derive(Default)]
pub(super) struct Playback {
    pub last: Option<u32>,
    arrival: u32,
    pub tick: f64,
    jitter: f64,
    poses: HashMap<i32, VecDeque<Pose>>,
}

impl Playback {
    pub fn record(&mut self, players: &[Player], stamp: u32, arrival: u32, reset: bool) {
        if let Some(last) = self.last
            && !reset
        {
            let variation = f64::from((arrival - self.arrival).abs_diff(stamp - last));
            let w = if variation > self.jitter { 0.24 } else { 0.035 };
            self.jitter += ((variation * 1.5).min(5.) - self.jitter) * w;
        } else {
            self.jitter = 0.;
            self.tick = f64::from(stamp) - 3.;
            self.poses.clear();
        }
        self.arrival = arrival;
        self.last = Some(stamp);
        self.poses
            .retain(|id, _| players.iter().any(|p| p.id == *id));
        for p in players {
            let track = self.poses.entry(p.id).or_default();
            if track
                .back()
                .is_some_and(|last| last.warp != p.warp_count || (!last.alive && p.hp > 0))
            {
                track.clear();
            }
            if track.len() == 24 {
                track.pop_front();
            }
            track.push_back(Pose::new(stamp, p));
        }
    }

    pub fn advance(&mut self, players: &mut [Player], dt: f32) {
        let Some(last) = self.last else { return };
        let target = f64::from(last) - 3. - self.jitter;
        let speed = (1. + (target - self.tick) * 0.035).clamp(0.91, 1.12);
        self.tick = (self.tick + f64::from(dt) * f64::from(HZ) * speed)
            .clamp(target - 6., f64::from(last) + 3.);
        for p in players {
            let Some(track) = self.poses.get_mut(&p.id) else {
                continue;
            };
            while track.len() > 2 && track[1].tick <= self.tick {
                track.pop_front();
            }
            let mut a = track[0];
            if self.tick > a.tick {
                if let Some(b) = track.get(1)
                    && self.tick <= b.tick
                {
                    a = a.lerp(
                        *b,
                        ((self.tick - a.tick) / (b.tick - a.tick).max(1.)) as f32,
                    );
                } else {
                    a = *track.back().unwrap();
                    let lead = (self.tick - a.tick).clamp(0., 3.) as f32 / HZ as f32;
                    a.feet += (a.velocity * lead).clamp_length_max(0.65);
                }
            }
            p.position = a.feet;
            p.velocity = a.velocity;
            p.yaw = a.yaw;
            p.pitch = a.pitch;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_turn_bounded_coasting_warp_and_respawn() {
        let mut clock = Playback::default();
        let mut players = [Player::new(8, 1, Vec3::ZERO, PI - 0.1)];
        clock.record(&players, 40, 0, true);
        players[0].yaw = -PI + 0.1;
        players[0].position.x = 2.;
        players[0].velocity.x = 40.;
        clock.record(&players, 42, 2, false);
        clock.tick = 41.;
        clock.advance(&mut players, 0.);
        assert!((players[0].yaw - PI).abs() < 1e-5);
        assert_eq!(players[0].position.x, 1.);
        clock.advance(&mut players, 1.);
        assert_eq!(clock.tick, 45.);
        assert_eq!(players[0].position.x, 2.65);
        players[0].warp_count += 1;
        players[0].position.x = -12.;
        clock.record(&players, 44, 8, false);
        assert_eq!(clock.jitter, 1.2);
        assert_eq!(clock.poses[&8].len(), 1);
        players[0].hp = 0;
        clock.record(&players, 46, 10, false);
        players[0].hp = 100;
        clock.record(&players, 48, 12, false);
        assert_eq!(clock.poses[&8].len(), 1);
        clock.record(&[], 50, 14, false);
        assert!(clock.poses.is_empty());
    }
}
