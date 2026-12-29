//! Positions and text baselines use the same virtual pixels as UI/interface.gd.
use super::super::scene::{CELL, ICON_COUNT, ICON_GRID, PREVIEWS};
use ab_glyph::{Font, FontRef, ScaleFont, VariableFont, point};
use anyhow::{Result, ensure};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec4, vec2, vec4};
use std::{collections::HashMap, f32::consts::TAU};

pub type Tint = Vec4;
pub const fn color(hex: u32) -> Tint {
    vec4(
        (hex >> 16 & 255) as f32 / 255.,
        (hex >> 8 & 255) as f32 / 255.,
        (hex & 255) as f32 / 255.,
        1.,
    )
}

#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Mid,
    Right,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    position: [f32; 2],
    uv: [f32; 2],
    tint: [f32; 4],
}

impl Vertex {
    fn new(pos: Vec2, uv: Vec2, tint: Tint) -> Self {
        Self {
            position: pos.to_array(),
            uv: uv.to_array(),
            tint: tint.to_array(),
        }
    }

    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        const ATTRIBS: [wgpu::VertexAttribute; 3] =
            wgpu::vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Float32x4];
        wgpu::VertexBufferLayout {
            array_stride: size_of::<Self>() as _,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRIBS,
        }
    }
}

// One atlas for both weights of the original Inter variable font. A glyph
// is rasterized only on first use, including the Cyrillic menu labels.
pub const ATLAS: u32 = 1024;
#[derive(Clone, Copy)]
struct Glyph {
    offset: Vec2,
    size: Vec2,
    uv: Vec2,
    advance: f32,
}

struct Fonts {
    faces: [FontRef<'static>; 2],
    glyphs: HashMap<(char, u8, bool), Glyph>,
    coverage: Vec<u8>,
    x: u32,
    y: u32,
    bottom: u32,
    dirty: bool,
}

impl Fonts {
    fn new() -> Result<Self> {
        fn inter(weight: f32) -> Result<FontRef<'static>> {
            let mut face =
                FontRef::try_from_slice(include_bytes!("../../../../Assets/fonts/Inter.ttf"))?;
            ensure!(face.set_variation(b"wght", weight), "Inter weight axis");
            Ok(face)
        }
        Ok(Self {
            faces: [inter(650.)?, inter(900.)?],
            glyphs: HashMap::new(),
            coverage: vec![0; (ATLAS * ATLAS) as usize],
            x: 1,
            y: 1,
            bottom: 1,
            dirty: false,
        })
    }

    fn glyph(&mut self, c: char, px: u8, heavy: bool) -> Glyph {
        if let Some(g) = self.glyphs.get(&(c, px, heavy)) {
            return *g;
        }
        let font = &self.faces[usize::from(heavy)];
        let scale = f32::from(px) * font.height_unscaled() / font.units_per_em().unwrap();
        let scaled = font.as_scaled(scale);
        let id = font.glyph_id(c);
        let mut g = Glyph {
            offset: Vec2::ZERO,
            size: Vec2::ZERO,
            uv: Vec2::ZERO,
            advance: scaled.h_advance(id),
        };
        if let Some(outline) = font.outline_glyph(id.with_scale_and_position(scale, point(0., 0.)))
        {
            let bounds = outline.px_bounds();
            let (w, h) = (bounds.width() as u32, bounds.height() as u32);
            if self.x + w + 1 > ATLAS {
                self.x = 1;
                self.y = self.bottom;
            }
            assert!(
                self.y + h < ATLAS,
                "fixed set of UI labels exceeds font atlas"
            );
            g.offset = vec2(bounds.min.x, bounds.min.y);
            g.size = vec2(w as f32, h as f32);
            g.uv = vec2(self.x as f32, self.y as f32) / ATLAS as f32;
            outline.draw(|x, y, alpha| {
                self.coverage[((self.y + y) * ATLAS + self.x + x) as usize] =
                    (alpha * 255.).round() as u8;
            });
            self.x += w + 2;
            self.bottom = self.bottom.max(self.y + h + 2);
            self.dirty = true;
        }
        self.glyphs.insert((c, px, heavy), g);
        g
    }
}

