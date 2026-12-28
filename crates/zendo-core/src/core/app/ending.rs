//! The ending of the loop as a component (COMP-1, WRITE-7): the loop tells the core that it leaves
//! at an error of its draw, and that the writes of the exit ended; its parent, the leaving group,
//! passes the steps of the quit up to the root, which runs them, and the ending keeps what they
//! decided, which the loop reads through a query of the root (CORE-3). It keeps the wait of the
//! quit for its writes too: since when it waits, the files, and whether the user gave them up at
//! the offer after `NO_ANSWER` with no answer (WRITE-41, WRITE-42).
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// A wait of the quit with no answer of its writes for this long offers the quit key, which ends
/// zendo without them (WRITE-42; the 10 s limit of attention, Nielsen 1993).
pub const NO_ANSWER: Duration = Duration::from_secs(10);

/// What the core knows of the ending: whether the steps of the quit ended zendo, and the wait of
/// the quit for its writes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ending {
    ends: bool,
    /// The wait of the quit for its writes, while a quit is asked (WRITE-7, WRITE-41).
    wait: Option<Wait>,
    /// A change in order waits or runs, as the runtime told it at the last quit (WRITE-7).
    in_order: bool,
    /// What the user gave up at the offer: it stays given up across the steps of the quit, also
    /// when they keep zendo open, until no write waits any more (WRITE-42).
    given_up: Option<GivenUp>,
    /// The words of the writes in order that failed while the quit is asked, for the terminal
    /// after the exit (WRITE-43, FAIL-6).
    failed: Vec<String>,
}

/// The writes that the user gave up at the offer (WRITE-42).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct GivenUp {
    /// The files that the quit waited for then.
    files: Vec<PathBuf>,
    /// The changes in order are given up with them: they can wait behind a write given up.
    in_order: bool,
}

/// The wait of a quit for its writes.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Wait {
    /// The time of the quit.
    since: Instant,
    /// The time of the last message of the wait: the screen counts the seconds up to it.
    at: Instant,
    /// The last change of the files that the quit waits for: a write answered.
    answered: Instant,
    /// The files that the quit waits for now.
    files: Vec<PathBuf>,
    /// Each file that the quit waited for since its start.
    seen: Vec<PathBuf>,
}

/// What the screen shows of the wait of the quit (WRITE-41, WRITE-42).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    /// The whole seconds since the quit.
    pub seconds: u64,
    /// The whole seconds with no answer, once they reach `NO_ANSWER`: the line offers the quit key.
    pub offer: Option<u64>,
    /// The files that the quit waits for; none when it waits only for changes in order.
    pub files: Vec<PathBuf>,
    /// The files written since the quit, of `total`.
    pub written: usize,
    pub total: usize,
}

/// The facts of a step for the wait of the quit: whether a quit is asked, the files that it waits
/// for, whether no write of user data waits, and the time of the step. Only the core builds it
/// (CORE-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Follow {
    pub(in crate::core) quit: bool,
    pub(in crate::core) files: Vec<PathBuf>,
    pub(in crate::core) done: bool,
    pub(in crate::core) now: Instant,
}

/// The words of a write in order that failed while the quit is asked. Only the core builds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure(pub(in crate::core) String);

