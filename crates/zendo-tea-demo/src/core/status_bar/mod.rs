//! The status bar: a component with a state of its own (chapter 7 of the zendo book). It shows a
//! line that the parent gives, and over it, for a while, notices of failures and of changes from
//! outside.
//!
//! The end of a notice changes what the bar shows, so it is a message (VIEW-11). The bar asks the
//! runtime to wait, with a command, and reads no clock.

mod view;

pub use view::{Line, SaveState, view};

use std::collections::VecDeque;
use std::time::Duration;

/// How long one notice shows.
pub const NOTICE_TIME: Duration = Duration::from_secs(4);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    WriteFailed(String),
    ReadFailed(String),
    Invalid(String),
    WatchFailed(String),
    /// The file changed outside, and the screen now shows it (WRITE-11).
    Reloaded,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Msg {
    Show(Notice),
    /// The answer to `Cmd::Wait`: the time of the notice that shows is over.
    TimeOver,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Wait this long, then answer with `Msg::TimeOver`.
    Wait(Duration),
}

#[derive(Debug, Default)]
pub struct StatusBar {
    /// The first one shows, and one wait runs for it; the others wait for their turn.
    notices: VecDeque<Notice>,
}

impl StatusBar {
    pub fn notice(&self) -> Option<&Notice> {
        self.notices.front()
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Cmd> {
        match msg {
            // FAIL-1: a failure shows once, also when it comes again while it waits.
            Msg::Show(notice) if self.notices.contains(&notice) => Vec::new(),
            Msg::Show(notice) => {
                self.notices.push_back(notice);
                self.wait_if(self.notices.len() == 1)
            }
            Msg::TimeOver => {
                self.notices.pop_front();
                self.wait_if(!self.notices.is_empty())
            }
        }
    }

    /// One wait for each notice, from the moment it comes to the front.
    fn wait_if(&self, at_the_front: bool) -> Vec<Cmd> {
        if at_the_front {
            vec![Cmd::Wait(NOTICE_TIME)]
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