pub struct Canvas {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    fonts: Fonts,
    extents: [Vec2; ICON_COUNT],
}

const SOLID: Vec2 = vec2(-1., 0.);

impl Canvas {
    pub fn new() -> Result<Self> {
        Ok(Self {
            vertices: vec![],
            indices: vec![],
            fonts: Fonts::new()?,
            extents: [Vec2::ONE; ICON_COUNT],
        })
    }

    pub fn begin(&mut self, extents: &[Vec2; ICON_COUNT]) {
        self.vertices.clear();
        self.indices.clear();
        self.extents = *extents;
        // Edited nicknames can introduce new glyphs throughout the session.
        // Repack only between frames so existing vertices keep valid UVs.
        if self.fonts.bottom > ATLAS * 3 / 4 || self.fonts.glyphs.len() > 4096 {
            self.fonts.glyphs.clear();
            self.fonts.coverage.fill(0);
            self.fonts.x = 1;
            self.fonts.y = 1;
            self.fonts.bottom = 1;
            self.fonts.dirty = true;
        }
    }

    pub fn dirty_pixels(&mut self) -> Option<&[u8]> {
        std::mem::take(&mut self.fonts.dirty).then_some(&self.fonts.coverage)
    }

    fn quad_indices(&mut self, index: u32) {
        self.indices
            .extend_from_slice(&[index, index + 1, index + 2, index + 2, index + 3, index]);
    }

    pub fn quad(&mut self, points: [Vec2; 4], tint: Tint) {
        self.gradient(points, [tint; 4]);
    }

    pub fn gradient(&mut self, points: [Vec2; 4], colors: [Tint; 4]) {
        self.quad_indices(self.vertices.len() as u32);
        self.vertices.extend(
            points
                .into_iter()
                .zip(colors)
                .map(|(v, tint)| Vertex::new(v, SOLID, tint)),
        );
    }

    pub fn triangle(&mut self, points: [Vec2; 3], tint: Tint) {
        let i = self.vertices.len() as u32;
        self.indices.extend([i, i + 1, i + 2]);
        self.vertices
            .extend(points.map(|v| Vertex::new(v, SOLID, tint)));
    }

    fn texture(&mut self, origin: Vec2, size: Vec2, start: Vec2, uv: Vec2, tint: Tint) {
        self.quad_indices(self.vertices.len() as u32);
        self.vertices.extend(
            [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y]
                .map(|p| Vertex::new(origin + size * p, start + uv * p, tint)),
        );
    }

    pub fn panel(&mut self, r: [f32; 4], tint: Tint) {
        self.plate(r, tint, 0.);
    }

    pub fn plate(&mut self, [x, y, w, h]: [f32; 4], tint: Tint, cut: f32) {
        self.quad(
            [
                vec2(x + cut, y),
                vec2(x + w, y),
                vec2(x + w - cut, y + h),
                vec2(x, y + h),
            ],
            tint,
        );
    }

    pub fn card(&mut self, [x, y, w, h]: [f32; 4], edge: Tint, fill: Tint, cut: f32) {
        self.plate(
            [x - 1., y + 2., w + 2., h + 1.],
            color(0x111111).with_w(0.502),
            cut,
        );
        self.plate([x, y, w, h], edge, cut);
        self.plate([x + 1., y + 1., w - 2., h - 2.], fill, cut);
    }

    pub fn line(&mut self, a: Vec2, b: Vec2, tint: Tint, width: f32) {
        let n = (b - a).normalize_or_zero().perp() * (width * 0.5);
        self.quad([a - n, b - n, b + n, a + n], tint);
    }

