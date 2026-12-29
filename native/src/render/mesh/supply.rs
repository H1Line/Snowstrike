//! Vertex-painted delivery models from Maps/supply_mesh.gd.
use super::*;

const INK: u32 = 0x223048;
const WHITE: u32 = 0xe3eaf1;
const RED: u32 = 0xd83e32;
const AMBER: u32 = 0xed9834;
const ICE: u32 = 0x76ecff;
const BRASS: u32 = 0xf5bd65;
const RIM: u32 = 0x92b5cd;
const STEEL: u32 = 0x344863;

fn quarters() -> impl Iterator<Item = f32> {
    (0..4).map(|i| i as f32 * FRAC_PI_2)
}

impl Mesh {
    fn orient(&mut self, first: usize, pos: Vec3, rot: Quat) {
        for v in &mut self.vertices[first..] {
            v.position = (pos + rot * Vec3::from(v.position)).to_array();
            v.normal = (rot * Vec3::from(v.normal)).to_array();
        }
    }

    fn cylinder(&mut self, at: Vec3, r: f32, height: f32, paint: u32) {
        self.disc(at, r, r, height, paint);
    }

    fn shell(&mut self, at: Vec3, size: Vec3, paint: u32) {
        self.grid(12, 7, paint, |u, v| {
            let n = Vec3::Z.rotate_x((v - 0.5) * PI).rotate_y(u * TAU);
            (at + n * size * 0.5, (n / size).normalize())
        });
    }

    fn firework(&mut self, pos: Vec3, rot: Quat, trail: bool) {
        let start = self.vertices.len();
        self.cylinder(Vec3::ZERO, 0.126, 0.87, RED);
        for y in [-0.37, -0.29, 0.31] {
            self.cylinder(Vec3::Y * y, 0.13, 0.046, BRASS);
        }
        // A continuous helical stripe, just proud of the tube.
        for j in 0..21 {
            for corner in [0, 1, 2, 2, 1, 3] {
                let step = (j + corner % 2) as f32;
                let edge = (corner >> 1) as f32;
                let radial = Vec3::Z.rotate_y(step * TAU / 12.);
                let point = radial * 0.128 + Vec3::Y * (-0.244 + step * 0.023 + edge * 0.094);
                self.indices.push(self.vertices.len() as u32);
                self.vertices.push(Vertex::painted(
                    point,
                    radial,
                    [step * 0.066, edge * 0.094],
                    WHITE,
                ));
            }
        }
        self.cylinder(Vec3::Y * 0.427, 0.19, 0.075, INK);
        self.cylinder(Vec3::Y * 0.47, 0.193, 0.05, BRASS);
        self.disc(Vec3::Y * 0.659, 0.018, 0.19, 0.34, RED);
        self.disc(Vec3::Y * 0.797, 0.008, 0.056, 0.091, BRASS);
        self.cylinder(Vec3::NEG_Y * 0.49, 0.075, 0.17, STEEL);
        if trail {
            self.disc(Vec3::NEG_Y * 0.97, 0.091, 0.028, 0.84, BRASS);
            self.disc(Vec3::NEG_Y * 1.63, 0.03, 0.002, 0.52, AMBER);
        }
        self.orient(start, pos, rot);
    }

    pub(in crate::render) fn flare() -> Self {
        let mut m = Self::default();
        m.firework(Vec3::ZERO, Quat::IDENTITY, true);
        m
    }

