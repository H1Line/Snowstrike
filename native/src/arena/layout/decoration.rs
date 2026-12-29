//! Scenery from Maps/decoration.gd. These objects never obstruct shots or movement.
use super::{Arena, PropKind::*};
use glam::{Vec3, vec3};
use std::f32::consts::FRAC_PI_2;

#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub position: Vec3,
    pub range: f32,
    pub energy: f32,
    pub attenuation: f32,
    pub tint: [u8; 3],
    pub ground: bool,
}

impl Arena {
    fn plank(&mut self, pos: Vec3, size: Vec3, tile: u8) {
        self.decoration(pos, size, 0., tile);
    }

    fn light(&mut self, position: Vec3, energy: f32, range: f32) {
        self.lights.push(Light {
            position,
            energy,
            range,
            tint: [255, 187, 120],
            attenuation: 1.36,
            ground: true,
        });
    }

    pub(super) fn street(&mut self, s: f32) {
        let homes = [Flats0, Flats1];
        for (j, h) in [1.43, 1.22, 1.22, 1.22, 1.08, 1.08].into_iter().enumerate() {
            let x = -30. + 12. * j as f32;
            let z = s * if (1..=3).contains(&j) { 28. } else { 31. };
            self.scenery(homes[(j + usize::from(s > 0.)) % 2], vec3(x, 0., z), 0., 1.)
                .scale
                .y = h;
            if matches!(j, 1 | 3 | 4) {
                let front = z - s * 2.85;
                self.plank(vec3(x, 1.96, front), vec3(1.86, 3.8, 0.88), 43);
                self.plank(vec3(x, 3.91, front), vec3(2.84, 0.22, 1.98), 4);
                self.plank(vec3(x, 3.55, front - s * 0.51), vec3(0.88, 0.19, 0.21), 28);
            }
        }
        for i in 0..4 {
            let at = vec3(s * 42., 0., -18. + 12. * i as f32);
            self.scenery(homes[i % 2], at, FRAC_PI_2, 1.).scale.y = if i < 2 { 1.15 } else { 1.52 };
        }
        let birch = [Tree, Birch];
        for i in 0..7 {
            let x = -32. + i as f32 * 10.4 + (i as f32 + 4. * s).sin() * 1.5;
            let tree = if i % 3 == 0 { Fir } else { birch[i % 2] };
            self.scenery(
                tree,
                vec3(x, 0.39, 24.3 * s),
                i as f32,
                1.15 + 0.34 * (i as f32 * 8. + s).sin(),
            );
        }
        for k in 0..5 {
            self.scenery(
                birch[k % 2],
                vec3(37.3 * s, 0.29, -19. + 9. * k as f32),
                1.27 * k as f32,
                1.1 + 0.36 * (k as f32 * 8.).cos(),
            );
        }
        for z in [12., 16.] {
            for i in 0..6 {
                self.plank(
                    vec3(s * 21., 0.23 + 0.452 * i as f32, z),
                    vec3(8.02, 0.405, 0.534),
                    if i % 2 == 1 { 14 } else { 42 },
                );
            }
            for j in [-1., 0., 1.] {
                self.plank(
                    vec3(s * 21. + 3.89 * j, 1.42, z),
                    vec3(0.19, 2.85, 0.61),
                    55,
                );
            }
            self.plank(vec3(s * 21., 2.85, z), vec3(8.08, 0.128, 0.624), 4);
        }
        for i in (-34..36).step_by(4) {
            self.plank(vec3(i as f32, 2.36, s * 23.82), vec3(4., 0.13, 1.73), 4);
            if i % 8 == -2 {
                self.plank(vec3(i as f32, 1.13, s * 23.), vec3(0.15, 2.38, 0.13), 45);
            }
        }
        for j in [-1., 1.] {
            self.light(vec3(s * 13.4, 4.7, j * 5.25), 1.82, 8.9);
            self.light(vec3(s * 31., 4.78, j * 9.), 1.64, 9.3);
        }
        if s > 0. {
            self.scenery(Snowman, vec3(1.35, 2.14, 15.2), -0.6, 0.65);
        }
        for (x, z) in [(16., -9.), (15., 9.)] {
            self.plank(vec3(s * x, 1.21, z), vec3(5.03, 0.12, 1.35), 4);
            for k in [-1., 1.] {
                self.plank(
                    vec3(s * x + k * 1.08, 0.793, z),
                    vec3(0.045, 0.76, 1.34),
                    44,
                );
            }
        }
        self.scenery(
            if s > 0. { Sign1 } else { Sign0 },
            vec3(s * 35.89, 1.05, 0.),
            s * FRAC_PI_2,
            1.4,
        );
    }

    pub(super) fn rink(&mut self) {
        self.light(vec3(0., 2.02, -14.1), 1.16, 6.1);
        for j in [-1., 1.] {
            for i in 0..24 {
                let x = (i as f32 - 11.5) * 1.12;
                let y = 4.36 + 0.0043 * x * x;
                self.decoration(
                    vec3(x, y, j * 5.25),
                    vec3(1.15, 0.034, 0.034),
                    (0.0086 * x).atan(),
                    1,
                );
                if i % 2 == 0 {
                    self.plank(vec3(x, y - 0.105, j * 5.25), vec3(0.046, 0.18, 0.046), 0);
                    self.plank(
                        vec3(x, y - 0.24, j * 5.25),
                        vec3(0.126, 0.184, 0.126),
                        if i % 6 == 0 { 29 } else { 28 },
                    );
                }
            }
        }
    }
}
