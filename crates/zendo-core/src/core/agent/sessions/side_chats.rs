//! The side chats and the forks of the agent sessions, the tabs of the second row of the chat pane,
//! as a component (ASIDE, FORK, ADR 0032, ADR 0033). A side chat is a read-only fork of a thread
//! that lives while zendo runs; a fork is a child zendo session that works in its own worktree and
//! stays. The parent asks the agent for the forks, and keeps the threads and the chat inputs: a tab
//! names the slot of its own chat input (ASIDE-12). The side chats ask the runtime about the
//! checkouts of the forks, and decide what the answer about an edit of a fork does (`forks`).
use crate::core::shared::agent::{SidesView, Tab, fork_id, is_side};
use crate::core::shared::{Outgoing, SESSIONS};
use crate::text::session_ids as ids;
use std::mem;
use std::path::PathBuf;
use std::time::Instant;

/// The first words of a side chat on its tab (ASIDE-9).
const NAME_WORDS: usize = 4;

mod forks;
mod names;
mod tabs;
pub use crate::core::shared::agent::SideOut as Out;
use crate::core::shared::agent::{FORK_ASK, MOST_TABS as MOST, TAB_CONFIRM as CONFIRM};
#[cfg(test)]
pub use forks::ForkEdit;
pub use forks::{Cmd, Permission, Told};
pub use names::{BOUNDARY, fork_boundary, fork_tree};

/// One tab of the second row: a side chat or a fork.
#[derive(Clone, Debug, Default)]
pub struct Side {
    key: String,
    /// Its number in its agent session, from 1 for a side chat (ASIDE-9).
    n: usize,
    /// The first words of its first question (ASIDE-9).
    name: Option<String>,
    /// The slot of its own chat input (ASIDE-12).
    input: usize,
    /// Its first question, while the fork is made.
    pending: Option<Outgoing>,
    /// The boundary went to its fork (ASIDE-3, FORK-11).
    bounded: bool,
    /// The zendo session id of a fork; none: a side chat (FORK-1).
    fork: Option<usize>,
    /// The session of a side chat whose agent stopped: its next question forks it again (ASIDE-24).
    refork: Option<String>,
    /// The fork of its session went to the agent and its session did not come yet (FORK-13).
    asked: Option<Asked>,
}

/// The last fork that a tab asked for: its ticket and the session that it copies (TICKET-1,
/// FORK-25).
#[derive(Clone, Debug)]
struct Asked {
    ticket: u64,
    from: String,
}

impl Side {
    /// The slot of its chat input. Only the tests read it: the root reads the facts (`Tab`).
    #[cfg(test)]
    pub fn input(&self) -> usize {
        self.input
    }

    /// The zendo session id of a fork; none: a side chat.
    pub fn fork(&self) -> Option<usize> {
        self.fork
    }

    /// The text of its tab: `side 1` or the id of the fork, and the first words of its first
    /// question (ASIDE-9).
    pub fn label(&self) -> String {
        let head = match self.fork {
            Some(id) => ids::show(id),
            None => format!("side {}", self.n),
        };
        match &self.name {
            Some(name) => format!("{head} {name}"),
            None => head,
        }
    }

    /// The tab as a fact.
    fn tab(&self) -> Tab {
        Tab {
            key: self.key.clone(),
            label: self.label(),
            input: self.input,
            fork: self.fork,
            name: self.name.clone(),
        }
    }

    /// Name it by the first words of `question`, once.
    fn name_by(&mut self, question: &str) {
        if self.name.is_none() {
            let words: Vec<&str> = question.split_whitespace().take(NAME_WORDS).collect();
            self.name = (!words.is_empty()).then(|| words.join(" "));
        }
    }
}

/// The side chats and the forks of each agent session, and the tab that shows.
#[derive(Debug, Default)]
pub struct SideChats {
    of: [Vec<Side>; SESSIONS],
    /// The tab that shows in each agent session; none: its thread.
    shown: [Option<String>; SESSIONS],
    /// The last number of a side chat of each agent session.
    last: [usize; SESSIONS],
    /// The notices of the forks for the thread of each agent session (FORK-2, FORK-16).
    tells: [Vec<String>; SESSIONS],
    /// The chat inputs that the tabs got: the next one is `SESSIONS + inputs`.
    inputs: usize,
    /// An action that waits for its second press, and when the first came (FORK-19, HISTORY-12).
    confirm: Option<(String, Instant)>,
    /// The last ticket of a fork that a tab asked for (TICKET-1).
    tickets: u64,
}

