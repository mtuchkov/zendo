//! The file tree: markdown files of the repo, `.gitignore` respected.
//! Views: the project structure (the main materials of `project-structure.toml`),
//! files under a `docs` folder (`**/docs/**`), or every text file and every folder;
//! and the worktree of the active agent session: every text file, or the files that differ from `main`.
//! Every folder starts closed (FILES-56).

use crate::core::shared::structure::Structure;
use crate::text::field;
use globset::{Glob, GlobMatcher};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

pub const DOCS_GLOB: &str = "**/docs/**";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Dir {
        open: bool,
    },
    File,
    /// A head of the Notes view: Today, This week, Older (FILES-69).
    Head,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// The main materials of `project-structure.toml`, in its order.
    Structure,
    /// Files under a `docs` folder.
    Docs,
    /// Every text file: markdown, code, config; and every folder, also an empty one (FILES-17).
    Text,
    /// Every text file of the worktree of the active agent session (FILES-26).
    Worktree,
    /// The files of that worktree that differ from the merge base with `main` (FILES-27).
    WorktreeChanged,
    /// The notes by age (FILES-69).
    Notes,
}

impl View {
    pub fn name(self) -> &'static str {
        match self {
            View::Structure => "structure",
            View::Docs => "docs",
            View::Text => "text",
            View::Worktree => "worktree",
            View::WorktreeChanged => "worktree changed",
            View::Notes => "notes",
        }
    }

    /// The letter of the view in the strip of the tree (FILES-70).
    pub fn letter(self) -> &'static str {
        match self {
            View::Structure => "S",
            View::Docs => "D",
            View::Text => "T",
            View::Worktree => "W",
            // The sign of an increment: every font of `zendo setup fonts` but one has it, not the Greek Δ.
            View::WorktreeChanged => "∆",
            View::Notes => "N",
        }
    }

    pub fn from_name(s: &str) -> Option<View> {
        match s {
            "structure" => Some(View::Structure),
            "docs" => Some(View::Docs),
            "text" => Some(View::Text),
            "worktree" => Some(View::Worktree),
            "worktree changed" => Some(View::WorktreeChanged),
            "notes" => Some(View::Notes),
            _ => None,
        }
    }
    /// A view of the worktree of the active agent session.
    pub fn is_worktree(self) -> bool {
        matches!(self, View::Worktree | View::WorktreeChanged)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Repo-relative path of the file or folder.
    pub rel: PathBuf,
    pub name: String,
    pub depth: usize,
    pub kind: Kind,
    /// A main material from the structure file.
    pub section: bool,
}

pub struct Tree {
    pub view: View,
    /// The project structure, when the repo has one.
    pub structure: Option<Structure>,
    /// The files and the folders of the last scan, and the folder tree made of them.
    listing: Listing,
    /// The rows of the last call of `rows`, with what they were made of.
    shown: shown::Shown,
    /// The repo root of the last scan.
    pub root: PathBuf,
    /// The folders and main materials that are open; each one starts closed (FILES-56).
    opened: fold::Opened,
    pub sel: usize,
    pub scroll: usize,
    pub scanned: Option<Instant>,
    /// The paths that the project structure names and that are files, as the last scan found.
    pub named_files: BTreeSet<PathBuf>,
    /// The last scan that the tree asked for.
    watched: Option<Scan>,
    /// The rows of the Notes view: the heads and the notes by age (FILES-69).
    pub notes_view: Vec<Row>,
    /// Until when the hint of the view strip shows (FILES-74).
    pub hint_until: Option<Instant>,
    /// The file name filter (`` ` `` in the tree): while it is on, the tree is a flat list of matches.
    pub find: Option<field::Field>,
    /// `[.*]` of the filter: the text is a regular expression for the path (FILES-67).
    pub find_regex: bool,
    /// The notes folder in the notes repo, while the notes repo is on (FILES-25).
    pub notes: Option<PathBuf>,
    /// The markdown files of the notes folder, relative to it.
    pub notes_files: Vec<PathBuf>,
    /// The worktree of the active agent session, from the repo root, when it exists.
    pub worktree: Option<PathBuf>,
    /// The deleted files in the worktree changed view (FILES-35).
    pub deleted: BTreeSet<PathBuf>,
    /// What git told for the worktree changed view (ADR 0009).
    git: changes::Changes,
    /// The scan that runs now: the tree takes only its answer.
    pending: Option<Scan>,
    /// The text view whose files the tree shows.
    shown_text: Option<Want>,
    /// The file to select when the answer of the scan comes: a reveal while it runs.
    reveal: Option<PathBuf>,
    /// The active agent session works in the main checkout (SESSIONS-23): the changed view shows it.
    pub main_checkout: bool,
    docs: GlobMatcher,
}

impl Default for Tree {
    fn default() -> Self {
        Self {
            view: View::Docs,
            structure: None,
            listing: Listing::default(),
            shown: None,
            root: PathBuf::new(),
            opened: fold::Opened::default(),
            sel: 0,
            scroll: 0,
            scanned: None,
            named_files: BTreeSet::new(),
            watched: None,
            find: None,
            find_regex: false,
            notes_view: Vec::new(),
            hint_until: None,
            notes: None,
            notes_files: Vec::new(),
            worktree: None,
            deleted: BTreeSet::new(),
            git: changes::Changes::default(),
            pending: None,
            shown_text: None,
            reveal: None,
            main_checkout: false,
            docs: Glob::new(DOCS_GLOB).expect("valid glob").compile_matcher(),
        }
    }
}

