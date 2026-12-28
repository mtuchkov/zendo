//! The background processes as a component (COMP-1, COMP-4; docs/zendo/background.md, ADR 0016):
//! the list that the chat shows, the stop of one, and the question at the quit. The scans of the
//! runtime come to the component: the component finds the new groups, and the root finds the
//! thread of each through the agent group (`Out::Processes`, COMP-7, COMP-9); the component keeps
//! the list and tells what to signal and what to say.
use crate::core::shared::LogFailure;
use crate::core::shared::procs::{self, Proc};
use crate::core::shared::session::QUIT_AGAIN;
use std::time::{Duration, Instant};
use std::{iter, mem};

mod view;
pub use view::ran;
use view::since;

/// A background process that the chat shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bg {
    pub pgid: u32,
    /// What it runs, as the background line says it (BG-1).
    pub label: String,
    pub started: Instant,
    /// The thread of the agent session that it belongs to.
    pub key: String,
    /// The user stopped it at this time; after `FORCE_AFTER` it ends by force (BG-9).
    pub stopping: Option<Instant>,
}

#[derive(Default)]
pub struct Background {
    list: Vec<Bg>,
    /// The new groups of the last scan, which wait for the parent to find their threads (BG-1).
    placing: Vec<Group>,
    /// The quit asked about the background processes at this time (BG-4).
    quit_asked: Option<Instant>,
    /// The next key answers the question of the quit: `enter` or `esc` (BG-4).
    quit_open: bool,
    /// The list of the background processes is open under `⏷` (BG-11).
    open: bool,
}

/// A message of the background processes; the parent gives beside it the time of its step
/// (MSG-3) and the processes of the terminals of the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// A scan of the runtime: the process of zendo, the processes of its tree, and the groups of
    /// the list that are still there (BG-1, BG-7, BG-9, BG-10).
    Procs {
        me: u32,
        procs: Vec<Proc>,
        exist: Vec<u32>,
    },
    /// The thread of each new group of the last scan, in the order of `Out::Place`; none where a
    /// step of the thread runs its command now, so that it is not in the background yet (BG-1).
    Placed(Vec<Option<String>>),
    /// New groups, each with its thread: a step of a test with no scan (BG-1).
    Found(Vec<Bg>),
    /// `×`: stop one group and the processes that it started (BG-3).
    Stop(u32),
    /// A click on a name: the whole command in its chat (BG-8).
    Show(u32),
    /// The runtime did not signal the group: it is not a background process (BG-3).
    Refused { pgid: u32, label: String },
    /// The line of a stop did not go into the log of the agent (COMMAND-8).
    LogFailed(LogFailure),
    /// The quit: the first one asks while processes run (BG-4).
    /// `ok`: the key of `ok` in the keymap, which the question names (KEYMAP-11).
    Quit { ok: Option<String> },
    /// A key right after the question: `ok` stops them, `esc` leaves them running (BG-4).
    Answer { ok: bool, esc: bool },
    /// `⏵` and `⏷`: the list opens and closes (BG-11).
    ToggleList,
}

/// A command of the background processes for the runtime (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Send the stop signal to the group, or the kill signal with `force`, and write it into the
    /// log of the agent; a group that is no background process gets none (BG-3, BG-9).
    Stop {
        pgid: u32,
        force: bool,
        label: String,
    },
}

/// What the background processes tell their parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// A command for the runtime (COMP-6).
    Do(Cmd),
    /// Find the thread of each new group of a scan, from the process that it runs under and its
    /// start, and give the threads back as `Placed` (COMP-3, COMP-9).
    Place(Vec<(u32, Instant)>),
    /// A line in the chat of the thread `key` (BG-7, BG-8).
    Info { key: String, text: String },
    /// Words for the agent of the thread `key`, which go with its next question (BG-15).
    Note { key: String, text: String },
    /// A line for the status bar.
    Flash(String),
    /// The line of a stop did not go into the log of the agent: the parent gives the failure to
    /// the owner of the log file, which shows it once in a run (COMMAND-8, FAIL-1, COMP-3).
    LogFailed(LogFailure),
    /// The quit goes on, or stays asked (BG-4).
    MayQuit(bool),
    /// The key answered the question: quit now.
    Quit,
}