/// A message of the side chats.
#[derive(Debug)]
pub enum Msg {
    /// A new side chat of agent session `session`, shown (ASIDE-8, ASIDE-22).
    Open { session: usize },
    /// The fork `id` of agent session `session` as a tab; `show`: it shows (FORK-1, FORK-5).
    OpenFork {
        session: usize,
        id: usize,
        show: bool,
    },
    /// Show the tab `key` in agent session `session`, or its thread with none (ASIDE-11).
    Show { session: usize, key: Option<String> },
    /// The tab after the one that shows in agent session `session`, or before it with `back`.
    Step { session: usize, back: bool },
    /// Close the tab `key`; its agent session shows its thread (ASIDE-4, ASIDE-19, FORK-8).
    Close(String),
    /// A notice of a fork for the thread of agent session `session` (FORK-2, FORK-16).
    Tell { session: usize, text: String },
    /// The notices that wait for the thread of agent session `session` go.
    TakeTells(usize),
    /// The first question of the tab `key` waits for its fork.
    Forking { key: String, out: Box<Outgoing> },
    /// The first question of the tab `key` leaves it, and its fork waits no more: its session
    /// came, or the fork failed or stopped.
    TakePending(String),
    /// Fork the session `from` for the tab `key`, with the MCP servers of the thread `servers_of`
    /// (FORK-13, FORK-25).
    AskFork {
        key: String,
        from: String,
        servers_of: String,
        read_only: bool,
    },
    /// The agent copied the session `from` for the tab `key` as the answer `ticket` (FORK-25).
    Forked {
        key: String,
        ticket: u64,
        from: String,
    },
    /// A question goes to the fork of the tab `key`: the first one takes the boundary.
    Bound(String),
    /// The agent of the side chat `key` stopped: its next question forks the session `from`.
    Refork { key: String, from: String },
    /// The session that the next fork of the side chat `key` copies, which goes.
    TakeRefork(String),
    /// The action `what` at `at`: a second press within `CONFIRM` of the one that waits.
    Press { what: String, at: Instant },
    /// The action `what` waits for its second press since `at`.
    Pressed { what: String, at: Instant },
    /// Ask the runtime for the number of a new fork of agent session `parent`, from `start` up
    /// (FORK-7); the answer names `ticket`.
    AskNumber {
        parent: usize,
        start: usize,
        ticket: u64,
    },
    /// Ask the runtime which of the checkouts `dirs` has changes that are not committed (FORK-19,
    /// HISTORY-12); the answer names `ticket`.
    AskDirty { dirs: Vec<PathBuf>, ticket: u64 },
    /// A permission request of the agent of the fork `id`, as the agent told it, with the root of
    /// the repository: the side chats build the edit of the fork and ask the runtime whether it
    /// stays in its worktree (FORK-10).
    Permission(Box<Permission>),
    /// The answer of the runtime about the checkouts of the forks (COMP-6).
    Told(Told),
    /// An event of the agent came for the thread `key`: it is late when its side chat is closed.
    Late(String),
}

