//! SplitMix64, seeded from a product's UUID, so a product's data depends only on its id.

use uuid::Uuid;

pub struct Rng(u64);

impl Rng {
    pub fn from_id(id: &Uuid) -> Self {
        let (hi, lo) = id.as_u64_pair();
        Rng(hi ^ lo.rotate_left(32))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform-ish value in `0..n` (`n > 0`); the modulo bias is negligible for small `n`.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}
