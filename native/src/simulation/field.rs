//! Deployable collision bodies, sentry fire and healing from Snowballs/field.gd.
use super::{Event, Simulation, guided::chest};
use crate::{
    DT,
    arena::{Arena, Block, Shape, Surface},
    player::{HULL_RADIUS, Player},
    throws::{Ball, Collider, Contact, Kind, LIFETIME, Launcher, Shot},
    weapons::Gadget,
};
use glam::{Vec3, Vec3Swizzles, vec3};
use std::f32::consts::TAU;

const RANGE: f32 = 25.;

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Unit {
    pub id: u64,
    pub gadget: Gadget,
    pub owner: i32,
    pub team: u8,
    pub position: Vec3,
    pub yaw: f32,
    pub hp: u8,
    pub life: f64,
    cooldown: f64,
}

impl Unit {
    fn build(self, arena: &mut Arena) {
        let surface = Surface::Placed(self.id);
        let point = self.position;
        // The doorway is centred at local +Z, facing the player who placed the pod.
        let fort = self.gadget == Gadget::Fort;
        if fort {
            for i in 0..14 {
                let yaw = self.yaw + 0.48 + (TAU - 0.96) * (i as f32 + 0.5) / 14.;
                let (s, c) = yaw.sin_cos();
                let center = point + vec3(s * 1.92, 1., c * 1.92);
                arena.blocks.push(Block {
                    shape: Shape::Wall(yaw),
                    ..Block::solid(center, vec3(0.79, 2.01, 0.31), surface)
                });
            }
        }
        let cylinders: &[(f32, f32, f32)] = if fort {
            &[(1.88, 0.41, 2.205), (1.47, 0.34, 2.55), (0.91, 0.22, 2.83)]
        } else {
            &[(0.39, 0.39, 0.195), (0.32, 0.63, 0.695)]
        };
        for &(radius, height, y) in cylinders {
            arena.blocks.push(Block {
                shape: Shape::Cylinder,
                ..Block::solid(
                    point + Vec3::Y * y,
                    vec3(radius * 2., height, radius * 2.),
                    surface,
                )
            });
        }
        arena.units.push(self);
    }

    fn heal(self, players: &mut [Player]) {
        for p in players {
            let d = p.position - self.position;
            if p.team == self.team
                && p.hp > 0
                && (-0.2..1.6).contains(&d.y)
                && d.xz().length_squared() < 2.8
            {
                p.hp = (p.hp + 5).min(100);
            }
        }
    }

    fn track(&mut self, sim: &mut Simulation, arena: &Arena, players: &[Player]) {
        let origin = self.position + Vec3::Y * 0.74;
        let mut closest = RANGE;
        let mut aim = Vec3::ZERO;
        for p in players {
            if p.hp == 0 || p.team == self.team || p.shield > 0. {
                continue;
            }
            let goal = chest(p);
            let d = origin.distance(goal);
            if d >= closest
                || sim.obscured(origin, goal)
                || arena
                    .ray_ignoring(origin, goal, false, Some(self.id))
                    .is_some()
            {
                continue;
            }
            closest = d;
            aim = goal - origin;
        }
        if aim.length_squared() < 1e-10 {
            self.cooldown = 0.15;
            return;
        }
        self.cooldown = 0.25;
        self.yaw = (-aim.x).atan2(-aim.z);
        sim.balls.push(Ball {
            launcher: Launcher::Turret(self.id),
            shot: Shot {
                owner: self.owner,
                team: self.team,
                kind: Kind::Snow,
            },
            position: origin,
            velocity: aim.normalize() * 300.,
            gravity: 0.,
            power: 4,
            remaining: LIFETIME,
            rewind: 0,
            rebounds: 0,
            lock: None,
        });
    }
}

impl Arena {
    pub(crate) fn read_units(&mut self, units: Vec<Unit>) {
        if units.len() == self.units.len()
            && self.units.iter().zip(&units).all(|(a, b)| {
                a.id == b.id && a.position == b.position && a.yaw == b.yaw && a.gadget == b.gadget
            })
        {
            self.units = units;
            return;
        }
        self.blocks
            .retain(|b| !matches!(b.surface, Some(Surface::Placed(_))));
        self.units.clear();
        for u in units {
            u.build(self);
        }
    }

    fn remove_unit(&mut self, index: usize) {
        let removed = self.units.remove(index);
        self.blocks
            .retain(|b| b.surface != Some(Surface::Placed(removed.id)));
    }

    pub(super) fn damage_unit(&mut self, id: u64, team: u8, amount: u8) {
        let Some(index) = self
            .units
            .iter()
            .position(|u| u.id == id && u.gadget == Gadget::Turret && u.team != team)
        else {
            return;
        };
        let u = &mut self.units[index];
        u.hp = u.hp.saturating_sub(amount);
        if u.hp == 0 {
            self.remove_unit(index);
        }
    }

