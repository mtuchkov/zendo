//! The language servers in the core (docs/zendo/language-servers.md, ADR 0037): for each checkout
//! and language, the state of its server, and the decisions that follow from it, with no IO. The
//! runtime looks for the languages of a checkout (`LspCmd::Look`), runs each server that
//! `running` names as a subscription, and tells its events (`News`). The core decides when a
//! server starts, stops and starts again, which documents it has, and times its requests.
//!
//! Design numbers (LSP-15, LSP-16): while the free memory is short (less than `ENOUGH_MEMORY`, or
//! unknown), a server of another checkout stops after `IDLE` with no request and at most
//! `MOST_SHORT` servers run; while it is enough, none stops for want of requests and at most
//! `MOST_ENOUGH` run; the core asks for the free memory at most once in `MEASURE_EVERY`; a request with no answer in `NO_ANSWER`, counted from the
//! last progress of a server that reads the code, and at most `MOST_WAIT`, counts as a failure of
//! its server; after the first failure a server starts again at once, after each next
//! one `AGAIN_AFTER` later.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::core::shared::Latest;
use crate::core::shared::lsp::client::{self, Answer, Kind};
use crate::core::shared::lsp::{Language, Options};

/// A server of another checkout with no request for this long stops (LSP-15, Design).
pub const IDLE: Duration = Duration::from_secs(10 * 60);
/// At most this many servers run while the free memory is short (LSP-15, User 2026-12-10).
pub const MOST_SHORT: usize = 5;
/// At most this many servers run while the free memory is enough (LSP-15, User 2026-12-10).
pub const MOST_ENOUGH: usize = 10;
/// The free memory that is enough (LSP-15, Design).
pub const ENOUGH_MEMORY: u64 = 4 << 30;
/// The core asks for the free memory at most this often, while a server of another checkout runs.
pub const MEASURE_EVERY: Duration = Duration::from_secs(30);
/// A request with no answer for this long: the server does not answer (LSP-16, Design).
pub const NO_ANSWER: Duration = Duration::from_secs(30);
/// A request waits at most this long, also while the progress of its server goes on (LSP-16,
/// Design).
pub const MOST_WAIT: Duration = Duration::from_secs(5 * 60);
/// After the first failure, a server starts again this long after each failure (LSP-16).
pub const AGAIN_AFTER: Duration = Duration::from_secs(60);
/// The first indexing of a server is over when no work of its progress was open for this long
/// (NAV-40, NAV-50): the phases of the start of a server, as the fetch, the scan and the
/// index of rust-analyzer, follow each other within it.
pub const SETTLE: Duration = Duration::from_secs(3);

/// The server of a language in a checkout.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key {
    pub checkout: PathBuf,
    pub language: String,
}

/// One start of a server: its key and the number of the start in the run. The events of an
/// earlier start of the same key do not count.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Run {
    pub key: Key,
    pub start: u32,
}

/// A server that the core wants to run: the identity of its subscription, and its program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    pub run: Run,
    pub command: Vec<String>,
    /// The `initializationOptions` of the server (LSP-23).
    pub options: Option<Options>,
    /// The times that the client waits for the server.
    pub limits: client::Limits,
}

/// The state of a server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// No server runs.
    Off,
    /// The runtime starts it; no event came yet.
    Starting,
    /// It reads the code since `since` (NAV-4).
    Reading {
        title: Option<String>,
        percent: Option<u32>,
        since: Instant,
    },
    Ready,
    /// It ended or does not answer; it starts again at `next` (LSP-16).
    Failed {
        reason: String,
        next: Instant,
    },
}

static OFF: State = State::Off;

/// The kind of answer that a request waits for: the places of a name or its calls, its hover, its
/// occurrences in its file, the symbols of the project, or the semantic tokens of a file, which
/// give the places of its comments of documentation (FILES-120). Each kind gives only the answer of
/// its latest request (TICKET-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    Places,
    Hover,
    Occurrences,
    Symbols,
    Tokens,
}

impl Want {
    pub const ALL: [Want; 5] = [
        Want::Places,
        Want::Hover,
        Want::Occurrences,
        Want::Symbols,
        Want::Tokens,
    ];

