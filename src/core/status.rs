//! The line of the status bar as a component (COMP-1, COMP-4): a message that shows for a while,
//! and the messages that wait for it to end, so that no message hides another (ENV-7). The time
//! comes with each message: the component reads no clock (MSG-3).
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// How long a message shows.
pub const FLASH: Duration = Duration::from_secs(4);

/// The message of the status bar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// The message that shows, and since when.
    flash: Option<(String, Instant)>,
    /// The messages that wait for the one that shows to end (ENV-7).
    later: VecDeque<String>,
}

/// A message of the status bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// Show this now, in place of the message that shows.
    Say(String, Instant),
    /// Show these one after another, each for the time of a message (ENV-7).
    SayEach(Vec<String>, Instant),
    /// The time is `at`: a message whose time is over goes, and the next that waits shows.
    Tick(Instant),
    /// The message that shows goes when it is this one, no longer true at `at`, and the next that
    /// waits shows.
    Unsay(String, Instant),
}

impl Status {
    pub fn flash(&self) -> &Option<(String, Instant)> {
        &self.flash
    }

    pub fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Say(text, at) => self.flash = Some((text, at)),
            Msg::SayEach(texts, at) => {
                self.later.extend(texts);
                if self.flash.is_none() {
                    self.flash = self.later.pop_front().map(|text| (text, at));
                }
            }
            Msg::Tick(at) if self.flash.as_ref().is_some_and(|(_, from)| at.saturating_duration_since(*from) > FLASH) => {
                self.flash = self.later.pop_front().map(|text| (text, at));
            }
            Msg::Tick(_) => {}
            Msg::Unsay(text, at) if self.flash.as_ref().is_some_and(|(shown, _)| *shown == text) => {
                self.flash = self.later.pop_front().map(|text| (text, at));
            }
            Msg::Unsay(..) => {}
        }
    }

    /// The time at which the message that shows is over.
    pub fn ends_at(&self) -> Option<Instant> {
        self.flash.as_ref().map(|(_, at)| *at + FLASH)
    }
}

#[cfg(test)]
#[path = "status_tests.rs"]
mod tests;