    pub(in crate::render) fn launcher() -> Self {
        let mut m = Self::default();
        let up = Vec3::Y;
        m.cone(0.19, 0.62, 0.56, 0.27, INK);
        m.cone(0.36, 0.58, 0.67, 0.16, STEEL);
        m.cone(0.455, 0.7, 0.7, 0.055, RIM);
        m.cone(0.575, 0.66, 0.66, 0.2, RED);
        m.cone(0.71, 0.7, 0.65, 0.085, INK);
        m.cone(0.755, 0.65, 0.59, 0.056, WHITE);
        m.cone(0.985, 0.203, 0.18, 0.43, STEEL);
        m.cone(1.198, 0.19, 0.19, 0.055, BRASS);
        m.firework(up * 1.664, Quat::IDENTITY, false);
        for a in quarters() {
            let out = Vec3::Z.rotate_y(a);
            let slant = rotation(0.5, a, 0.);
            m.bar(out * 0.66 + up * 0.214, vec3(0.3, 0.23, 0.53), slant, STEEL);
            m.bar(
                out * 0.807 + up * 0.062,
                vec3(0.39, 0.122, 0.31),
                Quat::from_rotation_y(a),
                INK,
            );
            m.bar(out * 0.8 + up * 0.18, vec3(0.32, 0.08, 0.23), slant, AMBER);
            for side in [-1., 1.] {
                let bolt = vec3(side * 0.115, 0.566, 0.647).rotate_y(a);
                let first = m.vertices.len();
                m.cylinder(Vec3::ZERO, 0.037, 0.036, BRASS);
                m.orient(first, bolt, rotation(FRAC_PI_2, a, 0.));
            }
            let at = vec3(0.356, 0.89, 0.356).rotate_y(a);
            m.cylinder(at, 0.188, 0.35, STEEL);
            m.cylinder(at + up * 0.15, 0.202, 0.065, RIM);
            m.cylinder(at + up * 0.187, 0.17, 0.025, INK);
            let face = a + FRAC_PI_4;
            let rot = Quat::from_rotation_y(face);
            m.bar(
                vec3(0., 0.565, 0.682).rotate_y(face),
                vec3(0.37, 0.2, 0.08),
                rot,
                INK,
            );
            for k in -1..=1 {
                m.bar(
                    vec3(k as f32 * 0.091, 0.565, 0.731).rotate_y(face),
                    vec3(0.056, 0.097, 0.022),
                    rot,
                    ICE,
                );
            }
            m.firework(
                vec3(0.421, 1.345, 0.421).rotate_y(a),
                rotation(0.189, face, 0.),
                false,
            );
        }
        m
    }

    pub(in crate::render) fn drone() -> Self {
        let mut m = Self::default();
        let up = Vec3::Y;
        m.shell(Vec3::ZERO, vec3(2.15, 0.84, 1.58), STEEL);
        m.shell(up * 0.175, vec3(2.03, 0.76, 1.49), AMBER);
        m.shell(up * 0.34, vec3(1.78, 0.53, 1.27), WHITE);
        m.cone(0.605, 0.185, 0.16, 0.095, INK);
        m.cone(0.68, 0.122, 0.087, 0.085, RED);
        for side in [-1., 1.] {
            let lens = vec3(0., -0.04, side * 0.77);
            let first = m.vertices.len();
            m.cylinder(Vec3::ZERO, 0.27, 0.25, INK);
            m.cylinder(up * side * 0.133, 0.21, 0.045, RIM);
            m.cylinder(up * side * 0.16, 0.162, 0.055, INK);
            m.orient(first, lens, Quat::from_rotation_x(FRAC_PI_2));
            m.shell(lens + Vec3::Z * side * 0.19, vec3(0.22, 0.22, 0.11), ICE);
            m.bar(
                vec3(side * 0.66, -0.83, 0.),
                vec3(0.12, 0.115, 1.42),
                Quat::IDENTITY,
                STEEL,
            );
            for j in 0..5 {
                m.bar(
                    vec3(side * 0.953, 0.077, j as f32 * 0.103 - 0.206),
                    vec3(0.12, 0.135, 0.052),
                    Quat::from_rotation_x(0.24),
                    INK,
                );
            }
        }
        for a in quarters() {
            let arm = rotation(-0.14, a + FRAC_PI_4, 0.);
            let at = vec3(1.43, 0.34, 1.43).rotate_y(a);
            m.bar(
                vec3(0.89, 0.165, 0.89).rotate_y(a),
                vec3(0.246, 0.184, 1.55),
                arm,
                INK,
            );
            m.bar(
                vec3(0.91, 0.268, 0.91).rotate_y(a),
                vec3(0.207, 0.106, 1.28),
                arm,
                WHITE,
            );
            m.bar(
                vec3(1.08, 0.291, 1.08).rotate_y(a),
                vec3(0.265, 0.221, 0.158),
                arm,
                AMBER,
            );
            m.cylinder(at, 0.254, 0.32, STEEL);
            m.cylinder(at - up * 0.15, 0.212, 0.08, AMBER);
            m.cylinder(at + up * 0.15, 0.24, 0.084, RIM);
            m.cylinder(at + up * 0.23, 0.135, 0.16, INK);
            m.ring(at + up * 0.21, 0.949, 0.044, STEEL, Quat::IDENTITY);
            m.ring(at + up * 0.26, 0.949, 0.022, AMBER, Quat::IDENTITY);
            for k in 0..3 {
                let angle = k as f32 * TAU / 3. + a;
                m.bar(
                    at + Vec3::Z.rotate_y(angle) * 0.577 + up * 0.103,
                    vec3(0.058, 0.071, 0.746),
                    rotation(-0.175, angle, 0.),
                    STEEL,
                );
            }
            m.bar(
                vec3(0.555, -0.534, 0.555).rotate_y(a),
                vec3(0.081, 0.755, 0.081),
                rotation(0.4, a + FRAC_PI_4, 0.),
                RIM,
            );
        }
        m
    }