    fn supported(&self, point: Vec3, radius: f32) -> bool {
        (0..8).all(|i| {
            let at = point + Vec3::X.rotate_y(i as f32 * TAU / 8.) * radius;
            self.ray(at + Vec3::Y * 0.18, at - Vec3::Y * 0.21, false)
                .is_some_and(|r| r.normal.y >= 0.94 && !matches!(r.surface, Surface::Placed(_)))
        })
    }

    fn clear_for(&self, gadget: Gadget, point: Vec3, players: &[Player]) -> bool {
        let fort = gadget == Gadget::Fort;
        let (radius, height) = if fort { (2.16, 2.8) } else { (0.48, 0.88) };
        let base = point + Vec3::Y * 0.16;
        let margin = vec3(radius, 0., radius);
        if !self.supported(point, radius)
            || self
                .candidates(base - margin, base + margin + Vec3::Y * height)
                .any(|b| b.surface.is_some() && b.overlaps_probe(base, radius, height))
        {
            return false;
        }
        // Character colliders are upright capsules, with a special exception for
        // players already inside the fort's open interior.
        !players.iter().any(|p| {
            if p.hp == 0 || (fort && p.position.distance_squared(point) < 1.25 * 1.25) {
                return false;
            }
            let delta = p.position - base;
            let gap_y = (delta.y + HULL_RADIUS - height)
                .max(HULL_RADIUS - delta.y - p.pose().height)
                .max(0.);
            let gap_xz = (delta.xz().length() - radius).max(0.);
            gap_y * gap_y + gap_xz * gap_xz <= HULL_RADIUS * HULL_RADIUS
        })
    }
}

impl Simulation {
    pub(super) fn place(
        &mut self,
        arena: &mut Arena,
        players: &mut [Player],
        owner: i32,
        gadget: Gadget,
        hit: Contact,
    ) {
        if hit.normal.y < 0.94
            || !matches!(
                hit.collider,
                Collider::Terrain(
                    Surface::Snow | Surface::Ice | Surface::Soft | Surface::Timber(_)
                )
            )
        {
            return;
        }
        let Some(index) = players.iter().position(|p| p.id == owner) else {
            return;
        };
        let p = &players[index];
        if p.guns.gadget != Some(gadget) || p.guns.charges == 0 {
            return;
        }
        if gadget == Gadget::Turret {
            let mut count = 0;
            for u in &arena.units {
                if u.gadget != gadget {
                    continue;
                }
                if u.owner == owner {
                    return;
                }
                if u.team == p.team {
                    count += 1;
                }
            }
            if count >= 3 {
                return;
            }
        }
        if !arena.clear_for(gadget, hit.point, players) {
            return;
        }
        let back = p.position - hit.point;
        let yaw = if back.length_squared() > 0.001 {
            back.x.atan2(back.z)
        } else {
            p.yaw
        };
        self.serial += 1;
        Unit {
            id: self.serial,
            gadget,
            owner,
            team: p.team,
            position: hit.point,
            yaw,
            hp: 100,
            life: 15.,
            cooldown: 0.45,
        }
        .build(arena);
        players[index].guns.charges -= 1;
    }

    pub(super) fn field_tick(&mut self, arena: &mut Arena, players: &mut [Player]) {
        let mut i = 0;
        while i < arena.units.len() {
            let mut u = arena.units[i];
            u.life -= DT;
            if u.life <= 0. || !players.iter().any(|p| p.id == u.owner && p.team == u.team) {
                arena.remove_unit(i);
                continue;
            }
            u.cooldown -= DT;
            if u.cooldown <= 0. {
                if u.gadget == Gadget::Fort {
                    u.cooldown = 0.5;
                    u.heal(players);
                } else {
                    u.track(self, arena, players);
                }
            }
            arena.units[i] = u;
            i += 1;
        }
    }

    pub(super) fn rocket_jump(&mut self, players: &mut [Player], owner: i32, hit: Contact) {
        if hit.normal.y <= 0.55 {
            return;
        }
        let Some(p) = players.iter_mut().find(|p| p.id == owner && p.hp > 0) else {
            return;
        };
        let delta = p.position - hit.point;
        if delta.length_squared() < 2.4 * 2.4 && delta.y >= -0.2 {
            p.velocity.y = p.velocity.y.max(16.);
            p.velocity += vec3(delta.x, 0., delta.z).clamp_length_max(1.) * 7.;
            self.events.push(Event::RocketJump(owner));
        }
    }
}