/// A group of a scan that is not in the list yet: the parent finds its thread (BG-1).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Group {
    pgid: u32,
    /// The direct child of zendo that the group runs under: the agent or a Claude Code session.
    under: u32,
    /// What it runs, as the background line says it (BG-1).
    label: String,
    started: Instant,
}

/// A stopped process that does not end within this time ends by force (BG-9).
const FORCE_AFTER: Duration = Duration::from_secs(5);

impl Background {
    /// The component takes a message at `at`, the time of the step of the parent (MSG-3);
    /// `terminals` are the processes of the terminals of the user, whose subtrees hold no
    /// background process.
    pub fn update(&mut self, msg: Msg, at: Instant, terminals: &[u32]) -> Vec<Out> {
        match msg {
            Msg::Procs { me, procs, exist } => {
                let mut outs = self.scanned(&procs, &exist, at);
                self.placing = self.new_groups(&procs, me, terminals, at);
                let spots = self.placing.iter().map(|g| (g.under, g.started));
                let spots: Vec<_> = spots.collect();
                outs.extend((!spots.is_empty()).then_some(Out::Place(spots)));
                outs
            }
            // The keys come in the order of the spots of `Out::Place`, one for each group that
            // waits in `placing`; the root answers in the same step, so the order holds.
            Msg::Placed(keys) => {
                let placed = mem::take(&mut self.placing).into_iter().zip(keys);
                self.found(placed.filter_map(|(g, key)| key.map(|key| g.with(key))))
            }
            Msg::Found(found) => self.found(found),
            Msg::Stop(pgid) => self.stop(pgid, at),
            Msg::Show(pgid) => self.show(pgid, at),
            Msg::Refused { pgid, label } => {
                self.list.retain(|b| b.pgid != pgid);
                let why = format!("its group {pgid} is not a background process");
                vec![Out::Flash(format!("zendo did not stop {label}: {why}"))]
            }
            Msg::LogFailed(failure) => vec![Out::LogFailed(failure)],
            Msg::Quit { ok } => self.quit(at, ok),
            Msg::Answer { ok, esc } => self.answer(ok, esc, at),
            Msg::ToggleList => {
                self.open = !self.open;
                Vec::new()
            }
        }
    }

    /// The new groups join the list, each once.
    fn found(&mut self, found: impl IntoIterator<Item = Bg>) -> Vec<Out> {
        for b in found {
            if !self.list.iter().any(|seen| seen.pgid == b.pgid) {
                self.list.push(b);
            }
        }
        Vec::new()
    }

    /// The groups that ended leave the list with a line in their chat, and a note for its agent
    /// where the user stopped them; a stop that did not end goes by force (BG-7, BG-9, BG-10,
    /// BG-15).
    fn scanned(&mut self, procs: &[Proc], exist: &[u32], at: Instant) -> Vec<Out> {
        let runs = |b: &Bg| procs::alive(procs, b.pgid) || exist.contains(&b.pgid);
        let (alive, ended): (Vec<Bg>, Vec<Bg>) =
            mem::take(&mut self.list).into_iter().partition(runs);
        self.list = alive;
        let ended = ended.into_iter().flat_map(|b| ended_outs(b, at));
        let late = self
            .list
            .iter()
            .filter(|b| b.stopping.is_some_and(|t| since(at, t) >= FORCE_AFTER));
        let force = late.map(|b| signal(b, true)).collect::<Vec<_>>();
        ended.chain(force).collect()
    }

