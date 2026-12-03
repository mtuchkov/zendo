//! The background processes as a component (COMP-1, COMP-4; docs/zendo/background.md, ADR 0016):
//! the list that the chat shows, the stop of one, and the question at the quit. The parent finds
//! the groups in the process tree and the thread of each (COMP-7); the component keeps the list
//! and tells what to signal and what to say.
use crate::procs::{self, Proc};
use std::time::{Duration, Instant};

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
}

/// A message of the background processes.
#[derive(Clone, Debug)]
pub enum Msg {
    /// A scan of the process tree: the new groups with their threads, the processes, and the
    /// groups of the list that are still there (BG-1, BG-7, BG-9).
    Scanned { found: Vec<Bg>, procs: Vec<Proc>, exist: Vec<u32>, at: Instant },
    /// `×`: stop one group and the processes that it started (BG-3).
    Stop { pgid: u32, at: Instant },
    /// A click on a name: the whole command in its chat (BG-8).
    Show { pgid: u32, at: Instant },
    /// The runtime did not signal the group: it is not a background process (BG-3).
    Refused { pgid: u32, label: String },
    /// The quit: the first one asks while processes run (BG-4).
    /// `ok`: the key of `ok` in the keymap, which the question names (KEYMAP-11).
    Quit { at: Instant, ok: Option<String> },
    /// A key right after the question: `ok` stops them, `esc` leaves them running (BG-4).
    Answer { ok: bool, esc: bool, at: Instant },
    /// `⏵` and `⏷`: the list opens and closes (BG-11).
    ToggleList,
}

/// What the background processes tell their parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Send the signal to the group (BG-3, BG-9).
    Signal { pgid: u32, force: bool, label: String },
    /// A line in the chat of the thread `key` (BG-7, BG-8).
    Info { key: String, text: String },
    /// A line for the status bar.
    Flash(String),
    /// The quit goes on, or stays asked (BG-4).
    MayQuit(bool),
    /// The key answered the question: quit now.
    Quit,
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
    if s < 60 { format!("{s} s") } else { format!("{} min", s / 60) }
}

impl Background {
    pub fn list(&self) -> &Vec<Bg> {
        &self.list
    }

    pub fn quit_asked(&self) -> Option<Instant> {
        self.quit_asked
    }

    pub fn open(&self) -> bool {
        self.open
    }

    /// The background processes of the thread `key`.
    pub fn of<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a Bg> + 'a {
        self.list.iter().filter(move |b| b.key == key)
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Scanned { found, procs, exist, at } => self.scanned(found, &procs, &exist, at),
            Msg::Stop { pgid, at } => match self.list.iter_mut().find(|b| b.pgid == pgid && b.stopping.is_none()) {
                Some(b) => {
                    b.stopping = Some(at);
                    vec![Out::Signal { pgid, force: false, label: b.label.clone() }]
                }
                None => Vec::new(),
            },
            Msg::Show { pgid, at } => self.list.iter().find(|b| b.pgid == pgid).map(|b| Out::Info { key: b.key.clone(), text: format!("runs in the background since {} ago: {}", ran(since(at, b.started)), b.label) }).into_iter().collect(),
            Msg::Refused { pgid, label } => {
                self.list.retain(|b| b.pgid != pgid);
                vec![Out::Flash(format!("zendo did not stop {label}: its group {pgid} is not a background process"))]
            }
            Msg::Quit { at, ok } => self.quit(at, ok),
            Msg::Answer { ok, esc, at } => self.answer(ok, esc, at),
            Msg::ToggleList => {
                self.open = !self.open;
                Vec::new()
            }
        }
    }

    fn scanned(&mut self, found: Vec<Bg>, procs: &[Proc], exist: &[u32], at: Instant) -> Vec<Out> {
        for b in found {
            if !self.list.iter().any(|seen| seen.pgid == b.pgid) {
                self.list.push(b);
            }
        }
        let (alive, ended): (Vec<Bg>, Vec<Bg>) = std::mem::take(&mut self.list).into_iter().partition(|b| procs::alive(procs, b.pgid) || exist.contains(&b.pgid));
        self.list = alive;
        let ended = ended.into_iter().map(|b| Out::Info { text: format!("{} ended · {}", b.label, ran(since(at, b.started))), key: b.key });
        let late = self.list.iter().filter(|b| b.stopping.is_some_and(|t| since(at, t) >= FORCE_AFTER));
        ended.chain(late.map(|b| Out::Signal { pgid: b.pgid, force: true, label: b.label.clone() }).collect::<Vec<_>>()).collect()
    }

    /// While background processes run, the first quit asks; a second quit stops them (BG-4).
    fn quit(&mut self, at: Instant, ok: Option<String>) -> Vec<Out> {
        if self.list.is_empty() || self.quit_asked.is_some_and(|t| since(at, t) < crate::session::QUIT_AGAIN) {
            let stops = self.list.iter().map(|b| Out::Signal { pgid: b.pgid, force: false, label: b.label.clone() });
            return stops.chain([Out::MayQuit(true)]).collect();
        }
        (self.quit_asked, self.quit_open) = (Some(at), true);
        let n = self.list.len();
        let (s, run, them) = if n == 1 { ("", "runs", "it") } else { ("es", "run", "them") };
        let ok = ok.map(|key| format!(" or {key}")).unwrap_or_default();
        vec![Out::Flash(format!("{n} background process{s} {run}: quit again{ok} stops {them}, esc leaves {them} running")), Out::MayQuit(false)]
    }

    /// `ok` or `esc` right after the question: quit, and with `esc` leave them running. Another
    /// key gives nothing back: it goes on as usual.
    fn answer(&mut self, ok: bool, esc: bool, at: Instant) -> Vec<Out> {
        if !std::mem::take(&mut self.quit_open) || self.quit_asked.is_none_or(|t| since(at, t) >= crate::session::QUIT_AGAIN) || !(ok || esc) {
            return Vec::new();
        }
        if esc && !ok {
            self.list.clear();
        }
        vec![Out::Quit]
    }
}

#[cfg(test)]
#[path = "background_tests.rs"]
mod tests;
