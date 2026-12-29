mod supply;
use anyhow::{Context, Result};
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Quat, Vec3, vec3};
use snowstrike::view::rotation;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

// Material IDs used by the world shader. Nonnegative IDs below 64 index polar.png.
pub const PAINT: f32 = -1.;
pub const UNLIT: f32 = -2.;
pub const LIT: f32 = -3.;
pub const SOLID: f32 = -4.;
pub const SLEEVE: f32 = -5.;
pub const TOWN: f32 = -6.;
pub const GROUND: f32 = -7.;
pub const CONTACT: f32 = -8.;
pub const SIGN: f32 = -9.;
pub const BLIZZARD: f32 = -10.;
pub const ENAMEL: f32 = -11.;
pub const RINGS: f32 = -12.;
pub const TIMBER: f32 = -13.;
pub const CLOTH: f32 = 100.;
pub const COLORS: [u32; 12] = [
    0xfffaff, 0x94ceed, 0x9ccc71, 0xffd051, 0xac71f2, 0xbed9ee, 0x89edbb, 0xffab65, 0x73e9ff,
    0xffce58, 0xff7862, 0xcfe3f7,
];

pub fn rgb(hex: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| ((hex >> shift) & 255) as f32 / 255.)
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub finish: [f32; 2],
    pub color: [f32; 4],
    pub joints: [u8; 4],
    pub weights: [f32; 4],
}

impl Vertex {
    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        const ATTRIBS: [wgpu::VertexAttribute; 7] = wgpu::vertex_attr_array![
            0=>Float32x3,1=>Float32x3,2=>Float32x2,3=>Float32x2,4=>Float32x4,5=>Uint8x4,6=>Float32x4];
        wgpu::VertexBufferLayout {
            array_stride: size_of::<Self>() as _,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRIBS,
        }
    }

    pub(super) fn painted(pos: Vec3, n: Vec3, uv: [f32; 2], color: u32) -> Self {
        Self {
            position: pos.to_array(),
            normal: n.to_array(),
            uv,
            finish: [0.06, 0.5],
            color: Vec3::from_array(rgb(color).map(|c| {
                if c < 0.04045 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            }))
            .extend(1.)
            .to_array(),
            joints: [0; 4],
            weights: [1., 0., 0., 0.],
        }
    }
}

