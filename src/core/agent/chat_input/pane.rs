//! The chat pane as a container: one chat input for each agent session, and the slash commands of
//! the agent, which are the same for all sessions (ADR 0011). The chat pane does not see the app.
//! It asks the runtime for what an input needs (COMP-6): the input and the chip window do not
//! know their slot, the pane does.
use super::{Cmd, Composer, ComposerMsg, ComposerOut, EditMsg, EditOut, News};
use crate::core::agent::chat_input;
use crate::core::agent::chat_input::composer::window;
use crate::core::shared::agent::{Attachment, Command};
use crate::core::shared::state::InputDraft;
use crate::core::shared::{At, Chip, SESSIONS, Ticket};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How long the input stays unchanged before its draft goes to the state.
pub const DRAFT_PAUSE: Duration = Duration::from_secs(2);

/// What an agent session has in the chat pane: its chat input.
#[derive(Default)]
pub struct AgentSession {
    composer: Composer,
}

pub struct ChatPane {
    sessions: Vec<AgentSession>,
    /// The chat input of each tab of a side chat or a fork, by its slot (ASIDE-12).
    tabs: BTreeMap<usize, Composer>,
    /// The input of a slot that has none: empty.
    blank: Composer,
    commands: Vec<Command>,
    /// The drafts in the state, and the last ones that the pane saw, with the time of their change.
    saved: BTreeMap<usize, InputDraft>,
    seen: BTreeMap<usize, InputDraft>,
    changed: Option<Instant>,
}

impl Default for ChatPane {
    fn default() -> Self {
        Self {
            sessions: (0..SESSIONS).map(|_| AgentSession::default()).collect(),
            tabs: BTreeMap::new(),
            blank: Composer::default(),
            commands: Vec::new(),
            saved: BTreeMap::new(),
            seen: BTreeMap::new(),
            changed: None,
        }
    }
}

/// A message of the chat pane.
#[derive(Debug)]
pub enum Msg {
    /// The slash commands of the agent go to the input of every session.
    Commands(Vec<Command>),
    /// A message of the chat input of agent session `session`: its changes, its edits, its chip
    /// window.
    Input {
        session: usize,
        msg: ComposerMsg,
    },
    Edit {
        session: usize,
        msg: EditMsg,
    },
    Window {
        session: usize,
        msg: window::Msg,
    },
    /// The name of the image at `path` labels its chip (CLAUDE-38, CLAUDE-47).
    LabelImage {
        path: PathBuf,
        name: String,
    },
    /// The inputs from the drafts of the state, at the start.
    Load(BTreeMap<usize, InputDraft>),
    /// The time of the update came: the pane looks whether its drafts changed, and whether they
    /// are due.
    Tick,
    /// The drafts go to the state: the pane gives them, and they count as saved (CLAUDE-45).
    Save,
    /// The tab with the input of slot `n` closed: its input goes (ASIDE-12).
    Forget(usize),
    /// Text pasted into the chat: the runtime tells whether it names dropped files (CLAUDE-16).
    Pasted(String),
    /// What the runtime tells the inputs (COMP-6).
    News(News),
}

/// What the chat pane tells its parent.
#[derive(Debug)]
pub enum Out {
    /// What the input of slot `session` tells.
    Input {
        session: usize,
        out: ComposerOut,
    },
    Edit {
        session: usize,
        out: EditOut,
    },
    /// A line of the chip window for the status bar.
    Flash(String),
    /// The open of the file of a chip of slot `session` with this ticket is old: a new one
    /// replaced it, or the window closed (TICKET-6, TICKET-7).
    Cancel {
        session: usize,
        ticket: Ticket,
    },
    /// A command for the runtime (COMP-6).
    Do(Cmd),
    /// The files of the repository came for the suggestions of slot `session`: the root gives
    /// them to the input with the templates of the docs group (COMP-7).
    FilesListed {
        session: usize,
        files: Vec<PathBuf>,
    },
    /// The answer to `Pasted`: the root puts the text or its files into the active input, and
    /// plays the input that waited for it (TEXT-18).
    Dropped {
        text: String,
        files: Option<Vec<PathBuf>>,
    },
    /// The drafts changed and then stayed for `DRAFT_PAUSE`: time to save them.
    Due,
    /// The drafts of the sessions that have something in their input, for the state (CLAUDE-45).
    Drafts(BTreeMap<usize, InputDraft>),
}

