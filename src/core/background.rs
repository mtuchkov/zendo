//! The background processes as a component (COMP-1, COMP-4; docs/zendo/background.md, ADR 0016):
//! the list that the chat shows, the stop of one, and the question at the quit. The scans of the
//! runtime come to the component: the component finds the new groups, and the parent finds the
//! thread of each (COMP-7, COMP-9); the component keeps the list and tells what to signal and what
//! to say.
use crate::procs::{self, Proc};
use crate::session::QUIT_AGAIN;
use std::mem;
use std::path::PathBuf;
use std::time::{Duration, Instant};

mod view;

/// A background process that the chat shows.
#[derive(Clone, Debug)]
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
    /// The quit asked about the background processes at this time (BG-4).
    quit_asked: Option<Instant>,
    /// The next key answers the question of the quit: `enter` or `esc` (BG-4).
    quit_open: bool,
    /// The list of the background processes is open under `⏷` (BG-11).
    open: bool,
    /// A line of a stop did not go into the log of the agent in this run: the failure showed, and
    /// no success comes to end it (COMMAND-8, FAIL-1).
    log_failed: bool,
}

/// A message of the background processes; the parent gives beside it the time of its step
/// (MSG-3) and the processes of the terminals of the user.
#[derive(Clone, Debug)]
pub enum Msg {
    /// A scan of the runtime: the process of zendo, the processes of its tree, and the groups of
    /// the list that are still there (BG-1, BG-7, BG-9, BG-10).
    Procs {
        me: u32,
        procs: Vec<Proc>,
        exist: Vec<u32>,
    },
    /// The new groups of a scan, each with its thread, as the parent placed them (BG-1).
    Found(Vec<Bg>),
    /// `×`: stop one group and the processes that it started (BG-3).
    Stop(u32),
    /// A click on a name: the whole command in its chat (BG-8).
    Show(u32),
    /// The runtime did not signal the group: it is not a background process (BG-3).
    Refused { pgid: u32, label: String },
    /// The line of a stop did not go into the log `file` of the agent, with `error` (COMMAND-8).
    LogFailed { file: PathBuf, error: String },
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
    /// Find the thread of each new group of a scan, and give the groups back as `Found`
    /// (COMP-3, COMP-9).
    Place(Vec<Group>),
    /// A line in the chat of the thread `key` (BG-7, BG-8).
    Info { key: String, text: String },
    /// A line for the status bar.
    Flash(String),
    /// The quit goes on, or stays asked (BG-4).
    MayQuit(bool),
    /// The key answered the question: quit now.
    Quit,
}

/// A group of a scan that is not in the list yet: the parent finds its thread (BG-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub pgid: u32,
    /// The direct child of zendo that the group runs under: the agent or a Claude Code session.
    pub under: u32,
    /// What it runs, as the background line says it (BG-1).
    pub label: String,
    pub started: Instant,
}

/// A stopped process that does not end within this time ends by force (BG-9).
const FORCE_AFTER: Duration = Duration::from_secs(5);

/// The time since `from`, at `at`.
fn since(at: Instant, from: Instant) -> Duration {
    at.saturating_duration_since(from)
}

/// How long a process ran, as a line says it: `40 s`, `14 min`.
pub fn ran(d: Duration) -> String {
    let s = d.as_secs();
    if s < 60 {
        format!("{s} s")
    } else {
        format!("{} min", s / 60)
    }
}

impl Background {
    pub fn list(&self) -> &Vec<Bg> {
        &self.list
    }

    pub fn open(&self) -> bool {
        self.open
    }

    /// The background processes of the thread `key`.
    pub fn of<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a Bg> + 'a {
        self.list.iter().filter(move |b| b.key == key)
    }

    /// The component takes a message at `at`, the time of the step of the parent (MSG-3);
    /// `terminals` are the processes of the terminals of the user, whose subtrees hold no
    /// background process.
    pub fn update(&mut self, msg: Msg, at: Instant, terminals: &[u32]) -> Vec<Out> {
        match msg {
            Msg::Procs { me, procs, exist } => {
                let mut outs = self.scanned(&procs, &exist, at);
                let new = self.new_groups(&procs, me, terminals, at);
                outs.extend((!new.is_empty()).then_some(Out::Place(new)));
                outs
            }
            Msg::Found(found) => {
                for b in found {
                    if !self.list.iter().any(|seen| seen.pgid == b.pgid) {
                        self.list.push(b);
                    }
                }
                Vec::new()
            }
            Msg::Stop(pgid) => self.stop(pgid, at),
            Msg::Show(pgid) => self.show(pgid, at),
            Msg::Refused { pgid, label } => {
                self.list.retain(|b| b.pgid != pgid);
                let why = format!("its group {pgid} is not a background process");
                vec![Out::Flash(format!("zendo did not stop {label}: {why}"))]
            }
            Msg::LogFailed { file, error } => {
                let text = format!(
                    "zendo cannot write the stops into its log {}: {error}",
                    file.display()
                );
                (!mem::replace(&mut self.log_failed, true))
                    .then_some(Out::Flash(text))
                    .into_iter()
                    .collect()
            }
            Msg::Quit { ok } => self.quit(at, ok),
            Msg::Answer { ok, esc } => self.answer(ok, esc, at),
            Msg::ToggleList => {
                self.open = !self.open;
                Vec::new()
            }
        }
    }

    /// The groups that ended leave the list with a line in their chat, and a stop that did not
    /// end goes by force (BG-7, BG-9, BG-10).
    fn scanned(&mut self, procs: &[Proc], exist: &[u32], at: Instant) -> Vec<Out> {
        let runs = |b: &Bg| procs::alive(procs, b.pgid) || exist.contains(&b.pgid);
        let (alive, ended): (Vec<Bg>, Vec<Bg>) =
            mem::take(&mut self.list).into_iter().partition(runs);
        self.list = alive;
        let ended = ended.into_iter().map(|b| Out::Info {
            text: format!("{} ended · {}", b.label, ran(since(at, b.started))),
            key: b.key,
        });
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