impl SideChats {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let out = match msg {
            Msg::Open { session } => self.open(session),
            Msg::OpenFork { session, id, show } => self.open_fork(session, id, show),
            Msg::Show { session, key } => self.show(session, key),
            Msg::Step { session, back } => self.step(session, back),
            Msg::Close(key) => self
                .close(&key)
                .map(|side| Out::Closed { input: side.input }),
            Msg::TakeTells(session) => Some(Out::Tells(mem::take(
                &mut self.tells[session.min(SESSIONS - 1)],
            ))),
            Msg::TakePending(key) => self.get_mut(&key).and_then(|side| {
                side.asked = None;
                side.pending.take().map(|out| Out::Pending(Box::new(out)))
            }),
            Msg::Bound(key) => self.get_mut(&key).and_then(|side| {
                (!mem::replace(&mut side.bounded, true)).then(|| {
                    Out::Boundary(
                        side.fork
                            .map_or_else(|| BOUNDARY.to_string(), fork_boundary),
                    )
                })
            }),
            Msg::TakeRefork(key) => self
                .get_mut(&key)
                .and_then(|side| side.refork.take())
                .map(Out::Refork),
            Msg::AskNumber {
                parent,
                start,
                ticket,
            } => Some(Out::Ask(Cmd::Number {
                parent,
                start,
                ticket,
            })),
            Msg::AskDirty { dirs, ticket } => Some(Out::Ask(Cmd::Dirty { dirs, ticket })),
            Msg::Permission(p) => Some(Out::Ask(Cmd::Edit(forks::edit_of(*p)))),
            Msg::Told(told) => Some(forks::told(told)),
            Msg::AskFork {
                key,
                from,
                servers_of,
                read_only,
            } => self.ask_fork(key, from, servers_of, read_only),
            Msg::Forked { key, ticket, from } => self.forked(&key, ticket, &from),
            Msg::Late(key) => {
                (is_side(&key) && self.session_of(&key).is_none()).then_some(Out::Late(key))
            }
            Msg::Press { what, at } => self
                .confirm
                .take()
                .filter(|(w, first)| *w == what && at.saturating_duration_since(*first) < CONFIRM)
                .map(|_| Out::Again),
            msg => {
                self.change(msg);
                None
            }
        };
        out.into_iter().collect()
    }

    /// The messages that tell nothing back.
    fn change(&mut self, msg: Msg) {
        match msg {
            Msg::Tell { session, text } => self.tells[session.min(SESSIONS - 1)].push(text),
            Msg::Forking { key, out } => {
                if let Some(side) = self.get_mut(&key) {
                    side.name_by(&out.question);
                    side.pending = Some(*out);
                }
            }
            Msg::Refork { key, from } => {
                if let Some(side) = self.get_mut(&key) {
                    side.refork = Some(from);
                }
            }
            Msg::Pressed { what, at } => self.confirm = Some((what, at)),
            _ => {}
        }
    }

    /// The tabs of agent session `s`.
    pub fn of(&self, s: usize) -> &[Side] {
        &self.of[s.min(SESSIONS - 1)]
    }

    /// What the tab row draws of agent session `s`: its tabs as facts, and the key of the tab
    /// that shows (VIEW-1, ASIDE-9).
    pub fn view(&self, s: usize) -> SidesView<'_> {
        SidesView {
            tabs: self.of(s).iter().map(Side::tab).collect(),
            shown: self.shown(s),
        }
    }

    /// The tab `key` as a fact, if it is open.
    pub fn tab(&self, key: &str) -> Option<Tab> {
        self.get(key).map(Side::tab)
    }

    /// The key of the tab that shows in agent session `s`, if one does.
    pub fn shown(&self, s: usize) -> Option<&str> {
        self.shown[s.min(SESSIONS - 1)].as_deref()
    }

    /// The tab `key`.
    pub fn get(&self, key: &str) -> Option<&Side> {
        self.of.iter().flatten().find(|x| x.key == key)
    }

    /// The agent session of the tab `key`.
    /// The fork of the session of the tab `key` went to the agent, and its session did not come
    /// yet (FORK-13).
    pub fn fork_asked(&self, key: &str) -> bool {
        self.of
            .iter()
            .flatten()
            .any(|x| x.key == key && x.asked.is_some())
    }

    /// The fork of the session `from` for the tab `key`, with a new ticket that the tab keeps as
    /// its last ask; none for a tab that is not open (FORK-13, TICKET-1).
    fn ask_fork(
        &mut self,
        key: String,
        from: String,
        servers_of: String,
        read_only: bool,
    ) -> Option<Out> {
        let ticket = self.tickets + 1;
        let side = self.get_mut(&key)?;
        side.asked = Some(Asked {
            ticket,
            from: from.clone(),
        });
        self.tickets = ticket;
        Some(Out::Fork {
            key,
            from,
            servers_of,
            read_only,
            ticket,
        })
    }

    /// The copy of the session `from` came for the tab `key` as the answer `ticket`: it opens when
    /// it answers the last ask of the tab and copies the session of that ask (FORK-25); none for an
    /// answer that the tab waits for no more, of a closed tab or an earlier ask (TICKET-1).
    fn forked(&self, key: &str, ticket: u64, from: &str) -> Option<Out> {
        let asked = self
            .get(key)?
            .asked
            .as_ref()
            .filter(|a| a.ticket == ticket)?;
        let key = key.to_string();
        Some(if asked.from == from {
            Out::ForkCame(key)
        } else {
            Out::ForkOfOther(key)
        })
    }

    pub fn session_of(&self, key: &str) -> Option<usize> {
        self.of.iter().position(|l| l.iter().any(|x| x.key == key))
    }

    /// The open forks of every agent session: the session and the fork.
    pub fn forks(&self) -> impl Iterator<Item = (usize, &Side)> {
        self.of
            .iter()
            .enumerate()
            .flat_map(|(s, l)| l.iter().filter(|x| x.fork.is_some()).map(move |x| (s, x)))
    }

    /// The number of the open forks of agent session `s` (ASIDE-22).
    pub fn forks_of(&self, s: usize) -> usize {
        self.of(s).iter().filter(|x| x.fork.is_some()).count()
    }

    /// The zendo sessions of the open forks (FORK-18).
    pub fn fork_ids(&self) -> Vec<usize> {
        self.forks().filter_map(|(_, x)| x.fork()).collect()
    }

    /// The zendo sessions of the tabs of forks, also of a fork whose first question did not go yet
    /// (ATTN-13).
    pub fn fork_tabs(&self) -> Vec<usize> {
        self.of
            .iter()
            .flatten()
            .filter_map(|x| fork_id(&x.key))
            .collect()
    }

    fn get_mut(&mut self, key: &str) -> Option<&mut Side> {
        self.of.iter_mut().flatten().find(|x| x.key == key)
    }
}

#[cfg(test)]
#[path = "side_chats_tests.rs"]
mod tests;
