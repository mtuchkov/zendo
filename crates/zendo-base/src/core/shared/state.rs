//! The data of the local state in `.zendo/db.json`, with no IO (`setup::state` reads and writes the
//! file): theme, Claude thread ids, and per-file work:
//! engaged visits, the text you last worked on (the base for delta), and recaps.

use super::saved_tabs::Saved;
use crate::core::shared::history::History;
use crate::core::shared::place::Place;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Default, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    pub theme: String,
    /// Thread ids per agent command, then per note.
    #[serde(default)]
    pub threads: BTreeMap<String, BTreeMap<String, String>>,
    #[serde(default = "yes")]
    pub focus_dim: bool,
    #[serde(default = "yes")]
    pub show_recap: bool,
    /// The layout preset of earlier versions ("standard" or "wide"): kept for the file, not used;
    /// the side panels follow the width of the window (SIDE-5).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub layout: String,
    /// Pane widths in columns, set by dragging: "tree", "chat", "delta".
    #[serde(default)]
    pub widths: BTreeMap<String, u16>,
    /// The file tree pane is open, and shows every .md (true) or only `**/docs/**` (false).
    #[serde(default)]
    pub tree: bool,
    #[serde(default)]
    pub tree_all: bool,
    /// Tree view: "structure", "docs" or "all". Empty: structure when the repo has one, else docs.
    #[serde(default)]
    pub tree_view: String,
    /// The agent session of the chat: 0 to SESSIONS - 1 (F6 to F10).
    #[serde(default)]
    pub session: usize,
    /// The next number of a fork, by agent command and agent session: no number goes twice (FORK-7).
    #[serde(default)]
    pub fork_numbers: BTreeMap<String, usize>,
    /// The width of the text column, set with `alt-=` and `alt--`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<u16>,
    /// The width of the code column, set with `alt-=` and `alt--` on a code file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_column: Option<u16>,
    /// Per file, keyed by the repo-relative path.
    #[serde(default)]
    pub files: BTreeMap<String, FileState>,
    /// The files that the user opened in the note pane, the most recent first (FIND-2, FIND-4).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recent: Vec<Opened>,
    /// The last document of each agent session as an older zendo kept it apart: the start makes it
    /// the first tab of a session with no tab, and no later write keeps it (FILES-50, ADR 0054).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub session_docs: BTreeMap<usize, LastDoc>,
    /// The moves that zendo made, from the repo root: they pair the two places of a move in the
    /// worktree changed view, also after a restart (FILES-87).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub moves: Vec<(String, String)>,
    /// The tabs of the note pane of each agent session; the active tab is its last document
    /// (TABS-3, TABS-13).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub session_tabs: BTreeMap<usize, Saved>,
    /// The name of each Claude session that has one, keyed by its session ID (NAMES-3).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub names: BTreeMap<String, String>,
    /// The messages of the user: of each zendo session, and the common history (HISTORY-3).
    #[serde(default, skip_serializing_if = "History::is_empty")]
    pub history: History,
    /// The chat input of each agent session, kept across a restart (CLAUDE-45, ADR 0011).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub drafts: BTreeMap<usize, InputDraft>,
}

/// The chat input of an agent session: its text, its chips, and the context of the next question.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InputDraft {
    #[serde(default)]
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chips: Vec<DraftChip>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub about: String,
}

/// A chip of a draft: its label, its text, and its file or image.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DraftChip {
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub image: bool,
}

/// A file that the user opened in the note pane, and when.
#[derive(Clone, Serialize, Deserialize)]
pub struct Opened {
    pub path: String,
    pub at: DateTime<Local>,
}

/// A tab of an agent session, and its last document: its path without the worktree, and the state
/// of its view: the rendered rows, the place of the cursor in the text (DOC-4), the other end of a
/// selection of read mode, and write mode (TABS-25).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LastDoc {
    pub path: String,
    #[serde(default)]
    pub scroll: usize,
    #[serde(default)]
    pub row: usize,
    #[serde(default)]
    pub col: usize,
    /// The place of the read cursor in the text: a source line and a char (DOC-4). A state
    /// without it gives the rows above.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<(usize, usize)>,
    /// The other end of the selection of read mode: a row and a char (TABS-25).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<(usize, usize)>,
    /// The tab is in write mode (TABS-25).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub write: bool,
}

impl LastDoc {
    /// The place of the screen where the document of the tab shows again (TABS-25, DOC-4).
    pub fn place(&self) -> Place {
        Place::At {
            scroll: self.scroll,
            row: self.row,
            col: self.col,
            text: self.text,
            anchor: self.anchor,
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct FileState {
    /// Visits that counted as work: an edit, or many scrolls and clicks.
    #[serde(default)]
    pub visits: u32,
    #[serde(default)]
    pub edits: u32,
    #[serde(default)]
    pub interactions: u32,
    #[serde(default)]
    pub worked_at: Option<DateTime<Local>>,
    /// The text at the end of the last visit that counted. Delta starts here.
    #[serde(default)]
    pub seen: Option<Snapshot>,
    #[serde(default)]
    pub recap: Option<Recap>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub hash: String,
    pub text: String,
    pub at: DateTime<Local>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Recap {
    pub text: String,
    /// The note text the recap describes.
    pub of_hash: String,
    pub of_text: String,
    pub at: DateTime<Local>,
    /// Written while Claude was idle (true) or on request (false).
    pub auto: bool,
}

fn yes() -> bool {
    true
}

impl State {
    pub fn session(&self, agent: &str, note: &str) -> Option<String> {
        self.threads.get(agent).and_then(|m| m.get(note)).cloned()
    }
    pub fn set_session(&mut self, agent: &str, note: &str, id: String) {
        self.threads
            .entry(agent.to_string())
            .or_default()
            .insert(note.to_string(), id);
    }
    pub fn take_session(&mut self, agent: &str, note: &str) -> Option<String> {
        self.threads.get_mut(agent).and_then(|m| m.remove(note))
    }
    /// The file `note` is gone: its thread goes in every agent and every profile (PROFILE-10).
    pub fn forget_note(&mut self, note: &str) {
        self.threads.values_mut().for_each(|m| drop(m.remove(note)));
    }
    /// The file `old` is now `new`: its thread moves in every agent and every profile
    /// (PROFILE-10). False when it had no thread.
    pub fn move_note(&mut self, old: &str, new: &str) -> bool {
        let moved = |m: &mut BTreeMap<String, String>| {
            m.remove(old)
                .map(|id| m.insert(new.to_string(), id))
                .is_some()
        };
        // Every map moves its thread, so no short circuit.
        self.threads.values_mut().map(moved).filter(|m| *m).count() > 0
    }

    pub fn file(&mut self, rel: &str) -> &mut FileState {
        self.files.entry(rel.to_string()).or_default()
    }

    /// The state when no file of it reads: the one of a first start.
    pub fn unread() -> Self {
        State {
            focus_dim: true,
            show_recap: true,
            ..Default::default()
        }
    }

    /// The state as the text of its file.
    pub fn text(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

pub const DEFAULT_PROMPT: &str = "\
You are helping me think through architecture notes in this repository.
I am working with the specifications and want a sharp second opinion.
Keep answers short and concrete. Ask one question when something is unclear.";

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
