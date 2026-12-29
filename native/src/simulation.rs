//! Resolve active projectiles in launch order, as in Snowballs/simulation.gd.
mod field;
mod guided;
pub use field::Unit;
pub(crate) use guided::Lock;
pub use guided::{RESPONSE_COUNT, Warning};

use crate::{
    DT,
    arena::{
        Arena, Surface,
        outskirts::{HALF, Outskirts},
    },
    movement::{GRAVITY, Motion, Movement},
    player::{HULL_RADIUS, Player, Trigger},
    random::Random,
    throws::{Ball, Collider, Contact, Flight, Kind, LIFETIME, Launcher, Shot},
    weapons::{Gadget, Gun},
};
use glam::{Vec3, vec3};

pub const BLAST_RADIUS: f32 = 5.;

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum Event {
    Impact {
        contact: Contact,
        kind: Kind,
        melee: bool,
    },
    Hurt {
        target: i32,
        owner: i32,
        amount: u8,
        head: bool,
        lethal: bool,
        fall: bool,
    },
    Warp(i32),
    RocketJump(i32),
    TimberDestroyed {
        owner: i32,
        team: u8,
    },
    Salvo {
        center: Vec3,
        team: u8,
    },
    Horn,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Cloud {
    pub center: Vec3,
    pub remaining: f64,
}

pub struct Simulation {
    pub balls: Vec<Ball>,
    pub clouds: Vec<Cloud>,
    pub events: Vec<Event>,
    next: Vec<Ball>,
    random: Random,
    serial: u64,
}

impl Default for Simulation {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Simulation {
    pub fn new(seed: u64) -> Self {
        Self {
            balls: Vec::new(),
            clouds: Vec::new(),
            events: Vec::new(),
            next: Vec::new(),
            random: Random::new(seed),
            serial: 0,
        }
    }

    pub fn launch(&mut self, arena: &Arena, players: &mut [Player], i: usize, fire: Trigger) {
        let before = self.balls.len();
        players[i].fire(fire, &mut self.random, &mut self.balls);
        if self.balls.len() > before && self.balls[before].launcher == Launcher::Gun(Gun::Guided) {
            self.acquire(arena, players, before);
        }
    }

    pub fn obscured(&self, start: Vec3, end: Vec3) -> bool {
        let delta = end - start;
        self.clouds.iter().any(|cloud| {
            let t = (cloud.center - start).dot(delta) / delta.length_squared().max(1e-10);
            let closest = start + delta * t.clamp(0., 1.);
            closest.distance_squared(cloud.center) <= BLAST_RADIUS * BLAST_RADIUS
        })
    }

    pub fn hurt(&mut self, p: &mut Player, amount: u8, owner: i32, head: bool) {
        self.damage(p, amount, owner, head, false);
    }

    fn damage(&mut self, p: &mut Player, amount: u8, owner: i32, head: bool, fall: bool) {
        if p.hp == 0 || amount == 0 {
            return;
        }
        let amount = amount.min(p.hp);
        p.take_damage(amount);
        self.events.push(Event::Hurt {
            target: p.id,
            owner,
            amount,
            head,
            fall,
            lethal: p.hp == 0,
        });
    }

    fn affect(&mut self, p: &mut Player, shot: Shot, power: u8, head: bool) {
        if p.hp == 0 {
            return;
        }
        if shot.kind == Kind::Healing {
            if p.team == shot.team {
                p.begin_recovery();
            }
            return;
        }
        if p.team == shot.team || p.shield > 0. {
            return;
        }
        match shot.kind {
            Kind::Lemon => {
                p.lemon = 4.1;
                p.lemon_owner = shot.owner;
            }
            Kind::Frost => p.cold = (p.cold + 2.4).min(4.),
            _ => {}
        }
        self.hurt(p, shot.kind.damage(power, p.hp), shot.owner, head);
    }

    fn detonate(&mut self, arena: &Arena, players: &mut [Player], ball: Ball, hit: Contact) {
        let point = hit.point + hit.normal * 0.045;
        let shot = ball.shot;
        if shot.kind == Kind::Smoke {
            self.clouds.push(Cloud {
                center: point,
                remaining: 3.2,
            });
            return;
        }
        let (radius, damage) = if shot.kind == Kind::Shard {
            (1.15, 12)
        } else {
            (BLAST_RADIUS, 50)
        };
        for p in players {
            if p.hp == 0 || p.team == shot.team {
                continue;
            }
            let mut closest = p.position;
            closest.y = point.y.clamp(closest.y, p.eye().y);
            let chest = p.position + Vec3::Y * (p.pose().height * 0.61);
            if closest.distance_squared(point) <= radius * radius
                && arena.ray(point, chest, false).is_none()
            {
                self.affect(
                    p,
                    Shot {
                        kind: Kind::Snow,
                        ..shot
                    },
                    damage,
                    false,
                );
            }
        }
        if shot.kind == Kind::Frag {
            for i in 0..8 {
                let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                let (speed, lift) = if i % 2 == 0 { (3.1, 5.) } else { (2.4, 5.6) };
                self.next.push(Ball {
                    launcher: Launcher::Hand,
                    shot: Shot {
                        kind: Kind::Shard,
                        ..shot
                    },
                    position: point,
                    velocity: vec3(c * speed, lift, -s * speed),
                    gravity: 20.,
                    power: 12,
                    remaining: LIFETIME,
                    rewind: 0,
                    rebounds: 0,
                    lock: None,
                });
            }
        }
    }

    fn transfer(&mut self, arena: &Arena, players: &mut [Player], owner: i32, hit: Contact) {
        let Some(i) = players.iter().position(|p| p.id == owner && p.hp > 0) else {
            return;
        };
        let fits = |index: usize, at: Vec3, other: Option<usize>| {
            let height = players[index].pose().height;
            if arena.district.as_ref().is_some_and(|d| !d.within(at))
                || (arena.outskirts.is_some() && at.x.abs().max(at.z.abs()) > HALF)
                || !arena.fits(at, height)
            {
                return false;
            }
            players.iter().enumerate().all(|(j, p)| {
                if j == index || Some(j) == other {
                    return true;
                }
                let d = p.position - at - Vec3::Y * 0.025;
                let dy = (d.y + 2. * HULL_RADIUS - height)
                    .max(2. * HULL_RADIUS - d.y - p.pose().height)
                    .max(0.);
                vec3(d.x, dy, d.z).length() >= 2. * HULL_RADIUS
            })
        };
        let destination = if let Collider::Player { id, .. } = hit.collider {
            let Some(j) = players.iter().position(|p| p.id == id) else {
                return;
            };
            let (a, b) = (players[i].position, players[j].position);
            if !fits(i, b, Some(j)) || !fits(j, a, Some(i)) {
                return;
            }
            players[j].warp(a);
            self.events.push(Event::Warp(id));
            b
        } else {
            if hit.normal == Vec3::ZERO {
                return;
            }
            let half = players[i].pose().height * 0.5;
            let support = HULL_RADIUS + hit.normal.y.abs() * (half - HULL_RADIUS);
            let near = hit.point + hit.normal * (support + 0.065) - Vec3::Y * half;
            if fits(i, near, None) {
                near
            } else {
                let above = hit.point + hit.normal * (HULL_RADIUS + 0.08) + Vec3::Y * 0.05;
                if hit.normal.y < 0. || !fits(i, above, None) {
                    return;
                }
                above
            }
        };
        players[i].warp(destination);
        self.events.push(Event::Warp(owner));
    }

    /// Events belong to one tick. Move and equip all players before stepping.
    pub fn step(&mut self, arena: &mut Arena, players: &mut [Player]) {
        self.events.clear();
        for p in &mut *players {
            self.effects(p, arena);
        }
        self.fly(arena, players);
    }

    pub(crate) fn move_player(
        &mut self,
        p: &mut Player,
        motion: &mut Motion,
        arena: &Arena,
        input: Movement,
    ) {
        let prior = p.position;
        motion.tick(p, arena, input);
        let exposure = if let Some(district) = &arena.district {
            district.restrict(p, motion, prior);
            district.outside(p.position).then_some(10)
        } else if let Some(level) = &arena.outskirts {
            p.position = Outskirts::restrict(p.position);
            let fall = f64::from(motion.landing_speed).powi(2) / (2. * f64::from(GRAVITY));
            if fall > 6. {
                self.damage(p, ((fall - 6.) * 7.).ceil() as u8, 0, false, true);
                if p.hp == 0 {
                    return;
                }
            }
            level
                .storm
                .outside(p.position)
                .then(|| level.storm.damage() as u8)
        } else {
            return;
        };
        if let Some(amount) = exposure {
            if p.outside_ticks.is_multiple_of(crate::HZ) {
                self.hurt(p, amount, 0, false);
            }
            p.outside_ticks += 1;
        } else {
            p.outside_ticks = 0;
        }
    }

    pub(crate) fn effects(&mut self, p: &mut Player, arena: &Arena) {
        if p.hp > 0
            && let Some(owner) = p.step_effects()
        {
            self.hurt(p, 3, owner, false);
        }
        if arena.district.is_none() && arena.outskirts.is_none() && p.position.y < -6. {
            self.hurt(p, 100, 0, false);
        }
    }

    // The basic kit includes the icicle in slot four. Its sweep happens before
    // this tick's history is recorded and never creates a flying projectile.
    pub(crate) fn strike(&mut self, arena: &mut Arena, players: &mut [Player], i: usize) {
        let p = &mut players[i];
        if p.hp == 0 || p.hand.cooldown > 0. {
            return;
        }
        p.shield = 0.;
        p.hand.cooldown = 0.55;
        p.hand.shots += 1;
        let shot = Shot {
            owner: p.id,
            team: p.team,
            kind: Kind::Snow,
        };
        let start = p.eye();
        let end = start + p.direction() * 2.1;
        let age = if p.view_age > 0 {
            p.view_age.min(18)
        } else {
            (f64::from(p.ping_ms) * 0.03).round().min(5.) as u8
        };
        if let Some(hit) = shot.contact(
            arena,
            players,
            start,
            end,
            age.checked_sub(1).map(usize::from),
        ) {
            self.events.push(Event::Impact {
                contact: hit,
                kind: Kind::Ice,
                melee: true,
            });
            if let Collider::Player { id, .. } = hit.collider
                && let Some(p) = players.iter_mut().find(|p| p.id == id)
            {
                self.affect(p, shot, 35, false);
            } else if let Collider::Terrain(Surface::Timber(key)) = hit.collider {
                self.damage_timber(arena, key, 35, shot.owner);
            } else if let Collider::Terrain(Surface::Placed(id)) = hit.collider {
                arena.damage_unit(id, shot.team, 35);
            }
        }
    }

    pub(crate) fn damage_timber(
        &mut self,
        arena: &mut Arena,
        key: crate::arena::timber::Key,
        power: u8,
        owner: i32,
    ) {
        if let Some(level) = &mut arena.outskirts
            && let Some(team) = level.timber.damage(key, power)
        {
            self.events.push(Event::TimberDestroyed { owner, team });
        }
    }

    pub(crate) fn fly(&mut self, arena: &mut Arena, players: &mut [Player]) {
        self.field_tick(arena, players);
        for p in &mut *players {
            p.record_pose();
        }
        self.clouds.retain_mut(|cloud| {
            cloud.remaining -= DT;
            cloud.remaining > 0.
        });
        // Balls created by a detonation start moving on the following tick.
        let mut current = std::mem::take(&mut self.balls);
        for mut ball in current.drain(..) {
            let shot = ball.shot;
            if !players.iter().any(|p| p.id == shot.owner) {
                continue;
            }
            if ball.lock.is_some() {
                ball.guide(players, &mut self.random);
            }
            let hit = match ball.step(arena, players) {
                Flight::Expired => continue,
                Flight::Flying => {
                    self.next.push(ball);
                    continue;
                }
                Flight::Impact(hit) => hit,
            };
            self.events.push(Event::Impact {
                contact: hit,
                kind: shot.kind,
                melee: false,
            });
            if let Launcher::Gadget(gadget) = ball.launcher {
                if gadget == Gadget::Rocket {
                    self.rocket_jump(players, shot.owner, hit);
                } else {
                    self.place(arena, players, shot.owner, gadget, hit);
                    continue;
                }
            }
            if shot.kind.is_grenade() || shot.kind == Kind::Shard {
                if shot.kind != Kind::Smoke
                    && let Collider::Terrain(Surface::Timber(key)) = hit.collider
                {
                    self.damage_timber(
                        arena,
                        key,
                        if shot.kind == Kind::Shard { 12 } else { 50 },
                        shot.owner,
                    );
                }
                self.detonate(arena, players, ball, hit);
                continue;
            }
            if shot.kind == Kind::Transfer {
                self.transfer(arena, players, shot.owner, hit);
                continue;
            }
            if ball.rebounds > 0 && hit.normal != Vec3::ZERO {
                ball.rebounds -= 1;
                ball.lock = None;
                ball.position = hit.point + hit.normal * 0.035;
                ball.velocity = ball.velocity.reflect(hit.normal.normalize()) * 0.82;
                self.next.push(ball);
            }
            if let Collider::Terrain(Surface::Timber(key)) = hit.collider {
                self.damage_timber(arena, key, ball.power, shot.owner);
                continue;
            }
            if let Collider::Terrain(Surface::Placed(id)) = hit.collider {
                arena.damage_unit(id, shot.team, ball.power);
                continue;
            }
            if let Collider::Player { id, head } = hit.collider
                && let Some(p) = players.iter_mut().find(|p| p.id == id)
            {
                self.affect(p, shot, ball.power, head);
            }
            if ball.launcher == Launcher::Gun(Gun::Lobber) {
                let origin = hit.point + hit.normal * 0.06;
                for p in &mut *players {
                    if matches!(hit.collider, Collider::Player { id, .. } if id == p.id) {
                        continue;
                    }
                    let distance = f64::from(p.eye().distance(hit.point));
                    if distance < 3.6 && arena.ray(origin, p.eye(), false).is_none() {
                        let power = (f64::from(ball.power) * (1. - distance / 3.6)).round();
                        self.affect(p, shot, power as u8, false);
                    }
                }
            }
        }
        self.balls = std::mem::replace(&mut self.next, current);
    }
}
