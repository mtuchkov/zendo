//! The model of a run of `tab`s (CLAUDE-36): the root moves the focus with it (`tab.rs`).
use crate::core::app::*;
use crate::keys::Pane;

/// A pause between two `tab`s this long starts a new run.
pub const TAB_PAUSE: Duration = Duration::from_secs(2);

/// The run of `tab`s that goes on.
#[derive(Clone, Debug, Default)]
pub struct TabRun {
    /// The time of the last `tab`, while no other key or click came after it. A test of the
    /// pause moves it back: no message tells a time in the past yet (plan S13a, step 3).
    pub at: Option<Instant>,
    /// The time of the `tab` before the key that comes now.
    last: Option<Instant>,
    /// The run started in the transcript.
    from_transcript: bool,
}

/// A message of the run of `tab`s.
#[derive(Clone, Copy, Debug)]
pub enum Msg {
    /// A key comes: only a `tab` keeps the run.
    Key,
    /// A click or a paste ends the run.
    End,
    /// A `tab` in `pane` at `now`: the run goes on, or a new one starts there.
    Tab { pane: Pane, now: Instant },
}

impl TabRun {
    pub fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Key => self.last = self.at.take(),
            Msg::End => (self.at, self.last) = (None, None),
            Msg::Tab { pane, now } => drop(self.step(pane, now)),
        }
    }

    /// The run started in the transcript.
    pub fn from_transcript(&self) -> bool {
        self.from_transcript
    }

    /// A `tab` in `pane`: continue the run, or start a new one there. True when the run started
    /// in the transcript.
    fn step(&mut self, pane: Pane, now: Instant) -> bool {
        if self.last.is_none_or(|t| now.saturating_duration_since(t) >= TAB_PAUSE) {
            self.from_transcript = pane == Pane::Transcript;
        }
        self.at = Some(now);
        self.from_transcript
    }
}
