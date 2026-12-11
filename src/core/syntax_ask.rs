//! The question at start about the extensions of the repository that no syntax covers
//! (SYNTAX-2). The list waits until the user stops typing and no other popup shows, so that a key
//! meant for the chat or the note does not answer it.

use std::time::{Duration, Instant};

/// The pause of the input after which the question shows.
pub const QUIET: Duration = Duration::from_secs(1);

#[derive(Debug, Default)]
pub struct SyntaxAsk {
    /// The list that waits for a pause.
    waiting: Option<Vec<String>>,
    /// The list that the popup shows.
    asking: Option<Vec<String>>,
    /// The time of the last key, paste or click.
    input_at: Option<Instant>,
}

impl SyntaxAsk {
    /// The search found `exts`: an empty list asks nothing (SYNTAX-2).
    pub fn ask(&mut self, exts: Vec<String>) {
        if !exts.is_empty() {
            self.waiting = Some(exts);
        }
    }

    /// The user typed, pasted or clicked at `at`.
    pub fn heard(&mut self, at: Instant) {
        self.input_at = Some(at);
    }

    /// The time when the list that waits may show, while one waits for a pause that is not over
    /// and no other popup shows (`free`). Behind another popup the list needs no wake: the step
    /// that closes that popup shows it.
    pub fn due(&self, now: Instant, free: bool) -> Option<Instant> {
        self.waiting.as_ref().and(self.input_at).map(|at| at + QUIET).filter(|at| free && *at > now)
    }

    /// The list that waits shows now, if the input paused and no other popup shows (`free`).
    pub fn show(&mut self, now: Instant, free: bool) {
        if free && self.input_at.is_none_or(|at| now >= at + QUIET) && self.waiting.is_some() {
            self.asking = self.waiting.take();
        }
    }

    /// The extensions that the popup asks about, while it shows.
    pub fn asking(&self) -> Option<&[String]> {
        self.asking.as_deref()
    }

    /// The popup closes with its list.
    pub fn answer(&mut self) -> Option<Vec<String>> {
        self.asking.take()
    }
}