    /// The background processes under `me` that the list does not have, out of the subtrees of
    /// the `terminals` (BG-1, BG-2).
    fn new_groups(&self, procs: &[Proc], me: u32, terminals: &[u32], at: Instant) -> Vec<Group> {
        let new = procs::groups(procs, me, terminals);
        let new = new
            .into_iter()
            .filter(|g| !self.list.iter().any(|b| b.pgid == g.pgid));
        new.map(|g| Group {
            started: at.checked_sub(Duration::from_secs(g.secs)).unwrap_or(at),
            pgid: g.pgid,
            under: g.under,
            label: g.label,
        })
        .collect()
    }

    fn stop(&mut self, pgid: u32, at: Instant) -> Vec<Out> {
        let open = self
            .list
            .iter_mut()
            .find(|b| b.pgid == pgid && b.stopping.is_none());
        open.map(|b| {
            b.stopping = Some(at);
            signal(b, false)
        })
        .into_iter()
        .collect()
    }

    fn show(&self, pgid: u32, at: Instant) -> Vec<Out> {
        let b = self.list.iter().find(|b| b.pgid == pgid);
        let text = |b: &Bg| {
            format!(
                "runs in the background since {} ago: {}",
                ran(since(at, b.started)),
                b.label
            )
        };
        b.map(|b| Out::Info {
            key: b.key.clone(),
            text: text(b),
        })
        .into_iter()
        .collect()
    }

    /// While background processes run, the first quit asks; a second quit stops them (BG-4).
    fn quit(&mut self, at: Instant, ok: Option<String>) -> Vec<Out> {
        let again = self.quit_asked.is_some_and(|t| since(at, t) < QUIT_AGAIN);
        if self.list.is_empty() || again {
            let stops = self.list.iter().map(|b| signal(b, false));
            return stops.chain([Out::MayQuit(true)]).collect();
        }
        (self.quit_asked, self.quit_open) = (Some(at), true);
        let n = self.list.len();
        let (s, run, them) = if n == 1 {
            ("", "runs", "it")
        } else {
            ("es", "run", "them")
        };
        let ok = ok.map(|key| format!(" or {key}")).unwrap_or_default();
        let text = format!(
            "{n} background process{s} {run}: quit again{ok} stops {them}, esc leaves {them} running"
        );
        vec![Out::Flash(text), Out::MayQuit(false)]
    }

    /// `ok` or `esc` right after the question: quit, and with `esc` leave them running. Another
    /// key gives nothing back: it goes on as usual.
    fn answer(&mut self, ok: bool, esc: bool, at: Instant) -> Vec<Out> {
        let late = self.quit_asked.is_none_or(|t| since(at, t) >= QUIT_AGAIN);
        if !mem::take(&mut self.quit_open) || late || !(ok || esc) {
            return Vec::new();
        }
        if esc && !ok {
            self.list.clear();
        }
        vec![Out::Quit]
    }
}

impl Group {
    /// The group in the thread `key` (BG-1).
    fn with(self, key: String) -> Bg {
        Bg {
            pgid: self.pgid,
            label: self.label,
            started: self.started,
            key,
            stopping: None,
        }
    }
}

/// The line of the end of `b` in its chat, and the note for the agent of its thread when the user
/// stopped it: else the agent sees only the exit code of the signal (BG-7, BG-15).
fn ended_outs(b: Bg, at: Instant) -> impl Iterator<Item = Out> {
    let note = b.stopping.map(|_| Out::Note {
        key: b.key.clone(),
        text: format!(
            "The user stopped the background process `{}` in zendo: it did not end by itself.",
            b.label
        ),
    });
    let line = Out::Info {
        text: format!("{} ended · {}", b.label, ran(since(at, b.started))),
        key: b.key,
    };
    iter::once(line).chain(note)
}

/// The signal to the group of `b`: the stop, or the kill with `force` (BG-3, BG-9).
fn signal(b: &Bg, force: bool) -> Out {
    Out::Do(Cmd::Stop {
        pgid: b.pgid,
        force,
        label: b.label.clone(),
    })
}

#[cfg(test)]
#[path = "background_tests.rs"]
mod tests;
