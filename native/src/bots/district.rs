//! District goals, pad approaches and elevated steering from Bots/coach.gd.
use super::{Coach, MatchView, Mind, Steering};
use crate::{
    movement::{Motion, Movement},
    player::Player,
    training::assault::Phase,
};
use glam::{Vec3, Vec3Swizzles, vec3};
use std::f32::consts::PI;

#[derive(Default)]
pub(super) struct Tactics {
    pub phase: Option<Phase>,
    site: Option<Vec3>,
    until: u32,
    pad: Option<Vec3>,
    next_pad: u32,
    next_wire: u32,
    in_transit: bool,
    alternate: bool,
    maneuver: u32,
    slide_until: u32,
    bridge: Option<usize>,
    across: f32,
    cross_until: u32,
    detour: Vec3,
    detour_until: u32,
}

impl Tactics {
    pub fn new(p: &Player, maneuver: u32) -> Self {
        Self {
            alternate: p.id % 2 == 0,
            maneuver,
            ..Default::default()
        }
    }
}

impl Coach {
    pub(super) fn district_goal(
        &mut self,
        mind: &mut Mind,
        world: &MatchView<'_>,
        p: &Player,
        motion: &Motion,
    ) -> Vec3 {
        let map = world.arena.district.as_ref().unwrap();
        let zones = &map.current().zones;
        let assault = world.rules.assault.as_ref().unwrap();
        let tick = world.tick;
        let route = &mut mind.route;
        let t = &mut mind.tactics;
        // A bot's flank depends on bot join order, independent of deaths,
        // human teammates and which team is taking the sector.
        let rank = world
            .players
            .iter()
            .filter(|mate| mate.team == p.team && mate.id < 0 && mate.id > p.id)
            .count();
        let mut index = (rank + p.team as usize) % zones.len();
        if rank == 0 {
            let gap = assault.sites[0].progress - assault.sites[1].progress;
            if gap.abs() > 0.30 {
                index = usize::from((gap > 0.) == (p.team as usize == assault.taking()));
            } else if let Some(previous) = zones.iter().position(|z| Some(z.center) == t.site) {
                index = previous;
            }
        }
        let zone = zones[index];
        if t.site != Some(zone.center) {
            t.site = Some(zone.center);
            t.until = 0;
            t.pad = None;
            route.avoid_until = 0;
            route.retries = 0;
            route.planned = false;
        }
        if motion.transit.flight > 0 || motion.transit.ride.is_some() {
            t.pad = None;
            t.until = 0;
            return route.goal;
        }
        if let Some(pad) = t.pad {
            if route.retries < 2 && tick < t.until && p.position.y <= 1. {
                return pad;
            }
            t.pad = None;
            t.until = 0;
        }
        if tick < t.until && !route.holding && route.retries < 2 {
            return route.goal;
        }
        route.retries = 0;
        let inside = zone.contains(p.position);
        let mut anchor = zone.center;
        if inside
            && let Some(target) = mind.target
            && let Some(foe) = world.players.iter().find(|f| f.id == target.id)
            && zone.contains(foe.position)
        {
            anchor = anchor.lerp(foe.position, 0.55);
        }
        let (sin, cos) = self.random.signed(std::f64::consts::PI).sin_cos();
        let mark = anchor + vec3(cos, 0., sin) * zone.size * 0.5 * if inside { 0.66 } else { 0.47 };
        let goal = self.grid.nearest(mark);
        t.until = tick + self.random.range(132, 244);
        if tick >= t.next_pad && p.position.y < 1. && (inside || rank.is_multiple_of(2)) {
            t.next_pad = tick + self.random.range(370, 630);
            let mut best = f32::INFINITY;
            for pad in &world.arena.transit.pads {
                let Some(landing) = pad.landing else { continue };
                if pad.section != map.active
                    || pad.origin.y > 1.
                    || !zone.contains(landing)
                    || !self.grid.clear(pad.origin.xz().round().as_ivec2())
                {
                    continue;
                }
                let cost = p.position.distance(pad.origin)
                    + landing.distance(anchor) * 0.32
                    + (self.random.signed(4.) + 4.);
                if cost < best {
                    best = cost;
                    t.pad = Some(pad.origin);
                }
            }
            if let Some(pad) = t.pad {
                t.until = tick + ((best * 13.) as u32).clamp(200, 680);
                return pad;
            }
        }
        vec3(goal.x as f32, 0., goal.y as f32)
    }

    pub(super) fn district_move(
        &mut self,
        mind: &mut Mind,
        world: &MatchView<'_>,
        p: &Player,
        motion: &Motion,
        steering: Steering,
        aiming: bool,
    ) -> (Vec3, Movement) {
        let tick = world.tick;
        let arena = world.arena;
        let route = &mut mind.route;
        let t = &mut mind.tactics;
        if motion.transit.flight > 0 || motion.transit.ride.is_some() {
            t.in_transit = true;
            route.last_move = tick;
            return (Vec3::ZERO, Movement::default());
        }
        if t.in_transit || motion.landed {
            t.in_transit = false;
            route.planned = false;
            route.last_move = tick;
            t.pad = None;
        }
        let mut input = Movement::default();
        if motion.grounded
            && tick >= t.next_wire
            && motion.transit.ride_delay <= 0.
            && arena.transit.near_line(p.position).is_some()
        {
            t.next_wire = tick + 540;
            input.board = true;
            return (Vec3::ZERO, input);
        }

        let mut walk = steering.walk;
        let clear = |delta| arena.sweep(p.position, p.pose().height, delta).is_none();
        if motion.grounded && p.position.y > 1.5 {
            // The navigation grid represents the ground below the deck. Use
            // the actual supporting collider and commit to the exit across it.
            if let Some(bridge) = motion.bridge {
                let pose = arena.pieces[bridge].pose;
                let local = pose.inverse();
                if tick >= t.cross_until || t.bridge != Some(bridge) {
                    t.bridge = Some(bridge);
                    t.across = if local.transform_point3(route.goal).x >= 0. {
                        1.
                    } else {
                        -1.
                    };
                    t.cross_until = tick + 75;
                }
                t.detour = pose.x_axis.truncate() * t.across;
                t.detour_until = tick + 15;
                input.run = true;
                let offset = local.transform_point3(p.position).z;
                return (
                    (t.detour - pose.z_axis.truncate() * offset).normalize_or_zero(),
                    input,
                );
            }
            walk = (route.goal - p.position).with_y(0.).normalize_or_zero();
            if tick >= t.detour_until && !clear(walk * 1.35) {
                for angle in [0.65, -0.65, 1.3, -1.3, 1.95, -1.95, 2.6, -2.6, PI] {
                    let way = walk.rotate_y(angle);
                    if clear(way * 2.) {
                        t.detour = way;
                        t.detour_until = tick + 19;
                        break;
                    }
                }
            }
            if tick < t.detour_until {
                input.run = steering.run;
                return (t.detour, input);
            }
        }
        input.run = steering.run;
        input.jump = steering.jump;
        if tick < t.slide_until {
            input.duck = true;
        } else if motion.grounded
            && tick >= t.maneuver
            && walk.length() > 0.8
            && p.velocity.length() > 5.6
        {
            let forward = walk.normalize();
            if clear(forward * 2.7) {
                t.maneuver = tick + self.random.range(78, 154);
                if (aiming || t.alternate) && motion.dash_cooldown == 0 {
                    input.jump = true;
                    input.dash_pressed = clear(forward * 6.);
                } else {
                    t.slide_until = tick + 22;
                    input.duck = true;
                }
                t.alternate = !t.alternate;
            }
        }
        (walk, input)
    }
}
