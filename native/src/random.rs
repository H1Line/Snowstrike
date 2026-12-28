//! The seeded PCG32 stream used for match decisions and weapon scatter.
//! Keep it independent of cosmetic effects and the render frame rate.
pub(crate) struct Random(u64);

impl Random {
    const INCREMENT: u64 = (1442695040888963407 << 1) | 1;

    pub fn new(seed: u64) -> Self {
        let mut rng = Self(Self::INCREMENT.wrapping_add(seed));
        rng.next();
        rng
    }

    fn next(&mut self) -> u32 {
        let state = self.0;
        self.0 = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(Self::INCREMENT);
        let x = (((state >> 18) ^ state) >> 27) as u32;
        x.rotate_right((state >> 59) as u32)
    }

    /// Inclusive randi_range.
    pub fn range(&mut self, low: u32, high: u32) -> u32 {
        let span = high - low + 1;
        let threshold = span.wrapping_neg() % span;
        loop {
            let n = self.next();
            if n >= threshold {
                return low + n % span;
            }
        }
    }

    /// Global randf() advances the PCG stream once, unlike randf_range().
    pub fn unit(&mut self) -> f32 {
        self.next() as f32 / u32::MAX as f32
    }

    /// randf_range(-width, width) draws an exponent and a 64-bit significand.
    pub fn signed(&mut self, width: f64) -> f32 {
        let exponent = self.next();
        if exponent == 0 {
            return -width as f32;
        }
        let bits = (u64::from(self.next()) << 32) | u64::from(self.next()) | (1 << 63) | 1;
        let unit = bits as f64 * 2_f64.powi(-64 - exponent.leading_zeros() as i32);
        (unit * (2. * width) - width) as f32
    }
}