/// The quit key at its time, while the quit waits. Only the core builds it (CORE-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pressed(pub(in crate::core) Instant);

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
    /// The writes of the exit ended, or its time limit did: the steps of the quit run (WRITE-7).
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
    /// does an end that the steps of the quit decided before (WRITE-7, WRITE-43).
    Follow(Follow),
    /// The quit key while the quit waits: after `NO_ANSWER` with no answer it gives the writes up;
    /// before, it does nothing (WRITE-42).
    QuitKey(Pressed),
    /// A write in order failed while the quit is asked: the terminal after the exit names it
    /// (WRITE-43, FAIL-6).
    Failed(Failure),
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
                vec![Out::Settle]
            }
            Msg::Settled(Decided(ends)) => {
                self.ends = ends;
                Vec::new()
            }
            Msg::Follow(follow) => {
                self.follow(follow);
                Vec::new()
            }
            Msg::InOrder(busy) => {
                if let Some(wait) = self.wait.as_mut().filter(|_| self.in_order != busy) {
                    wait.answered = wait.answered.max(wait.at);
                }
                self.in_order = busy;
                Vec::new()
            }
            Msg::QuitKey(Pressed(now)) => {
                self.quit_key(now);
                Vec::new()
            }
            Msg::Failed(Failure(words)) => {
                self.failed.push(words);
                Vec::new()
            }
        }
    }

    /// The wait follows the facts of a step: it starts at the quit, and each change of its files
    /// is an answer; the time of the wait only goes forward.
    fn follow(
        &mut self,
        Follow {
            quit,
            files,
            now,
            done,
        }: Follow,
    ) {
        // A file given up stays given up only while its write waits; the changes in order stay
        // given up until the runtime tells that none waits (WRITE-42).
        if let Some(given) = self.given_up.as_mut() {
            given.files.retain(|file| files.contains(file));
        }
        let none_left = self.given_up.as_ref().is_some_and(|g| g.files.is_empty());
        if !self.in_order && (done || none_left) {
            self.given_up = None;
        }
        if !quit {
            (self.ends, self.wait) = (false, None);
            self.failed.clear();
            return;
        }
        let wait = self.wait.get_or_insert_with(|| Wait {
            since: now,
            at: now,
            answered: now,
            files: Vec::new(),
            seen: Vec::new(),
        });
        wait.at = wait.at.max(now);
        if wait.files != files {
            wait.answered = wait.answered.max(now);
            let new: Vec<PathBuf> = files
                .iter()
                .filter(|file| !wait.seen.contains(file))
                .cloned()
                .collect();
            wait.seen.extend(new);
            wait.files = files;
        }
    }

    /// The quit key after `NO_ANSWER` with no answer gives up the files that the quit waits for
    /// now, with those given up before, and the changes in order, which can wait behind them;
    /// before the offer it does nothing (WRITE-42).
    fn quit_key(&mut self, now: Instant) {
        let Some(wait) = self
            .wait
            .as_ref()
            .filter(|wait| now >= wait.answered + NO_ANSWER)
        else {
            return;
        };
        let mut given = self.given_up.take().unwrap_or_default();
        given.files.extend(
            wait.files
                .iter()
                .filter(|file| !given.files.contains(file))
                .cloned()
                .collect::<Vec<_>>(),
        );
        given.in_order = true;
        self.given_up = Some(given);
    }

    /// The quit still waits for something that the user did not give up: a change in order, or,
    /// while `writes_done` is false, a file that was not given up (WRITE-7, WRITE-42).
    pub fn holds(&self, writes_done: bool) -> bool {
        let Some(given) = &self.given_up else {
            return self.in_order || !writes_done;
        };
        let files = self.wait.as_ref().map_or(&[][..], |wait| &wait.files[..]);
        let new_file = files.iter().any(|file| !given.files.contains(file));
        (self.in_order && !given.in_order) || (!writes_done && new_file)
    }

    /// The wait of the quit as the screen shows it; none with no quit (WRITE-41, WRITE-42).
    pub fn waiting(&self) -> Option<Waiting> {
        let wait = self.wait.as_ref()?;
        let silent = wait.at.saturating_duration_since(wait.answered);
        Some(Waiting {
            seconds: wait.at.saturating_duration_since(wait.since).as_secs(),
            offer: (silent >= NO_ANSWER).then_some(silent.as_secs()),
            files: wait.files.clone(),
            written: wait.seen.len() - wait.files.len(),
            total: wait.seen.len(),
        })
    }

    /// The ending keeps writes that the user gave up: it wants the fact of the changes in order
    /// also with no quit asked, until they end (WRITE-42).
    pub fn gave_up(&self) -> bool {
        self.given_up.is_some()
    }

    /// The ending keeps a wait of a quit, or writes that the user gave up: it follows each step.
    pub fn waits(&self) -> bool {
        self.wait.is_some() || self.given_up.is_some()
    }

    /// The words of the writes in order that failed while the quit is asked (WRITE-43).
    pub fn failed(&self) -> &[String] {
        &self.failed
    }

    /// A change in order waits or runs, as the runtime told it at the last quit (WRITE-7).
    pub fn in_order(&self) -> bool {
        self.in_order
    }

    /// The time of the next change of the line of the wait: the next whole second of its count, or
    /// the offer (WRITE-41, WRITE-42).
    pub fn wake_at(&self) -> Option<Instant> {
        let wait = self.wait.as_ref()?;
        let seconds = wait.at.saturating_duration_since(wait.since).as_secs();
        let tick = wait.since + Duration::from_secs(seconds + 1);
        let offer = Some(wait.answered + NO_ANSWER).filter(|at| *at > wait.at);
        Some(offer.map_or(tick, |offer| offer.min(tick)))
    }

    /// What the loop reads of the ending (VIEW-1).
    pub fn view(&self) -> Shown {
        Shown { ends: self.ends }
    }
}

#[cfg(test)]
#[path = "ending_tests.rs"]
mod tests;
