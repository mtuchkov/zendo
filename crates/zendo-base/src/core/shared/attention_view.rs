//! What the screen draws of the attention of the user (docs/zendo/attention.md, VIEW-1): the sound
//! button and the pulse of each button and tab that blinks. The core decides; no model lives here.
use std::time::Instant;

/// What the screen draws of the attention (VIEW-1): the sound button (ATTN-8), and the pulse of
/// each button and tab that blinks (ATTN-2, ATTN-3, ATTN-13).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttentionView<'a> {
    /// The bell rings (ATTN-8).
    pub sound: bool,
    /// For each slot, since when its button blinks.
    pub blink: &'a [Option<Instant>],
    /// The forks that blink: the zendo session id of each, the slot of its parent, and since when.
    pub forks: &'a [(usize, usize, Instant)],
}

impl AttentionView<'_> {
    /// Since when the button of slot `n` blinks for an end of its own (ATTN-2).
    pub fn since(&self, n: usize) -> Option<Instant> {
        self.blink.get(n).copied().flatten()
    }

    /// A slot or a fork blinks: the screen draws again for the pulse (ATTN-3, VIEW-9).
    pub fn blinking(&self) -> bool {
        self.blink.iter().any(Option::is_some) || !self.forks.is_empty()
    }

    /// Since when the fork `fork` blinks (ATTN-13).
    pub fn fork_since(&self, fork: usize) -> Option<Instant> {
        self.forks
            .iter()
            .find(|(f, ..)| *f == fork)
            .map(|(.., t)| *t)
    }

    /// Since when the first fork of slot `parent` that blinks blinks (ATTN-13).
    pub fn forks_since(&self, parent: usize) -> Option<Instant> {
        let of = self.forks.iter().filter(|(_, p, _)| *p == parent);
        of.map(|(.., t)| *t).min()
    }
}