pub mod base;
mod changes;
mod fold;
mod listing;
mod notes;
mod scan;
mod sections;
mod shown;
pub mod worktree;
pub use listing::Made;
use listing::{Listing, Node};
pub use scan::{Scan, Scanned, Want};
pub use sections::section_id;
pub use worktree::ChangeKind;

/// The three facts that `Tree::made_by_the_scan` gives, so that a failure names the one that broke.
#[cfg(test)]
#[derive(Debug)]
pub struct ScanMade {
    pub has_files: bool,
    pub made_something: bool,
    pub unchanged_by_make: bool,
}

impl Tree {
    pub fn filter_label(&self) -> &'static str {
        match self.view {
            View::Structure => "structure",
            View::Docs => DOCS_GLOB,
            View::Text => "text files",
            View::Worktree => "worktree",
            View::WorktreeChanged => "worktree Δ",
            View::Notes => "notes",
        }
    }

    /// The structure view, when there is a structure file with main materials.
    pub fn structured(&self) -> Option<&Structure> {
        self.structure
            .as_ref()
            .filter(|s| self.view == View::Structure && s.main().next().is_some())
    }

    /// `v`: structure (if there is one) → docs → text → worktree → worktree changed → notes → …;
    /// the worktree views only while the active agent session has a worktree (FILES-4, FILES-31).
    pub fn next_view(&mut self) {
        let views: Vec<View> = self
            .views()
            .into_iter()
            .filter(|v| self.can_show(*v))
            .collect();
        let at = views
            .iter()
            .position(|v| *v == self.view)
            .map_or(0, |i| i + 1);
        self.view = views[at % views.len()];
    }

    /// A view of `views` that the user can choose: not the worktree view of the main checkout
    /// (FILES-82).
    pub fn can_show(&self, v: View) -> bool {
        v != View::Worktree || self.worktree.is_some()
    }

    /// The views that the strip and the `v` cycle show now, in their order (FILES-4, FILES-72).
    pub fn views(&self) -> Vec<View> {
        let has = self
            .structure
            .as_ref()
            .is_some_and(|s| s.main().next().is_some());
        let wt = self.worktree.is_some() || self.main_checkout;
        [
            (View::Structure, has),
            (View::Docs, true),
            (View::Text, true),
            (View::Worktree, wt),
            (View::WorktreeChanged, wt),
            (View::Notes, true),
        ]
        .into_iter()
        .filter_map(|(v, on)| on.then_some(v))
        .collect()
    }

    /// Visible rows: folders first, then files; folder chains with one child are joined (`docs/notes`).
    /// In the structure view, the main materials come first, in the order of the file.
    fn make_rows(&self) -> Vec<Row> {
        if let Some(q) = self.find.as_deref().filter(|q| !q.trim().is_empty()) {
            return self.found(q);
        }
        if self.view.is_worktree() {
            return self.worktree_rows();
        }
        if self.view == View::Notes {
            return self.notes_view.clone();
        }
        let mut out = self.notes_rows();
        match self.structured() {
            Some(st) => out.extend(self.section_rows(st)),
            None => out.extend(self.listing.full().rows(&self.opened, Path::new(""), 0)),
        }
        out
    }

    /// Did the scan make all that the view needs of the files, so that the tree makes nothing of
    /// them on the UI thread (BUDGET-1)? For the unit tests.
    #[cfg(test)]
    pub fn made_by_the_scan(&mut self) -> ScanMade {
        let made = self.listing.made().clone();
        self.listing.make(self.need());
        ScanMade {
            has_files: !self.listing.files().is_empty(),
            made_something: made != Made::default(),
            unchanged_by_make: *self.listing.made() == made,
        }
    }

    /// The files of the last scan, from the repository root.
    pub fn files(&self) -> &[PathBuf] {
        self.listing.files()
    }

    /// What the structure says of the selected row: its `about`, and the rules for the agent of
    /// each entry that covers it, the closest one last.
    pub fn said_of_selected(&self) -> (Option<&str>, Vec<&str>) {
        let rows = self.rows();
        let picked = rows
            .get(self.sel.min(rows.len().saturating_sub(1)))
            .map(|r| r.rel.clone());
        let (Some(st), Some(rel)) = (self.structure.as_ref(), picked) else {
            return (None, Vec::new());
        };
        (
            st.about(&rel),
            st.covering(&rel)
                .into_iter()
                .filter_map(|e| e.claude.as_deref())
                .collect(),
        )
    }

    /// The name of the project and the number of its main materials, while the structure view
    /// shows them.
    pub fn project_head(&self) -> Option<(&str, usize)> {
        let st = self.structured()?;
        Some((
            st.project.name.as_deref().unwrap_or("PROJECT"),
            st.main().count(),
        ))
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
