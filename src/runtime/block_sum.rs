//! The sum of the bytes of a block of a large document (A6b draft, A6W-22, A6W-33): a hash of 64
//! bits of zendo's own, fast enough that the scan and the reads cost little more than the count of
//! the newlines (about 35 ms for 200 MB, against 68 ms for the count). It guards against an
//! accidental change, not against an attacker: each step is a bijection of the state for a given
//! word and of the word for a given state, so a change of one word of 8 bytes always changes the
//! sum. The same bytes have the same sum in any chunks.

/// A multiplier with no small factors: the golden ratio in 64 bits, odd.
const K: u64 = 0x9E37_79B9_7F4A_7C15;

/// A sum on its way.
#[derive(Clone, Debug, Default)]
pub struct Sum {
    state: u64,
    /// The bytes of a word that the chunks so far did not fill.
    tail: [u8; 8],
    held: usize,
    len: u64,
}

impl Sum {
    /// The sum of `bytes`.
    pub fn of(bytes: &[u8]) -> u64 {
        let mut sum = Sum::default();
        sum.update(bytes);
        sum.end()
    }

    /// Adds the next bytes.
    pub fn update(&mut self, mut bytes: &[u8]) {
        self.len += bytes.len() as u64;
        if self.held > 0 {
            let take = (8 - self.held).min(bytes.len());
            self.tail[self.held..self.held + take].copy_from_slice(&bytes[..take]);
            self.held += take;
            bytes = &bytes[take..];
            if self.held < 8 {
                return;
            }
            self.mix(u64::from_le_bytes(self.tail));
            self.held = 0;
        }
        let mut words = bytes.chunks_exact(8);
        words.by_ref().for_each(|word| self.mix(u64::from_le_bytes(word.try_into().unwrap_or_default())));
        let rest = words.remainder();
        self.tail[..rest.len()].copy_from_slice(rest);
        self.held = rest.len();
    }

    fn mix(&mut self, word: u64) {
        self.state = (self.state ^ word).wrapping_mul(K).rotate_left(29);
    }

    /// The sum of the bytes so far: the last bytes, the length, and the mix of splitmix64.
    pub fn end(mut self) -> u64 {
        let mut last = [0u8; 8];
        last[..self.held].copy_from_slice(&self.tail[..self.held]);
        self.mix(u64::from_le_bytes(last));
        let mut z = self.state ^ self.len;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

#[cfg(test)]
#[path = "block_sum_tests.rs"]
mod tests;
