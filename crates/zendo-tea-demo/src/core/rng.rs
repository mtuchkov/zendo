//! Random numbers as data. The runtime brings the seed and the core draws from it, so the same
//! messages always give the same screen (MSG-4).

use std::ops::RangeInclusive;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seed(pub u64);

/// SplitMix64: one word of state, enough to scatter a few rectangles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: Seed) -> Self {
        Self(seed.0)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n`. The bias of the modulo is too small to see on a screen.
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }

    pub fn within(&mut self, range: RangeInclusive<u16>) -> u16 {
        let (low, high) = range.into_inner();
        let offset = self.below(u64::from(high - low) + 1);
        low + u16::try_from(offset).expect("the offset is below the width of a u16 range")
    }
}

#[cfg(test)]
#[path = "rng_tests.rs"]
mod tests;