    pub fn of(kind: Kind) -> Want {
        match kind {
            Kind::Hover => Want::Hover,
            Kind::Highlights => Want::Occurrences,
            _ => Want::Places,
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// A server of the model.
#[derive(Clone, Debug)]
struct Server {
    start: u32,
    state: State,
    /// Its last request, or the last step while its checkout is active (LSP-15).
    used: Instant,
    /// The documents that it has, with the version of the text that it got (LSP-17).
    opened: BTreeMap<PathBuf, u64>,
    /// The requests that wait for an answer, by the ticket of the client, with their time.
    asks: BTreeMap<u64, Instant>,
    /// Its last progress while it reads the code, or its start: a server that reads the code holds
    /// its requests, and is alive while it tells its progress (LSP-16).
    heard: Instant,
    first: First,
}

/// The first indexing of a server since its start (NAV-40, NAV-50): only it holds the requests
/// back, not a later work. It begins with the first work of the progress, and it is over when no
/// work was open for `SETTLE` in a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum First {
    /// No work was open yet: nothing holds, and the wait for it has no end, so a first indexing
    /// that starts late, as at the first document, holds then.
    Before,
    /// A work is open.
    Open,
    /// No work is open since this time: the first indexing is over `SETTLE` after it.
    Quiet(Instant),
    Over,
}

impl First {
    /// The first indexing goes on: it holds the requests back.
    fn holds(self) -> bool {
        matches!(self, First::Open | First::Quiet(_))
    }

    /// After a progress at `at`: a work is open while `reading`.
    fn after(self, reading: bool, at: Instant) -> First {
        match (self, reading) {
            (First::Over, _) => First::Over,
            (_, true) => First::Open,
            (First::Open, false) => First::Quiet(at),
            (first, false) => first,
        }
    }

    /// The time at which the first indexing is over.
    fn ends_at(self) -> Option<Instant> {
        match self {
            First::Quiet(since) => Some(since + SETTLE),
            _ => None,
        }
    }

    /// At `now`: the first indexing is over `SETTLE` after its last work.
    fn at(self, now: Instant) -> First {
        match self.ends_at() {
            Some(end) if now >= end => First::Over,
            _ => self,
        }
    }
}

impl Server {
    /// The time at which a request of the server waited `NO_ANSWER` since it went or since the
    /// last progress, or `MOST_WAIT` since it went: the server does not answer then (LSP-16).
    /// None while no request waits.
    fn silent_at(&self) -> Option<Instant> {
        self.asks
            .values()
            .map(|asked| ((*asked).max(self.heard) + NO_ANSWER).min(*asked + MOST_WAIT))
            .min()
    }
}

/// The starts and the failures of a server in the run (LSP-16).
#[derive(Clone, Copy, Debug, Default)]
struct Count {
    starts: u32,
    failures: u32,
}

/// The servers of the run.
#[derive(Debug, Default)]
pub struct Lsp {
    langs: Vec<Language>,
    /// The checkout of the active agent session, while servers may run there.
    active: Option<PathBuf>,
    /// The languages that are on and found in each checkout; none while the look runs.
    looked: BTreeMap<PathBuf, Option<Vec<String>>>,
    servers: BTreeMap<Key, Server>,
    counts: BTreeMap<Key, Count>,
    /// The languages whose failure the flash line told (LSP-4).
    told: BTreeSet<String>,
    /// The latest request of each kind, in the order of `Want::ALL`: only its answer goes to the
    /// parent (TICKET-1).
    tickets: [Latest<()>; 5],
    /// The free memory that the runtime told last (LSP-15), and when the core asked for it.
    memory: Option<u64>,
    measured: Option<Instant>,
}

impl Lsp {
    /// The servers of the languages `langs` of `[lsp]`.
    pub fn of(langs: Vec<Language>) -> Self {
        Lsp {
            langs,
            ..Default::default()
        }
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let mut out = Vec::new();
        match msg {
            Msg::Follow(seen) => self.follow(seen, &mut out),
            Msg::News(News::Found { checkout, looked }, _) => {
                drop(self.looked.insert(checkout, Some(looked.on())))
            }
            Msg::News(News::Event(run, event), at) => self.event(run, event, at, &mut out),
            Msg::News(News::Memory(bytes), _) => self.memory = bytes,
            // A hover asks only the server that reads no code: while it does, nothing shows
            // (NAV-15).
            Msg::Ask {
                kind: Kind::Hover,
                ref path,
                ..
            } if !self.ready(path) => {}
            Msg::Ask {
                kind,
                path,
                line,
                column,
                at,
            } => self.ask(
                Want::of(kind),
                path,
                at,
                |ticket, path| client::Cmd::Ask {
                    ticket,
                    kind,
                    path,
                    line,
                    column,
                },
                &mut out,
            ),
            Msg::Other { path, other, at } => self.other(path, other, at, &mut out),
            Msg::Cancel(want) => self.cancel_ask(want, &mut out),
        }
        out
    }

    /// The state of the server of `key`.
    pub fn state(&self, key: &Key) -> &State {
        self.servers.get(key).map_or(&OFF, |s| &s.state)
    }

    /// The servers that run: the subscriptions of the core.
    pub fn running(&self) -> Vec<Wanted> {
        let command = |name: &str| {
            self.lang(name)
                .map(|l| l.command.clone())
                .unwrap_or_default()
        };
        let options = |name: &str| self.lang(name).and_then(|l| l.options.clone());
        let runs = self
            .servers
            .iter()
            .filter(|(_, s)| !matches!(s.state, State::Failed { .. }));
        runs.map(|(key, s)| Wanted {
            run: Run {
                key: key.clone(),
                start: s.start,
            },
            command: command(&key.language),
            options: options(&key.language),
            limits: client::LIMITS,
        })
        .collect()
    }

    /// A request of the kind `want` waits for its answer.
    #[cfg(test)]
    pub fn waiting(&self, want: Want) -> bool {
        self.tickets[want.index()].is_waiting()
    }

    fn latest_mut(&mut self, want: Want) -> &mut Latest<()> {
        &mut self.tickets[want.index()]
    }

    fn lang(&self, name: &str) -> Option<&Language> {
        self.langs.iter().find(|l| l.name == name)
    }
}

mod life;
mod msgs;
pub use msgs::{Held, Looked, LspCmd, Msg, News, Other, Out, Seen};
mod shows;
pub use shows::server_name;
mod sync;

#[cfg(test)]
#[path = "lsp_tests.rs"]
mod tests;
