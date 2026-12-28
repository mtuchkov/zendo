//! The ending of the loop as a component (COMP-1, WRITE-7): the loop tells the core that it leaves
//! at an error of its draw, and that the writes of the exit ended; its parent, the leaving group,
//! passes the steps of the quit up to the root, which runs them, and the ending keeps what they
//! decided, which the loop reads through a query of the root (CORE-3). It keeps the wait of the
//! quit for its writes too (`ending_wait.rs`): since when it waits, the files, the writes that
//! failed, and the window of the quit with its answers (WRITE-41 to WRITE-45, WRITE-49).
use std::path::PathBuf;
use std::time::Instant;

#[path = "ending_wait.rs"]
mod wait;
use wait::Wait;
pub use wait::{Again, Answer, Failed, NO_ANSWER, QuitCmd, STOP_LIMIT, Waiting, Window};

/// What the core knows of the ending: whether the steps of the quit ended zendo, and the wait of
/// the quit for its writes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ending {
    ends: bool,
    /// The wait of the quit for its writes, while a quit is asked (WRITE-7, WRITE-41).
    wait: Option<Wait>,
}

/// The facts of a step for the wait of the quit: whether a quit is asked, the files that it waits
/// for, and the time of the step. Only the core builds it (CORE-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Follow {
    pub(in crate::core) quit: bool,
    pub(in crate::core) files: Vec<PathBuf>,
    /// The texts of documents whose write failed, until a write saves them (WRITE-43).
    pub(in crate::core) unsaved: Vec<PathBuf>,
    /// No write of user data waits (`cli::writes_done`).
    pub(in crate::core) writes_done: bool,
    /// The step returned a change in order: the fact of the runtime about them is old until it
    /// tells it again (WRITE-46).
    pub(in crate::core) ordered: bool,
    pub(in crate::core) now: Instant,
}

/// An answer of the window of the quit at its time, from its key or its button. Only the core
/// builds it (CORE-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chosen(pub(in crate::core) Answer, pub(in crate::core) Instant);

/// What the ending shows to the loop (VIEW-1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// The steps of the quit ended zendo: the loop ends.
    pub ends: bool,
}

/// A message of the ending.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The loop leaves with no exit, at an error of its draw: the texts that wait go to the
    /// writer, as at a quit (WRITE-7).
    WayOut,
    /// The steps of the quit run, before the wait for the writes (WRITE-7).
    Settle,
    /// Quit, as the quit key does, also when a quit is asked already: a step of a test with no
    /// key (decision D3 of #188).
    Quit,
    /// The run ends with no steps of the quit, as a test ends it: the actions that wait get their
    /// events, and the log is written (RESP-9, TELEM-9).
    EndActions,
    /// The steps of the quit decided: zendo ends, or it stays open (SESSIONS-6). Only the core
    /// sends it, with what its steps of the quit decided; the runtime cannot build it (CORE-3).
    Settled(Decided),
    /// The end of a step: the wait of the quit follows its facts; with no quit it ends, and so
    /// does an end that the steps of the quit decided before (WRITE-7).
    Follow(Follow),
    /// A write failed while the quit waits: the window of the quit shows it (WRITE-43).
    Failed(Failed),
    /// An answer of the window of the quit: try again, force the close, or back (WRITE-44,
    /// WRITE-45, WRITE-49).
    Chosen(Chosen),
    /// The runtime tells, after the notice of the quit, how many programs and works still stop
    /// (WRITE-46, WRITE-48).
    Stopping(usize),
    /// The runtime tells, while a quit is asked, whether a change in order waits or runs: a write
    /// of the config, a file operation, a write of a file of zendo (WRITE-7). Its end is an answer.
    InOrder(bool),
}

/// What the steps of the quit decided: true when zendo ends. Only the core builds it, so the
/// runtime cannot end the loop with no steps of the quit (CORE-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decided(pub(in crate::core) bool);

/// What the ending tells its parent (COMP-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Quit, as the quit key does; with no `again`, unless a quit is asked already.
    Quit { again: bool },
    /// The actions that wait get their events (RESP-9).
    EndActions,
    /// Run the steps of the quit, and tell the ending what they decided.
    Settle,
    /// Send the failed writes of the window again, each as `Again` says (WRITE-45).
    Again(Vec<Again>),
    /// The window of the quit goes, and so does the quit: zendo takes input again (WRITE-49).
    Back,
    /// Give the services the notice of the quit (WRITE-46).
    Notice,
    /// Kill what still stops after the limit of the stop (WRITE-47, WRITE-50).
    Kill,
}