/// What the input of slot `session` tells: the list of the files goes to the runtime.
fn input_said(session: usize, out: ComposerOut) -> Out {
    match out {
        ComposerOut::ListFiles => Out::Do(Cmd::ListFiles { session }),
        // The callers of the input read the others.
        out @ (ComposerOut::Label(_)
        | ComposerOut::Text(_)
        | ComposerOut::Pick(_)
        | ComposerOut::At(_)
        | ComposerOut::Slash
        | ComposerOut::Question(_)
        | ComposerOut::Message(..)
        | ComposerOut::Context(_)
        | ComposerOut::Attach(_)
        | ComposerOut::Copied(_)
        | ComposerOut::Took) => Out::Input { session, out },
    }
}

/// What the chip window of slot `session` tells: the open of a file goes to the runtime.
fn window_said(session: usize, out: window::Out) -> Out {
    match out {
        window::Out::Fetch {
            ticket,
            label,
            path,
            image,
        } => Out::Do(Cmd::OpenChip {
            session,
            ticket,
            label,
            path,
            image,
        }),
        window::Out::Flash(text) => Out::Flash(text),
        window::Out::Cancel(ticket) => Out::Cancel { session, ticket },
    }
}

impl ChatPane {
    /// The message goes to its input, at the time `at` of the message of the root (MSG-3).
    pub fn update(&mut self, msg: Msg, at: At) -> Vec<Out> {
        match msg {
            Msg::Commands(list) => self.set_commands(list),
            Msg::Input { session, msg } => {
                let outs = self.composer_mut(session).update(msg);
                return outs.into_iter().map(|o| input_said(session, o)).collect();
            }
            Msg::Edit { session, msg } => {
                let outs = chat_input::update(self.composer_mut(session), msg, at);
                return outs
                    .into_iter()
                    .map(|out| Out::Edit { session, out })
                    .collect();
            }
            Msg::Window { session, msg } => return self.window(session, msg, at),
            Msg::LabelImage { path, name } => self.label_image(&path, &name),
            Msg::Load(drafts) => self.load(&drafts),
            Msg::Tick => return Vec::from_iter(self.due(at.instant).then_some(Out::Due)),
            Msg::Save => {
                self.mark_saved();
                return vec![Out::Drafts(self.saved.clone())];
            }
            Msg::Forget(n) => drop(self.tabs.remove(&n)),
            Msg::Pasted(text) => return vec![Out::Do(Cmd::DroppedFiles { text })],
            Msg::News(news) => return self.news(news, at),
        }
        Vec::new()
    }

    /// A message of the chip window of slot `session`.
    fn window(&mut self, session: usize, msg: window::Msg, at: At) -> Vec<Out> {
        let outs = window::update(self.composer_mut(session), msg, at);
        outs.into_iter().map(|o| window_said(session, o)).collect()
    }

    /// An answer of the runtime: the text of a chip goes to its window; the files of the
    /// repository and the files of a paste go to the root, which adds what the inputs do not
    /// know (COMP-7).
    fn news(&mut self, news: News, at: At) -> Vec<Out> {
        match news {
            News::ChipOpened {
                session,
                ticket,
                label,
                opened,
            } => self.window(
                session,
                window::Msg::Opened {
                    ticket,
                    label,
                    opened,
                },
                at,
            ),
            News::FilesListed { session, files } => vec![Out::FilesListed { session, files }],
            News::Dropped { text, files } => vec![Out::Dropped { text, files }],
        }
    }

