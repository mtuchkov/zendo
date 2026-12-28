//! The leaving group, the parent of the ending of the loop (COMP-1, COMP-8, COMP-10): the ending
//! asks for the steps of the quit, which the root runs, and keeps what they decided (WRITE-7). The
//! root gets only what goes out of the group: the quit, the end of the actions and the steps of
//! the quit. The background processes and the log of the agent are children of the agent group
//! (decision D-S6-1); the steps of the quit give the quit to them through it (BG-4, TERM-18).
use crate::core::app::ending::{self, Ending};
use std::path::PathBuf;
use std::time::Instant;

pub use crate::core::app::ending::{Again, Answer, NO_ANSWER, QuitCmd, Waiting, Window};

/// The models of the leaving group.
#[derive(Default)]
pub struct Leaving {
    /// What the steps of the quit decided (WRITE-7).
    ending: Ending,
}

/// A message of the leaving group: the message of one child (COMP-5). The root builds it with the
/// functions below and names no type of a child of the group (COMP-2).
#[derive(Clone, Debug)]
pub enum Msg {
    Ending(ending::Msg),
}

impl Msg {
    /// The loop leaves with no exit, at an error of its draw (WRITE-7).
    pub fn way_out() -> Self {
        Msg::Ending(ending::Msg::WayOut)
    }

    /// The writes of the exit ended, or their time limit did: the steps of the quit run (WRITE-7).
    pub fn settle() -> Self {
        Msg::Ending(ending::Msg::Settle)
    }

    /// Quit, as the quit key does, also when a quit is asked already: a step of a test with no
    /// key (decision D3 of #188).
    pub fn quit() -> Self {
        Msg::Ending(ending::Msg::Quit)
    }

    /// The run ends with no steps of the quit, as a test ends it (RESP-9, TELEM-9).
    pub fn end_actions() -> Self {
        Msg::Ending(ending::Msg::EndActions)
    }

    /// The steps of the quit decided: zendo ends, or it stays open (SESSIONS-6). Only the core
    /// builds it, so the runtime cannot end the loop with no steps of the quit (CORE-3).
    pub(in crate::core) fn settled(ends: bool) -> Self {
        Msg::Ending(ending::Msg::Settled(ending::Decided(ends)))
    }

    /// The end of a step: whether a quit is asked, the files that it waits for, and the time of
    /// the step (WRITE-7, WRITE-41).
    pub(in crate::core) fn follow(
        quit: bool,
        (files, unsaved, writes_done, ordered): (Vec<PathBuf>, Vec<PathBuf>, bool, bool),
        now: Instant,
    ) -> Self {
        Msg::Ending(ending::Msg::Follow(ending::Follow {
            quit,
            files,
            unsaved,
            writes_done,
            ordered,
            now,
        }))
    }

    /// While a quit is asked, the runtime tells whether a change in order waits or runs (WRITE-7).
    pub fn in_order(busy: bool) -> Self {
        Msg::Ending(ending::Msg::InOrder(busy))
    }

    /// The runtime tells how many programs and works still stop after the notice of the quit
    /// (WRITE-46).
    pub fn stopping(count: usize) -> Self {
        Msg::Ending(ending::Msg::Stopping(count))
    }

    /// The write of `file` failed with `error` while the quit waits; `again` says how it goes
    /// again (WRITE-43, WRITE-45).
    pub(in crate::core) fn failed(file: PathBuf, error: String, again: Again) -> Self {
        Msg::Ending(ending::Msg::Failed(ending::Failed { file, error, again }))
    }

    /// The answer `answer` of the window of the quit at `now` (WRITE-44, WRITE-45, WRITE-49).
    pub(in crate::core) fn chosen(answer: Answer, now: Instant) -> Self {
        Msg::Ending(ending::Msg::Chosen(ending::Chosen(answer, now)))
    }
}

impl From<ending::Msg> for Msg {
    fn from(msg: ending::Msg) -> Self {
        Msg::Ending(msg)
    }
}

/// What the leaving group tells its parent: what the ending tells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Quit, as the quit key does; with no `again`, unless a quit is asked already (WRITE-7).
    Quit { again: bool },
    /// The actions that wait get their events (RESP-9).
    EndActions,
    /// Run the steps of the quit, and give the group what they decided (`Msg::settled`).
    Settle,
    /// Send the failed writes of the window of the quit again (WRITE-45).
    Again(Vec<Again>),
    /// The quit ends: zendo takes input again (WRITE-49).
    Back,
    /// A command of the quit for the runtime: the notice to the services, or the kill of what
    /// still stops (WRITE-46, WRITE-47, WRITE-50).
    Quits(QuitCmd),
}

impl Leaving {
    /// The steps of the quit ended zendo: the loop ends (WRITE-7).
    pub fn ends(&self) -> bool {
        self.ending.view().ends
    }

    /// The wait of the quit for its writes as the screen shows it (WRITE-41, WRITE-42).
    pub fn waiting(&self) -> Option<Waiting> {
        self.ending.waiting()
    }

    /// The core gave the services the notice of the quit (WRITE-46).
    pub fn noticed(&self) -> bool {
        self.ending.noticed()
    }

    /// The group keeps a wait of a quit.
    pub fn waits(&self) -> bool {
        self.ending.waits()
    }

    /// A change in order waits or runs, as the runtime told it during the quit (WRITE-7).
    pub fn in_order(&self) -> Option<bool> {
        self.ending.in_order()
    }

    /// The quit still waits (WRITE-7, WRITE-44).
    pub fn holds(&self, writes_done: bool) -> bool {
        self.ending.holds(writes_done)
    }

    /// The programs and works that still stop after the notice of the quit (WRITE-46).
    pub fn stopping(&self) -> Option<usize> {
        self.ending.stopping()
    }

    /// The user forced the close in the window of the quit (WRITE-44).
    pub fn forced(&self) -> bool {
        self.ending.forced()
    }

    /// The window of the quit at `now`, while it shows (WRITE-42, WRITE-43).
    pub fn window(&self, now: Instant) -> Option<Window> {
        self.ending.window(now)
    }

    /// The words of the writes that failed, for the terminal after a forced close (WRITE-54).
    pub fn failed_words(&self) -> Vec<String> {
        self.ending.failed_words()
    }

    /// The time of the next change of the line of the wait (WRITE-41, WRITE-42).
    pub fn wake_at(&self) -> Option<Instant> {
        self.ending.wake_at()
    }

    /// The group takes a message (MSG-3).
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let Msg::Ending(msg) = msg;
        let outs = self.ending.update(msg).into_iter();
        outs.map(|out| match out {
            ending::Out::Quit { again } => Out::Quit { again },
            ending::Out::EndActions => Out::EndActions,
            ending::Out::Settle => Out::Settle,
            ending::Out::Again(again) => Out::Again(again),
            ending::Out::Back => Out::Back,
            ending::Out::Notice => Out::Quits(QuitCmd::Notice),
            ending::Out::Kill => Out::Quits(QuitCmd::Kill),
        })
        .collect()
    }
}

#[cfg(test)]
#[path = "leaving_group_tests.rs"]
mod tests;