    pub(in crate::render) fn rotor() -> Self {
        let mut m = Self::default();
        for i in 0..3 {
            let a = i as f32 * TAU / 3.;
            let rot = rotation(0., a, 0.15);
            m.bar(
                vec3(0., 0., 0.49).rotate_y(a),
                vec3(0.161, 0.035, 0.747),
                rot,
                INK,
            );
            m.bar(
                vec3(0., 0., 0.802).rotate_y(a),
                vec3(0.165, 0.042, 0.098),
                rot,
                BRASS,
            );
        }
        m.cone(0.029, 0.143, 0.09, 0.093, WHITE);
        m
    }

    pub(in crate::render) fn parcel() -> Self {
        let mut m = Self::default();
        m.bar(
            Vec3::Y * 0.486,
            vec3(1.29, 0.95, 1.29),
            Quat::IDENTITY,
            0xae6134,
        );
        for y in [0.086, 0.888] {
            m.bar(Vec3::Y * y, vec3(1.37, 0.158, 1.37), Quat::IDENTITY, STEEL);
        }
        m.bar(
            Vec3::Y * 0.978,
            vec3(1.29, 0.057, 1.29),
            Quat::IDENTITY,
            WHITE,
        );
        for a in quarters() {
            let rot = Quat::from_rotation_y(a);
            for k in 0..4 {
                m.bar(
                    vec3(0., 0.236 + k as f32 * 0.17, 0.65).rotate_y(a),
                    vec3(1.28, 0.157, 0.038),
                    rot,
                    if k % 2 == 1 { AMBER } else { 0xcd762f },
                );
            }
            for side in [-1., 1.] {
                m.bar(
                    vec3(side * 0.43, 0.49, 0.673).rotate_y(a),
                    vec3(0.103, 0.97, 0.061),
                    rot,
                    RIM,
                );
                m.bar(
                    vec3(side * 0.43, 0.948, 0.33).rotate_y(a),
                    vec3(0.103, 0.127, 0.66),
                    rot,
                    RIM,
                );
            }
            m.bar(
                vec3(0., 0.49, 0.69).rotate_y(a),
                vec3(0.348, 0.348, 0.092),
                rot,
                INK,
            );
            m.bar(
                vec3(0., 0.49, 0.743).rotate_y(a),
                vec3(0.162, 0.162, 0.023),
                rotation(0., a, FRAC_PI_4),
                ICE,
            );
        }
        m
    }
}
