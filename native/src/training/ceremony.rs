//! Offline victory stage from Player/ceremony.gd, in stage-local coordinates.
use crate::{player::Player, view::Camera};
use glam::{Mat4, Quat, Vec3, vec3};
use std::cmp::Reverse;
use std::f32::consts::PI;

pub struct Ceremony {
    pub team: usize,
    pub winners: Vec<Player>,
    pub time: f32,
}

impl Ceremony {
    pub(super) fn new(team: usize, players: &[Player]) -> Option<Self> {
        let mut winners: Vec<_> = players.iter().filter(|p| p.team as usize == team).collect();
        if winners.is_empty() {
            return None;
        }
        winners.sort_by_key(|p| (Reverse(p.kills), p.deaths));
        winners.truncate(5);
        let even = winners.len().is_multiple_of(2);
        let winners = winners
            .into_iter()
            .enumerate()
            .map(|(i, p)| {
                let side: f32 = if even {
                    [-0.5, 0.5, -1.5, 1.5][i]
                } else {
                    [0., -1., 1., -2., 2.][i]
                };
                let at = vec3(side * (1.12 + 0.11 * side.abs()), 0., -side.abs() * 0.63);
                // The final kit and statistics stay on display even for eliminated players.
                let mut shown = Player::new(p.id, p.team, at, PI + side * 0.12);
                shown.nick.clone_from(&p.nick);
                shown.kills = p.kills;
                shown.deaths = p.deaths;
                shown.guns = p.guns.clone();
                shown.guns.respawn();
                shown.hand.kind = p.hand.kind;
                shown
            })
            .collect();
        Some(Self {
            team,
            winners,
            time: 0.,
        })
    }

    pub(super) fn advance(&mut self, dt: f32) -> Camera {
        self.time += dt;
        let t = 1. - (1. - (self.time / 1.35).min(1.)).powi(3);
        let eye = vec3(0.65, 0.28, 7.7).lerp(vec3(0., 0.62, 4.7), t);
        let pose = Mat4::look_at_rh(eye, Vec3::Y * 0.96, Vec3::Y).inverse();
        Camera {
            eye,
            orientation: Quat::from_mat4(&pose),
            fov: 43.,
        }
    }
}
