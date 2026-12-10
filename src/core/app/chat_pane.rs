//! The chat pane as a container: one chat input for each agent session, and the slash commands of
//! the agent, which are the same for all sessions (ADR 0011). The chat pane does not see the app.
use super::{Chip, Composer, ComposerMsg, SESSIONS};
use crate::agent::Command;
use crate::setup::state::InputDraft;
use std::collections::BTreeMap;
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
        Self { sessions: (0..SESSIONS).map(|_| AgentSession::default()).collect(), tabs: BTreeMap::new(), blank: Composer::default(), commands: Vec::new(), saved: BTreeMap::new(), seen: BTreeMap::new(), changed: None }
    }
}

/// A message of the chat pane.
#[derive(Debug)]
pub enum Msg {
    /// The slash commands of the agent go to the input of every session.
    Commands(Vec<Command>),
    /// A message of the chat input of agent session `session`: its changes, its edits, its chip
    /// window.
    Input { session: usize, msg: ComposerMsg },
    Edit { session: usize, msg: crate::core::chat_input::Msg },
    Window { session: usize, msg: crate::core::chat_input::window::Msg },
    /// The name of the image at `path` labels its chip (CLAUDE-38, CLAUDE-47).
    LabelImage { path: std::path::PathBuf, name: String },
    /// The inputs from the drafts of the state, at the start.
    Load(BTreeMap<usize, InputDraft>),
    /// The time is this: the pane looks whether its drafts changed, and whether they are due.
    Tick(Instant),
    /// The drafts went to the state.
    Saved,
    /// The tab with the input of slot `n` closed: its input goes (ASIDE-12).
    Forget(usize),
}

/// What the chat pane tells its parent.
#[derive(Debug)]
pub enum Out {
    Input(crate::core::app::ComposerOut),
    Edit(crate::core::chat_input::Out),
    Window(crate::core::chat_input::window::Out),
    /// The drafts changed and then stayed for `DRAFT_PAUSE`: time to save them.
    Due,
}

impl ChatPane {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Commands(list) => self.set_commands(list),
            Msg::Input { session, msg } => return self.composer_mut(session).update(msg).into_iter().map(Out::Input).collect(),
            Msg::Edit { session, msg } => return crate::core::chat_input::update(self.composer_mut(session), msg).into_iter().map(Out::Edit).collect(),
            Msg::Window { session, msg } => return crate::core::chat_input::window::update(self.composer_mut(session), msg).into_iter().map(Out::Window).collect(),
            Msg::LabelImage { path, name } => self.label_image(&path, &name),
            Msg::Load(drafts) => self.load(&drafts),
            Msg::Tick(now) => return self.due(now).then_some(Out::Due).into_iter().collect(),
            Msg::Saved => self.mark_saved(),
            Msg::Forget(n) => drop(self.tabs.remove(&n)),
        }
        Vec::new()
    }

    /// The input of slot `n`: of an agent session, or of a tab (ASIDE-12).
    pub fn composer(&self, n: usize) -> &Composer {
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
        for c in self.sessions.iter_mut().map(|s| &mut s.composer).chain(self.tabs.values_mut()) {
            c.update(ComposerMsg::Commands(self.commands.clone()));
            c.update(ComposerMsg::UpdateSlash);
        }
    }

    /// The session whose input has a chip that `f` picks.
    fn session_with(&self, f: impl Fn(&Chip) -> bool) -> Option<usize> {
        let tabs = self.tabs.iter().map(|(n, c)| (*n, c));
        self.sessions.iter().map(|s| &s.composer).enumerate().chain(tabs).find(|(_, c)| c.chips().iter().any(&f)).map(|(n, _)| n)
    }

    /// The name of the image at `path` labels its chip, in the input of the session where the
    /// user pasted it, while the chip is there (CLAUDE-38, CLAUDE-47).
    fn label_image(&mut self, path: &std::path::Path, name: &str) {
        let has = |c: &Chip| matches!(&c.attach, Some(crate::agent::Attachment::Image(p)) if p == path);
        let Some(n) = self.session_with(has) else { return };
        let c = self.composer_mut(n);
        if let Some(old) = c.chips().iter().find(|c| has(c)).map(|c| c.label.clone()) {
            c.update(ComposerMsg::RenameChip { old, base: format!("Image: {name}") });
        }
    }

    /// The drafts of the sessions that have something in their input.
    pub fn drafts(&self) -> BTreeMap<usize, InputDraft> {
        self.sessions.iter().enumerate().filter(|(_, s)| !s.composer.is_blank()).map(|(n, s)| (n, s.composer.draft())).collect()
    }

    /// The inputs from the drafts of the state, at the start.
    fn load(&mut self, drafts: &BTreeMap<usize, InputDraft>) {
        for (n, d) in drafts.iter().filter(|(n, _)| **n < SESSIONS) {
            self.sessions[*n].composer.update(ComposerMsg::Load(d.clone()));
            self.sessions[*n].composer.update(ComposerMsg::Commands(self.commands.clone()));
        }
        self.saved = self.drafts();
        self.seen = self.saved.clone();
    }

    /// The time at which the drafts that changed are due for their save.
    pub fn due_at(&self) -> Option<Instant> {
        self.changed.filter(|_| self.seen != self.saved).map(|at| at + DRAFT_PAUSE)
    }

    /// True when the drafts changed and then stayed for `DRAFT_PAUSE`: time to save them.
    fn due(&mut self, now: Instant) -> bool {
        let drafts = self.drafts();
        if drafts != self.seen {
            self.seen = drafts;
            self.changed = Some(now);
            return false;
        }
        self.seen != self.saved && self.changed.is_some_and(|t| now.duration_since(t) >= DRAFT_PAUSE)
    }

    /// The drafts went to the state.
    fn mark_saved(&mut self) {
        self.saved = self.drafts();
        self.seen = self.saved.clone();
        self.changed = None;
    }
}

#[cfg(test)]
#[path = "chat_pane_tests.rs"]
mod tests;
