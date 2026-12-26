//! The sum of the bytes of a block of a large document (A6b draft, A6W-22, A6W-33, A6W-42): a hash
//! of 64 bits of zendo's own on the round of xxh64, four lanes of 8 bytes each, fast enough that
//! the scan and the reads cost less than the count of the newlines (about 20 ms for 200 MB in a
//! release build, against 66 ms for the count). It guards against an accidental change, not against an attacker. Each
//! step is a bijection of its lane for a given word and of the word for a given lane, and each
//! later step, the fold of the lanes, the last bytes and the final mix are bijections of the state,
//! so a change of one word of 8 bytes always changes the sum of a text of the same length. The
//! round multiplies before it rotates, so a change of a few bits of two words does not cancel, as
//! a plain mix of xor, sum and rotation lets it (A6W-42). The same bytes have the same sum in any
//! chunks.

/// The primes of xxh64.
const P1: u64 = 0x9E37_79B1_85EB_CA87;
const P2: u64 = 0xC2B2_AE3D_27D4_EB4F;
const P3: u64 = 0x1656_67B1_9E37_79F9;
const P4: u64 = 0x85EB_CA77_C2B2_AE63;
const P5: u64 = 0x27D4_EB2F_1656_67C5;

/// The bytes of a stripe: one word for each lane.
const STRIPE: usize = 32;

/// A sum on its way.
#[derive(Clone, Debug)]
pub struct Sum {
    lanes: [u64; 4],
    /// The bytes of a stripe that the chunks so far did not fill.
    tail: [u8; STRIPE],
    held: usize,
    len: u64,
}

impl Default for Sum {
    /// The lanes of xxh64 with the seed 0.
    fn default() -> Self {
        Self {
            lanes: [P1.wrapping_add(P2), P2, 0, P1.wrapping_neg()],
            tail: [0; STRIPE],
            held: 0,
            len: 0,
        }
    }
}

/// The round of xxh64: a bijection of `acc` for a given `word`, and of `word` for a given `acc`.
fn round(acc: u64, word: u64) -> u64 {
    acc.wrapping_add(word.wrapping_mul(P2))
        .rotate_left(31)
        .wrapping_mul(P1)
}

/// The word of 8 bytes at the start of `bytes`, zeros after its end.
fn word(bytes: &[u8]) -> u64 {
    let mut word = [0u8; 8];
    let n = bytes.len().min(8);
    word[..n].copy_from_slice(&bytes[..n]);
    u64::from_le_bytes(word)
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
            let take = (STRIPE - self.held).min(bytes.len());
            self.tail[self.held..self.held + take].copy_from_slice(&bytes[..take]);
            self.held += take;
            bytes = &bytes[take..];
            if self.held < STRIPE {
                return;
            }
            let tail = self.tail;
            self.stripe(&tail);
            self.held = 0;
        }
        let (stripes, rest) = bytes.as_chunks::<STRIPE>();
        stripes.iter().for_each(|stripe| self.stripe(stripe));
        self.tail[..rest.len()].copy_from_slice(rest);
        self.held = rest.len();
    }

    fn stripe(&mut self, stripe: &[u8]) {
        self.lanes
            .iter_mut()
            .zip(stripe.as_chunks::<8>().0)
            .for_each(|(lane, bytes)| *lane = round(*lane, word(bytes)));
    }

    /// The sum of the bytes so far: the length, the fold of the lanes, the last bytes a word at a
    /// time, and the final mix of xxh64.
    pub fn end(self) -> u64 {
        let fold = |h: u64, lane: &u64| (h ^ round(0, *lane)).wrapping_mul(P1).wrapping_add(P4);
        let h = self.lanes.iter().fold(P5.wrapping_add(self.len), fold);
        let last = |h: u64, bytes: &[u8]| {
            (h ^ round(0, word(bytes)))
                .rotate_left(27)
                .wrapping_mul(P1)
                .wrapping_add(P4)
        };
        let mut h = self.tail[..self.held].chunks(8).fold(h, last);
        h = (h ^ (h >> 33)).wrapping_mul(P2);
        h = (h ^ (h >> 29)).wrapping_mul(P3);
        h ^ (h >> 32)
    }
}

#[cfg(test)]
#[path = "block_sum_tests.rs"]
mod tests;
