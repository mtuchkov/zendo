//! Local state in `.zendo/db.json`: theme, Claude thread ids, and per-file work:
//! engaged visits, the text you last worked on (the base for delta), and recaps.

use super::history::History;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::{fs, io};
use std::path::{Path, PathBuf};
use crate::core::tabs::saved;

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
    /// The last document that the user opened in each agent session, and the place in it
    /// (FILES-50, FILES-52, FILES-54).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub session_docs: BTreeMap<usize, LastDoc>,
    /// The moves that zendo made, from the repo root: they pair the two places of a move in the
    /// worktree changed view, also after a restart (FILES-87).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub moves: Vec<(String, String)>,
    /// The tabs of the note pane of each agent session; the active tab is its last document
    /// (TABS-3, TABS-13).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub session_tabs: BTreeMap<usize, saved::Saved>,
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

/// The last document of an agent session: its path without the worktree, and where the user left
/// it in read mode: the rendered rows, and the place of the cursor in the text (DOC-4).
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

/// FNV-1a, stable across Rust versions (unlike `DefaultHasher`).
pub fn hash(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

fn yes() -> bool {
    true
}

pub fn dir(root: &Path) -> PathBuf {
    root.join(".zendo")
}

/// The files of `.zendo` that git does not see: the state, the loglets (UNDO-4) and the log.
const IGNORED: &str = "db.json\ndb.json.tmp\ndb.log.json\ndb.log.json.tmp\nstate.json\nagent.log\npanic.log\n";

/// The file of the reports of the panics of zendo in the repository `root`: a file of zendo
/// itself, which each start keeps (FAIL-11).
pub fn panic_log(root: &Path) -> PathBuf {
    dir(root).join("panic.log")
}

/// Add `report` to the file `log` behind the reports that it holds (FAIL-11); the folder comes
/// when it is missing.
pub fn add_report(log: &Path, report: &str) -> io::Result<()> {
    use std::io::Write;
    log.parent().map_or(Ok(()), fs::create_dir_all)?;
    fs::OpenOptions::new().create(true).append(true).open(log)?.write_all(report.as_bytes())
}

/// `.zendo/.gitignore` gets the files of IGNORED that it does not have; its other lines stay.
pub(crate) fn ignore(d: &Path) {
    let path = d.join(".gitignore");
    let has = fs::read_to_string(&path).unwrap_or_default();
    let missing: String = IGNORED.lines().filter(|f| !has.lines().any(|l| l == *f)).map(|f| format!("{f}\n")).collect();
    if !missing.is_empty() {
        let sep = if has.is_empty() || has.ends_with('\n') { "" } else { "\n" };
        let _ = fs::write(&path, format!("{has}{sep}{missing}"));
    }
}

impl State {
    pub fn session(&self, agent: &str, note: &str) -> Option<String> {
        self.threads.get(agent).and_then(|m| m.get(note)).cloned()
    }
    pub fn set_session(&mut self, agent: &str, note: &str, id: String) {
        self.threads.entry(agent.to_string()).or_default().insert(note.to_string(), id);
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
        let moved = |m: &mut BTreeMap<String, String>| m.remove(old).map(|id| m.insert(new.to_string(), id)).is_some();
        // Every map moves its thread, so no short circuit.
        self.threads.values_mut().map(moved).filter(|m| *m).count() > 0
    }

    pub fn file(&mut self, rel: &str) -> &mut FileState {
        self.files.entry(rel.to_string()).or_default()
    }

    pub fn load(root: &Path) -> Self {
        let d = dir(root);
        // db.json replaced state.json in 0.3; read the old file once.
        fs::read_to_string(d.join("db.json"))
            .or_else(|_| fs::read_to_string(d.join("state.json")))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(State::unread)
    }

    /// The state when no file of it reads: the one of a first start.
    pub fn unread() -> Self {
        State { focus_dim: true, show_recap: true, ..Default::default() }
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

/// The prompt file of the repository: the text that starts each new thread, when the user wrote
/// one.
pub fn prompt_file(root: &Path) -> PathBuf {
    dir(root).join("prompt.md")
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
