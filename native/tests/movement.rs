use glam::{Vec2, Vec3, vec2, vec3};
use snowstrike::{
    arena::{Arena, Block, Surface},
    movement::{Motion, Movement},
    player::Player,
};

struct Course {
    arena: Arena,
    p: Player,
    m: Motion,
}

impl Course {
    fn new(surface: Surface) -> Self {
        let mut arena = Arena::default();
        arena.blocks.push(Block::solid(
            vec3(0., -1., 0.),
            vec3(80., 2., 160.),
            surface,
        ));
        Self {
            arena,
            p: Player::new(1, 0, vec3(0., 0.01, 8.), 0.),
            m: Motion::default(),
        }
    }

    fn obstacle(&mut self, center: Vec3, size: Vec3) {
        self.arena
            .blocks
            .push(Block::solid(center, size, Surface::Snow));
    }

    // Same command masks used by Tests/physics.gd and Tests/grip.gd.
    fn walk(&mut self, n: usize, flags: u8, wish: Vec2) {
        for _ in 0..n {
            self.m.tick(
                &mut self.p,
                &self.arena,
                Movement {
                    wish,
                    run: flags & 2 != 0,
                    jump: flags & 1 != 0,
                    duck: flags & 4 != 0,
                    dash_pressed: flags & 8 != 0,
                    ..Movement::default()
                },
            );
        }
    }

    fn advance(&mut self, n: usize, flags: u8) {
        self.walk(n, flags, Vec2::NEG_Y);
    }
}

#[test]
fn snow_and_ice_match_reference_coast() {
    for (surface, dist, speed) in [(Surface::Snow, 0.165, 0.), (Surface::Ice, 1.412, 6.86)] {
        let mut c = Course::new(surface);
        c.advance(40, 2);
        let at = c.p.position.z;
        assert!((c.p.velocity.z + 7.3).abs() < 0.001);
        c.walk(12, 0, Vec2::ZERO);
        assert!(
            (at - c.p.position.z - dist).abs() < 0.001,
            "{surface:?} {}",
            at - c.p.position.z
        );
        assert!((c.p.velocity.z + speed).abs() < 0.001);
    }
}

#[test]
fn sprint_remembers_ninety_ticks_then_expires() {
    for delay in [1, 45, 90, 91] {
        let mut c = Course::new(Surface::Snow);
        c.advance(30, 2);
        c.advance(delay - 1, 0);
        c.advance(1, 4);
        assert_eq!(c.m.slide > 0., delay <= 90);
        if delay <= 90 {
            assert!(c.p.velocity.z < -10.);
        }
    }
    let mut c = Course::new(Surface::Snow);
    c.advance(28, 2);
    c.walk(15, 0, Vec2::ZERO);
    c.walk(1, 4, Vec2::ZERO);
    assert_eq!(c.m.slide, 0.);
}

#[test]
fn jump_buffer_slide_and_air_dash_cooldown() {
    let mut c = Course::new(Surface::Snow);
    c.p.position.y = 0.16;
    c.p.velocity.y = -3.;
    c.advance(1, 1);
    c.advance(4, 0);
    assert!(c.p.velocity.y > 6.);
    let mut c = Course::new(Surface::Snow);
    c.advance(30, 2);
    c.advance(1, 6);
    assert!(c.p.duck && c.m.slide > 0.);
    c.advance(1, 3);
    let carry = -c.p.velocity.z;
    // Releasing crouch on the jump tick clears the slide before jump boost.
    // Values measured at "var carry" in Tests/grip.gd.
    assert!(c.m.jumped && !c.p.duck);
    assert!((carry - 10.733334).abs() < 0.00001);
    assert!((c.p.velocity.y - 8.116667).abs() < 0.00001);
    c.walk(22, 3, Vec2::X);
    assert!(c.p.velocity.z.abs() < 0.7 && c.p.velocity.x >= carry - 0.05);
    c.advance(1, 11);
    assert_eq!(c.m.dash_cooldown, 75);
    c.advance(73, 3);
    c.advance(1, 11);
    assert_eq!(c.m.dash_cooldown, 1);
    c.advance(1, 3);
    c.advance(1, 11);
    assert_eq!(c.m.dash_ticks, 12);
}

#[test]
fn grounded_crouch_and_standing_clearance() {
    let mut c = Course::new(Surface::Snow);
    c.obstacle(vec3(0., 1.53, 7.), vec3(4., 0.42, 3.));
    c.advance(3, 4);
    c.advance(1, 0);
    assert!(c.p.duck);
    c.advance(75, 0);
    assert!(!c.p.duck);
}

#[test]
fn step_wall_slide_and_rebound() {
    let mut c = Course::new(Surface::Snow);
    c.p.position = Vec3::ZERO;
    c.obstacle(vec3(0., 0.19, -3.), vec3(4., 0.38, 2.));
    c.advance(36, 0);
    assert!(
        c.p.position.y > 0.32 && c.p.position.z < -2.,
        "{:?}",
        c.p.position
    );
    let mut c = Course::new(Surface::Snow);
    c.p.position = Vec3::ZERO;
    c.obstacle(vec3(0., 2., -4.), vec3(6., 4., 0.5));
    c.advance(15, 2);
    c.advance(1, 3);
    c.advance(20, 2);
    assert!(c.m.wall.z > 0.9, "{:?}", c.m);
    c.advance(1, 1);
    assert!(c.p.velocity.z > 7. && c.p.velocity.y > 7.);
    c.p.respawn(vec3(0., 0., -3.39), 0.);
    c.m = Motion::default();
    c.walk(16, 2, vec2(0.6, -0.8));
    assert!(c.p.position.x > 0.62 && c.p.velocity.x > 3.);
}

#[test]
fn double_tap_climbs_only_when_the_landing_is_clear() {
    for blocked in [false, true] {
        let mut c = Course::new(Surface::Snow);
        c.p.position = vec3(0., 0., 0.);
        c.obstacle(vec3(0., 0.8, -1.6), vec3(5., 1.6, 2.));
        if blocked {
            c.obstacle(vec3(0., 2.55, -1.6), vec3(5., 0.2, 2.));
        }
        c.walk(3, 0, Vec2::ZERO);
        for flags in [1, 0, 1] {
            c.walk(1, flags, Vec2::ZERO);
        }
        c.walk(6, 0, Vec2::ZERO);
        assert_eq!(c.m.climb_pose().x > 0., !blocked);
        c.walk(22, 0, Vec2::ZERO);
        if !blocked {
            assert!(c.p.position.y >= 1.59 && c.m.grounded);
        }
    }
}

#[test]
fn central_rink_and_sloped_ice_share_collision_geometry() {
    let map = Arena::training();
    let floor = map.ray(Vec3::Y, Vec3::NEG_Y, false).unwrap();
    assert_eq!(floor.surface, Surface::Ice);
    assert!((floor.point.y - 0.037).abs() < 0.00001);
    let mut c = Course {
        arena: map,
        p: Player::new(1, 0, vec3(22., 1.66, 13.), 0.),
        m: Motion::default(),
    };
    c.walk(10, 0, Vec2::ZERO);
    assert!(c.m.grounded && c.m.ice && c.m.slope.x < -0.2);
    let before = c.p.velocity.x;
    c.walk(10, 0, Vec2::ZERO);
    assert!(c.p.velocity.x < before);
}