    // The two radii bound the fading coverage on each side of the line.
    fn strip(&mut self, p: Vec2, offset: Vec2, radii: [f32; 2], tint: Tint, first: bool) {
        let i = self.vertices.len() as u32;
        let [inner, outer] = radii.map(|r| offset * r);
        let clear = tint.with_w(0.);
        self.vertices.extend([
            Vertex::new(p - outer, SOLID, clear),
            Vertex::new(p - inner, SOLID, tint),
            Vertex::new(p + inner, SOLID, tint),
            Vertex::new(p + outer, SOLID, clear),
        ]);
        if !first {
            for j in i..i + 3 {
                self.indices
                    .extend_from_slice(&[j - 4, j, j + 1, j + 1, j - 3, j - 4]);
            }
        }
    }

    pub fn path(&mut self, points: &[Vec2], width: f32, tint: impl Fn(usize) -> Tint) {
        let half = width * 0.5;
        self.polyline(points, [(half - 0.5).max(0.), half + 0.5], tint);
    }

    // The HUD's antialiased status symbols keep the whole nominal stroke
    // opaque and fade over another 1.25 pixels on each side and at the ends.
    pub fn symbol(&mut self, points: &[Vec2], width: f32, tint: Tint) {
        let half = width * 0.5;
        let radii = [half, half + 1.25];
        self.polyline(points, radii, |_| tint);
        if points.len() >= 2 && points.first() != points.last() {
            let last = points.len() - 1;
            for (end, next) in [(0, 1), (last, last - 1)] {
                let p = points[end];
                let dir = (p - points[next]).normalize_or_zero();
                self.strip(p, dir.perp(), radii, tint, true);
                self.strip(p + dir * 1.25, dir.perp(), radii, tint.with_w(0.), false);
            }
        }
    }

    fn polyline(&mut self, points: &[Vec2], radii: [f32; 2], tint: impl Fn(usize) -> Tint) {
        for (i, &p) in points.iter().enumerate() {
            let before = (p - points[i.saturating_sub(1)]).normalize_or_zero();
            let after = (points[(i + 1).min(points.len() - 1)] - p).normalize_or_zero();
            let dir = (before + after).normalize_or_zero();
            let scale = dir.dot(after).max(dir.dot(before)).max(0.5);
            self.strip(p, dir.perp() / scale, radii, tint(i), i == 0);
        }
    }

    pub fn arc(
        &mut self,
        p: Vec2,
        r: f32,
        range: [f32; 2],
        segments: usize,
        tint: Tint,
        width: f32,
    ) {
        let half = width * 0.5;
        let radii = [(half - 0.5).max(0.), half + 0.5];
        for i in 0..=segments {
            let dir =
                Vec2::from_angle(range[0] + (range[1] - range[0]) * i as f32 / segments as f32);
            self.strip(p + dir * r, dir, radii, tint, i == 0);
        }
    }

    pub fn circle(&mut self, p: Vec2, r: f32, tint: Tint) {
        let steps = (r * 1.6).ceil().clamp(12., 80.) as usize;
        let base = self.vertices.len() as u32;
        self.vertices.push(Vertex::new(p, SOLID, tint));
        for i in 0..=steps {
            let d = Vec2::from_angle(TAU * i as f32 / steps as f32);
            let j = self.vertices.len() as u32;
            self.vertices
                .push(Vertex::new(p + d * (r - 0.5), SOLID, tint));
            self.vertices
                .push(Vertex::new(p + d * (r + 0.5), SOLID, tint.with_w(0.)));
            if i > 0 {
                self.indices.extend_from_slice(&[
                    base,
                    j - 2,
                    j,
                    j - 2,
                    j - 1,
                    j + 1,
                    j + 1,
                    j,
                    j - 2,
                ]);
            }
        }
    }

    pub fn width(&mut self, s: &str, px: u8, heavy: bool) -> f32 {
        s.chars()
            .map(|c| self.fonts.glyph(c, px, heavy).advance)
            .sum()
    }