    /// The input of slot `n`: of an agent session, or of a tab (ASIDE-12).
    pub(in crate::core::agent::chat_input) fn composer(&self, n: usize) -> &Composer {
        match n {
            n if n < SESSIONS => &self.sessions[n].composer,
            n => self.tabs.get(&n).unwrap_or(&self.blank),
        }
    }

    fn composer_mut(&mut self, n: usize) -> &mut Composer {
        if n < SESSIONS {
            return &mut self.sessions[n].composer;
        }
        let commands = &self.commands;
        self.tabs.entry(n).or_insert_with(|| {
            let mut c = Composer::default();
            c.update(ComposerMsg::Commands(commands.clone()));
            c
        })
    }

    /// The slash commands of the agent go to the input of every session.
    fn set_commands(&mut self, list: Vec<Command>) {
        self.commands = list;
        for c in self
            .sessions
            .iter_mut()
            .map(|s| &mut s.composer)
            .chain(self.tabs.values_mut())
        {
            c.update(ComposerMsg::Commands(self.commands.clone()));
            c.update(ComposerMsg::UpdateSlash);
        }
    }

    /// The session whose input has a chip that `f` picks.
    fn session_with(&self, f: impl Fn(&Chip) -> bool) -> Option<usize> {
        let tabs = self.tabs.iter().map(|(n, c)| (*n, c));
        self.sessions
            .iter()
            .map(|s| &s.composer)
            .enumerate()
            .chain(tabs)
            .find(|(_, c)| c.chips().iter().any(&f))
            .map(|(n, _)| n)
    }

    /// The name of the image at `path` labels its chip, in the input of the session where the
    /// user pasted it, while the chip is there (CLAUDE-38, CLAUDE-47).
    fn label_image(&mut self, path: &Path, name: &str) {
        let has = |c: &Chip| matches!(&c.attach, Some(Attachment::Image(p)) if p == path);
        let Some(n) = self.session_with(has) else {
            return;
        };
        let c = self.composer_mut(n);
        if let Some(old) = c.chips().iter().find(|c| has(c)).map(|c| c.label.clone()) {
            c.update(ComposerMsg::RenameChip {
                old,
                base: format!("Image: {name}"),
            });
        }
    }

    /// The drafts of the sessions that have something in their input.
    fn drafts(&self) -> BTreeMap<usize, InputDraft> {
        self.sessions
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.composer.is_blank())
            .map(|(n, s)| (n, s.composer.draft()))
            .collect()
    }

    /// The inputs from the drafts of the state, at the start.
    fn load(&mut self, drafts: &BTreeMap<usize, InputDraft>) {
        for (n, d) in drafts.iter().filter(|(n, _)| **n < SESSIONS) {
            self.sessions[*n]
                .composer
                .update(ComposerMsg::Load(d.clone()));
            self.sessions[*n]
                .composer
                .update(ComposerMsg::Commands(self.commands.clone()));
        }
        self.saved = self.drafts();
        self.seen = self.saved.clone();
    }

    /// The time at which the drafts that changed are due for their save.
    pub fn due_at(&self) -> Option<Instant> {
        self.changed
            .filter(|_| self.seen != self.saved)
            .map(|at| at + DRAFT_PAUSE)
    }

    /// True when the drafts changed and then stayed for `DRAFT_PAUSE`: time to save them.
    fn due(&mut self, now: Instant) -> bool {
        let drafts = self.drafts();
        if drafts != self.seen {
            self.seen = drafts;
            self.changed = Some(now);
            return false;
        }
        self.seen != self.saved
            && self
                .changed
                .is_some_and(|t| now.duration_since(t) >= DRAFT_PAUSE)
    }

    /// The drafts went to the state.
    fn mark_saved(&mut self) {
        self.saved = self.drafts();
        self.seen = self.saved.clone();
        self.changed = None;
    }
}

#[cfg(test)]
#[path = "pane_tests.rs"]
mod tests;