impl Ending {
    /// Take the message `msg` of the parent.
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::WayOut => vec![Out::Quit { again: false }],
            Msg::Quit => vec![Out::Quit { again: true }],
            Msg::EndActions => vec![Out::EndActions],
            Msg::Settle => {
                self.ends = false;
                self.wait.iter_mut().for_each(Wait::settle);
                vec![Out::Settle]
            }
            Msg::Settled(Decided(ends)) => {
                self.ends = ends;
                Vec::new()
            }
            Msg::Follow(follow) => self.follow(follow),
            Msg::Failed(failed) => {
                self.wait
                    .iter_mut()
                    .for_each(|wait| wait.failed(failed.clone()));
                Vec::new()
            }
            Msg::Chosen(Chosen(answer, now)) => self.chosen(answer, now),
            Msg::InOrder(busy) => {
                self.wait.iter_mut().for_each(|wait| wait.in_order(busy));
                Vec::new()
            }
            Msg::Stopping(count) => {
                self.wait.iter_mut().for_each(|wait| wait.stop(count));
                Vec::new()
            }
        }
    }

    /// The wait follows the facts of a step: it starts at the quit and ends with it (WRITE-7).
    fn follow(&mut self, follow: Follow) -> Vec<Out> {
        let Follow {
            quit,
            files,
            unsaved,
            writes_done,
            ordered,
            now,
        } = follow;
        if !quit {
            (self.ends, self.wait) = (false, None);
            return Vec::new();
        }
        let wait = self.wait.get_or_insert_with(|| Wait::new(now));
        wait.follow(files, unsaved, now);
        if ordered {
            wait.settle();
        }
        // Once the steps of the quit decided it, the ending decides the notice and the kill
        // (WRITE-46, WRITE-47, CORE-3).
        let decided = self.ends.then(|| wait.decide(writes_done, now)).flatten();
        decided
            .map(|cmd| match cmd {
                QuitCmd::Notice => Out::Notice,
                QuitCmd::Kill => Out::Kill,
            })
            .into_iter()
            .collect()
    }

    /// An answer of the window, while it shows at `now` (WRITE-44, WRITE-45, WRITE-49).
    fn chosen(&mut self, answer: Answer, now: Instant) -> Vec<Out> {
        let offered = |wait: &&mut Wait| {
            wait.window(now)
                .is_some_and(|window| window.answers().contains(&answer))
        };
        let Some(wait) = self.wait.as_mut().filter(offered) else {
            return Vec::new();
        };
        match answer {
            Answer::Again => vec![Out::Again(wait.again(now))],
            Answer::Force => {
                wait.force();
                Vec::new()
            }
            Answer::Back => vec![Out::Back],
        }
    }

    /// The quit still waits: for a failed write in the window, a change in order, or, while
    /// `writes_done` is false, a write of user data; not once the user forced the close (WRITE-7,
    /// WRITE-44).
    pub fn holds(&self, writes_done: bool) -> bool {
        self.wait
            .as_ref()
            .is_some_and(|wait| wait.holds(writes_done))
    }

    /// The wait of the quit as the line shows it; none with no quit (WRITE-41).
    pub fn waiting(&self) -> Option<Waiting> {
        self.wait.as_ref().map(Wait::waiting)
    }

    /// The window of the quit at `now`: the writes that failed and those with no answer for
    /// `NO_ANSWER`; none while it does not show (WRITE-42, WRITE-43).
    pub fn window(&self, now: Instant) -> Option<Window> {
        self.wait.as_ref()?.window(now)
    }

    /// The user forced the close in the window of the quit (WRITE-44).
    pub fn forced(&self) -> bool {
        self.wait.as_ref().is_some_and(Wait::forced)
    }

    /// The core gave the services the notice of the quit (WRITE-46).
    pub fn noticed(&self) -> bool {
        self.wait.as_ref().is_some_and(Wait::noticed)
    }

    /// The ending keeps a wait of a quit: it follows each step.
    pub fn waits(&self) -> bool {
        self.wait.is_some()
    }

    /// The words of the writes that failed, for the terminal after a forced close (WRITE-54).
    pub fn failed_words(&self) -> Vec<String> {
        self.wait
            .as_ref()
            .map(Wait::failed_words)
            .unwrap_or_default()
    }

    /// The programs and works that still stop after the notice of the quit, as the runtime told
    /// it (WRITE-46).
    pub fn stopping(&self) -> Option<usize> {
        self.wait.as_ref().and_then(Wait::stopping)
    }

    /// A change in order waits or runs, as the runtime told it during the quit (WRITE-7); none
    /// until it told it after the steps of the quit, which ask for it again (WRITE-46).
    pub fn in_order(&self) -> Option<bool> {
        self.wait.as_ref().and_then(Wait::in_order_fact)
    }

    /// The time of the next change of the line or the window: the next whole second of the count,
    /// or the window (WRITE-41, WRITE-42).
    pub fn wake_at(&self) -> Option<Instant> {
        self.wait.as_ref().and_then(Wait::wake_at)
    }

    /// What the loop reads of the ending (VIEW-1).
    pub fn view(&self) -> Shown {
        Shown { ends: self.ends }
    }
}

#[cfg(test)]
#[path = "ending_tests.rs"]
mod tests;