    pub fn fit<'a>(&mut self, text: &'a str, px: u8, width: f32) -> &'a str {
        let mut left = width;
        for (i, ch) in text.char_indices() {
            left -= self.fonts.glyph(ch, px, false).advance;
            if left < 0. {
                return &text[..i];
            }
        }
        text
    }

    pub fn text(&mut self, s: &str, at: Vec2, px: u8, tint: Tint, heavy: bool, align: Align) {
        let mut p = at
            - Vec2::X
                * match align {
                    Align::Left => 0.,
                    Align::Mid => self.width(s, px, heavy) * 0.5,
                    Align::Right => self.width(s, px, heavy),
                };
        for c in s.chars() {
            let g = self.fonts.glyph(c, px, heavy);
            if g.size != Vec2::ZERO {
                self.texture(
                    p.round() + g.offset,
                    g.size,
                    g.uv,
                    g.size / ATLAS as f32,
                    tint,
                );
            }
            p.x += g.advance;
        }
    }

    /// Scale a banner's glyph quads around its pivot without adding a new
    /// font size to the atlas every frame.
    pub fn scaled(&mut self, pivot: Vec2, scale: Vec2, draw: impl FnOnce(&mut Self)) {
        self.transformed(pivot * (Vec2::ONE - scale), scale, draw);
    }

    pub fn transformed(&mut self, offset: Vec2, scale: Vec2, draw: impl FnOnce(&mut Self)) {
        let first = self.vertices.len();
        draw(self);
        for vertex in &mut self.vertices[first..] {
            vertex.position = (offset + Vec2::from(vertex.position) * scale).to_array();
        }
    }

    pub fn outline(&mut self, [x, y, w, h]: [f32; 4], tint: Tint, thickness: f32) {
        for at in [x, x + w - thickness] {
            self.panel([at, y, thickness, h], tint);
        }
        for at in [y, y + h - thickness] {
            self.panel([x + thickness, at, w - 2. * thickness, thickness], tint);
        }
    }

    pub fn preview(&mut self, center: Vec2) {
        self.texture(
            center - Vec2::splat(235.),
            Vec2::splat(470.),
            vec2(4., 0.),
            vec2(720. / PREVIEWS.0 as f32, 1.),
            Tint::ONE,
        );
    }

    pub fn tablet_item(&mut self, i: usize, center: Vec2, size: Vec2) {
        let extent = vec2(PREVIEWS.0 as f32, PREVIEWS.1 as f32);
        self.texture(
            center - size * 0.5,
            size,
            vec2(4., 0.) + vec2(i as f32 * 640. + 56., 0.) / extent,
            vec2(528., 640.) / extent,
            Tint::ONE,
        );
    }

    pub fn terrain(&mut self, [x, y, w, h]: [f32; 4]) {
        self.texture(vec2(x, y), vec2(w, h), vec2(6., 0.), Vec2::ONE, Tint::ONE);
    }

    pub fn icon(&mut self, id: usize, at: Vec2, box_size: Vec2, fit: bool) {
        let grid = vec2(ICON_GRID.0 as f32, ICON_GRID.1 as f32);
        let extent = if fit { self.extents[id] } else { Vec2::ONE };
        let size = Vec2::splat((box_size / extent).min_element());
        let cell = vec2(
            (id as u32 % ICON_GRID.0) as f32,
            (id as u32 / ICON_GRID.0) as f32,
        );
        let margin = 0.5 / CELL as f32;
        let uv = vec2(2., 0.) + (cell + margin) / grid;
        let span = (1. - 2. * margin) / grid;
        let origin = at - size * 0.5;
        self.texture(
            origin + Vec2::Y * if fit { 2. } else { 4. },
            size,
            uv,
            span,
            color(0x111111).with_w(0.502),
        );
        self.texture(origin, size, uv, span, Tint::ONE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_names_fit_the_scoreboard_on_a_character_boundary() {
        let mut c = Canvas::new().unwrap();
        let nick = "Щ".repeat(16);
        let short = c.fit(&nick, 15, 173.);
        assert!(short.len() < nick.len());
        assert!(c.width(short, 15, false) <= 173.);
        assert!(c.width(&format!("{short}Щ"), 15, false) > 173.);
        c.fonts.bottom = ATLAS - 1;
        c.begin(&[Vec2::ONE; ICON_COUNT]);
        assert_eq!(c.fit(&nick, 15, 173.), short);
        assert_eq!(c.fit("Иней", 15, 173.), "Иней");
    }
}
