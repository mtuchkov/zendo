//! The messages of the library of documents (ADR 0008): the actions on files that the tree and
//! the questions about a file ask for, and the structure file as the runtime read it. The answer is
//! an `Effect`, the out-message of the library to its parent.
use super::{Effect, Files, TreeAct};
use crate::docs::disk::StructureNow;
use ratatui::crossterm::event::KeyEvent;
use std::path::PathBuf;

/// A message of the library.
#[derive(Clone, Debug)]
pub enum Msg {
    /// A file action from the tree; `works`: the agent of the worktree answers now, so a popup
    /// asks first.
    Tree { act: TreeAct, works: bool },
    /// The answer of the popup: `y` goes on, any other key drops the action.
    Confirm(bool),
    /// A key while a question about a file is open, with its action of `[question]`, in the
    /// repository `root`.
    Prompt { key: KeyEvent, act: Option<crate::keys::QuestionAct>, root: PathBuf },
    /// `project-structure.toml` as the runtime read it; the tree view `saved` and `all` of the state.
    Structure { now: Box<StructureNow>, saved: String, all: bool },
}

impl Files {
    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        let said = match msg {
            Msg::Tree { act, works } => self.tree_act(act, works),
            Msg::Confirm(yes) => self.key_confirm(yes),
            Msg::Prompt { key, act, root } => self.key_prompt(key, act, &root),
            Msg::Structure { now, saved, all } => self.structure_loaded(*now, &saved, all),
        };
        said.into_iter().collect()
    }
}