#[derive(Default, Clone)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl Mesh {
    // SurfaceTool averages the normals of coincident corners, including
    // adjoining prisms. The depth pass still needs the flat face normal.
    pub fn smooth_facets(mut self) -> Self {
        let mut normals = std::collections::HashMap::new();
        let key = |v: &Vertex| v.position.map(|x| if x == 0. { 0 } else { x.to_bits() });
        for v in &self.vertices {
            *normals.entry(key(v)).or_insert(Vec3::ZERO) += Vec3::from(v.normal);
        }
        for v in &mut self.vertices {
            let n = Vec3::from(v.normal);
            v.weights = n.extend(0.).to_array();
            v.normal = normals[&key(v)].try_normalize().unwrap_or(n).to_array();
        }
        self
    }

    pub fn primitive(prim: gltf::Primitive<'_>, data: &[u8]) -> Result<Self> {
        let read = prim.reader(|_| Some(data));
        let mut vertices: Vec<_> = read
            .read_positions()
            .context("missing positions")?
            .map(|position| Vertex {
                position,
                weights: [1., 0., 0., 0.],
                color: [1.; 4],
                ..Vertex::zeroed()
            })
            .collect();
        for (v, n) in vertices
            .iter_mut()
            .zip(read.read_normals().context("missing normals")?)
        {
            v.normal = n;
        }
        for (v, uv) in vertices
            .iter_mut()
            .zip(read.read_tex_coords(0).context("missing UVs")?.into_f32())
        {
            v.uv = uv;
        }
        if let Some(uv) = read.read_tex_coords(1) {
            for (v, t) in vertices.iter_mut().zip(uv.into_f32()) {
                v.finish = t;
            }
        }
        if let Some(c) = read.read_colors(0) {
            for (v, t) in vertices.iter_mut().zip(c.into_rgba_f32()) {
                v.color = t;
            }
        }
        if let Some(joints) = read.read_joints(0) {
            for (v, j) in vertices.iter_mut().zip(joints.into_u16()) {
                v.joints = j.map(|n| n as u8);
            }
            for (v, w) in vertices
                .iter_mut()
                .zip(read.read_weights(0).context("missing weights")?.into_f32())
            {
                v.weights = w;
            }
        }
        let indices = read
            .read_indices()
            .context("missing indices")?
            .into_u32()
            .collect();
        Ok(Self { vertices, indices })
    }

    pub fn prop(data: &[u8]) -> Result<Self> {
        let model = gltf::Gltf::from_slice(data)?;
        let primitive = model
            .meshes()
            .next()
            .context("missing mesh")?
            .primitives()
            .next()
            .context("missing surface")?;
        Self::primitive(
            primitive,
            model.blob.as_deref().context("missing GLB buffer")?,
        )
    }

    fn quad(&mut self, corners: [Vec3; 4], normal: Vec3, color: u32) {
        let i = self.vertices.len() as u32;
        for (p, uv) in corners
            .into_iter()
            .zip([[0., 0.], [1., 0.], [1., 1.], [0., 1.]])
        {
            self.vertices.push(Vertex::painted(p, normal, uv, color));
        }
        self.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }

    pub fn bar(&mut self, center: Vec3, size: Vec3, rot: Quat, color: u32) {
        for axis in 0..3 {
            for sign in [-1., 1.] {
                let n = Mat3::IDENTITY.col(axis) * sign;
                let u = Mat3::IDENTITY.col((axis + 1) % 3) * sign;
                let v = Mat3::IDENTITY.col((axis + 2) % 3);
                let corners = [n - u - v, n + u - v, n + u + v, n - u + v]
                    .map(|p| center + rot * (p * size * 0.5));
                self.quad(corners, rot * n, color);
            }
        }
    }

    pub fn cube() -> Self {
        let mut mesh = Self::default();
        mesh.bar(Vec3::ZERO, Vec3::ONE, Quat::IDENTITY, 0xffffff);
        mesh
    }

    fn cone(&mut self, y: f32, bottom: f32, top: f32, h: f32, color: u32) {
        self.frustum::<false, 8>(Vec3::Y * y, top, bottom, h, color);
    }

    fn disc(&mut self, center: Vec3, top: f32, bottom: f32, h: f32, color: u32) {
        self.frustum::<true, 12>(center, top, bottom, h, color);
    }

    pub(super) fn frustum<const SMOOTH: bool, const SEGMENTS: u32>(
        &mut self,
        center: Vec3,
        top: f32,
        bottom: f32,
        h: f32,
        color: u32,
    ) {
        let a = center - Vec3::Y * (h * 0.5);
        let b = center + Vec3::Y * (h * 0.5);
        let step = TAU / SEGMENTS as f32;
        for i in 0..SEGMENTS {
            let at = i as f32 * step;
            let u = Vec3::Z.rotate_y(at);
            let v = Vec3::Z.rotate_y(at + step);
            let dir = ((u + v).normalize() * h + Vec3::Y * (bottom - top)).normalize();
            self.quad(
                [a + u * bottom, a + v * bottom, b + v * top, b + u * top],
                dir,
                color,
            );
            if SMOOTH {
                let first = self.vertices.len() - 4;
                for (vertex, radial) in self.vertices[first..].iter_mut().zip([u, v, v, u]) {
                    vertex.normal = (radial * h + Vec3::Y * (bottom - top))
                        .normalize()
                        .to_array();
                }
            }
            self.quad([a, a + v * bottom, a + u * bottom, a], -Vec3::Y, color);
            self.quad([b, b + u * top, b + v * top, b], Vec3::Y, color);
        }
    }

    pub fn stage() -> Self {
        let mut mesh = Self::default();
        mesh.disc(vec3(0., -0.17, -0.9), 9., 9., 0.31, 0xd4e8fc);
        for side in [-1., 1.] {
            for i in 0..9 {
                let spot = vec3(
                    side * (1.8 + i as f32 * 1.04),
                    0.,
                    -8. + (i % 3) as f32 * 1.5,
                );
                let h = 2. + (i * 7 % 5) as f32 * 0.57;
                for j in [0., 1., 2.] {
                    mesh.disc(
                        spot + Vec3::Y * (0.33 + j * 0.23) * h,
                        0.05,
                        h * (0.35 - j * 0.055),
                        h * 0.55,
                        0x335370,
                    );
                    mesh.disc(
                        spot + Vec3::Y * (0.41 + j * 0.23) * h,
                        0.025,
                        h * (0.34 - j * 0.055),
                        h * 0.49,
                        0xbfd8ef,
                    );
                }
            }
        }
        mesh
    }

    pub fn podium(accent: u32) -> Self {
        let mut mesh = Self::default();
        mesh.disc(Vec3::NEG_Y * 0.019, 0.65, 0.68, 0.045, accent);
        mesh.disc(Vec3::Y * 0.004, 0.59, 0.6, 0.015, 0xe4f6ff);
        mesh
    }

    fn grid(&mut self, u: u32, v: u32, color: u32, at: impl Fn(f32, f32) -> (Vec3, Vec3)) {
        for j in 0..=v {
            for i in 0..=u {
                let uv = [i as f32 / u as f32, j as f32 / v as f32];
                let (p, n) = at(uv[0], uv[1]);
                let k = self.vertices.len() as u32;
                self.vertices.push(Vertex::painted(p, n, uv, color));
                if i < u && j < v {
                    self.indices
                        .extend([k, k + 1, k + u + 2, k, k + u + 2, k + u + 1]);
                }
            }
        }
    }

    fn ring(&mut self, center: Vec3, r: f32, w: f32, color: u32, rot: Quat) {
        self.grid(20, 6, color, |u, v| {
            let dir = Vec3::Z.rotate_y(u * TAU);
            let n = dir * (v * TAU).cos() + Vec3::Y * (v * TAU).sin();
            (center + rot * (dir * r + n * w), rot * n)
        });
    }

    pub fn plane() -> Self {
        let mut mesh = Self::default();
        mesh.grid(1, 1, 0xffffff, |u, v| (vec3(u - 0.5, 0., 0.5 - v), Vec3::Y));
        mesh
    }

    pub fn sleeve() -> Self {
        let mut mesh = Self::default();
        mesh.grid(16, 1, 0xffffff, |u, v| {
            let normal = Vec3::Z.rotate_y(TAU * u);
            (normal * 0.105 + Vec3::Y * (v - 0.5), normal)
        });
        mesh
    }

    pub fn sphere(segs: u32, rings: u32) -> Self {
        let mut m = Self::default();
        m.grid(segs, rings, 0xffffff, |u, v| {
            let n = Vec3::Z.rotate_x((v - 0.5) * PI).rotate_y(u * TAU);
            (n * 0.5, n)
        });
        m
    }

    // Assets/arsenal.gd builds these attachments on the original orb0 mesh.
    pub fn details(&mut self, k: usize) {
        match k {
            5 | 9 | 10 => self.grenade(k),
            6 => {
                for rot in [
                    Quat::IDENTITY,
                    Quat::from_rotation_x(FRAC_PI_2),
                    Quat::from_rotation_z(FRAC_PI_2),
                ] {
                    self.ring(Vec3::ZERO, 0.106, 0.011, 0x36b491, rot);
                }
            }
            7 => {
                self.grid(7, 5, 0x55516a, |u, v| {
                    let n = Vec3::Z.rotate_x((v - 0.5) * PI).rotate_y(u * TAU);
                    let rot = rotation(0.2, 0.3, 0.1);
                    (
                        vec3(0.034, 0.051, 0.045) + rot * (n * vec3(0.15, 0.128, 0.129) * 0.5),
                        rot * n,
                    )
                });
                self.ring(
                    Vec3::ZERO,
                    0.108,
                    0.006,
                    COLORS[k],
                    rotation(-0.22, 0., -0.28),
                );
            }
            8 => {
                for side in [-1., 1.] {
                    self.ring(
                        Vec3::Y * side * 0.035,
                        0.105,
                        0.009,
                        if side > 0. { 0x13b9e8 } else { 0x475adc },
                        Quat::IDENTITY,
                    );
                    for i in 0..3 {
                        let a = i as f32 * TAU / 3.;
                        let pos = vec3(a.sin() * 0.11, 0.032 * side, a.cos() * 0.11);
                        for s in [-1., 1.] {
                            self.bar(
                                pos + Vec3::Y * s * 0.012,
                                vec3(0.041, 0.011, 0.014),
                                rotation(0., a, -side * s * 0.74),
                                0x243973,
                            );
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn grenade(&mut self, k: usize) {
        let steel = 0x344863;
        let accent = COLORS[k];
        self.cone(0.102, 0.058, 0.044, 0.032, steel);
        self.cone(0.119, 0.044, 0.044, 0.009, accent);
        self.cone(0.134, 0.031, 0.031, 0.023, 0x92b5cd);
        self.bar(
            vec3(0.015, 0.149, 0.),
            vec3(0.108, 0.013, 0.028),
            Quat::IDENTITY,
            steel,
        );
        self.bar(
            vec3(0.089, 0.093, 0.),
            vec3(0.016, 0.13, 0.028),
            rotation(0., 0., 0.39),
            steel,
        );
        self.ring(
            vec3(-0.052, 0.128, 0.018),
            0.027,
            0.0045,
            0xffd476,
            rotation(FRAC_PI_2, 0., 0.),
        );
        for row in 0..if k == 10 { 3 } else { 2 } {
            let y = -0.034 + row as f32 * if k == 10 { 0.037 } else { 0.062 };
            for i in 0..8 {
                let a = i as f32 * FRAC_PI_4 + row as f32 * 0.18;
                let dir = vec3(a.sin(), 0., a.cos());
                let pos = dir * 0.103 + Vec3::Y * y;
                let rot = rotation(-y * 8., a, 0.);
                self.bar(pos, vec3(0.043, 0.029, 0.019), rot, steel);
                self.bar(pos + dir * 0.011, vec3(0.031, 0.014, 0.006), rot, accent);
            }
        }
        if k == 5 {
            self.ring(Vec3::Y * 0.062, 0.091, 0.009, 0x76eaff, Quat::IDENTITY);
        }
    }

    pub fn blade(close: bool) -> Self {
        let mut mesh = Self::default();
        let wraps = if close { 15 } else { 6 };
        let extra = (wraps - 6) as f32 * 0.028;
        mesh.cone(-0.006 - extra * 0.5, 0.032, 0.039, 0.18 + extra, 0x344863);
        for i in 0..wraps {
            mesh.cone(0.059 - i as f32 * 0.028, 0.037, 0.04, 0.012, 0x70cbdc);
        }
        mesh.cone(-0.106 - extra, 0.013, 0.048, 0.036, 0x89d8ff);
        mesh.cone(0.088, 0.064, 0.071, 0.036, 0x3887b3);
        mesh.cone(0.126, 0.071, 0.051, 0.042, 0xd8f8ff);
        let length = if close { 0.345_f32 } else { 0.31 };
        mesh.cone(0.145 + length * 0.5, 0.051, 0.002, length, 0x8ee4ff);
        for i in 0..4 {
            mesh.bar(
                vec3(0., 0.145 + length * 0.27, 0.036).rotate_y(i as f32 * FRAC_PI_2),
                vec3(0.009, length * 0.55, 0.009),
                rotation(-(0.045 / length).atan(), i as f32 * FRAC_PI_2, 0.),
                0xeaffff,
            );
        }
        mesh
    }
}
