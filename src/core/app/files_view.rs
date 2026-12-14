//! What the root and the screen read of the library of documents, as data (VIEW-1): the open
//! document and the one that opens, the notes, the held key of another version, the question about
//! a file, and what the last look at the disk found. They read the library only through this view,
//! the typed questions of the docs group and its messages (COMP-2, COMP-3).
use super::Files;
use crate::core::app::peek::Other;
use crate::core::app::{FilePrompt, Place};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

/// The library as the root and the screen read it.
pub struct View<'a> {
    /// The open document (DOC-9).
    pub current: Option<&'a PathBuf>,
    /// The document that opens, while its answer has not come, and when its open started (DOC-12,
    /// DOC-13).
    pub opening: Option<&'a PathBuf>,
    pub loading: Option<(&'a PathBuf, Instant)>,
    /// When a wrap that no command of the open asked for has stayed long enough to ask (DOC-14).
    pub rewrap_at: Option<Instant>,
    /// Where the reader goes when the text of the open document comes.
    pub place: Option<&'a Place>,
    /// Why the document that shows could not be read (S71-21).
    pub refused: Option<&'a str>,
    /// The root of the repository and the notes folder.
    pub root: &'a Path,
    pub notes_dir: &'a Path,
    /// The version that a held key shows, and when the key counts as up (FILES-45 to FILES-47).
    pub peek: Option<Other>,
    pub peek_ends: Option<Instant>,
    /// The question about a file, and the move that its operation waits for (B4B-261).
    pub prompt: Option<&'a FilePrompt>,
    pub prompt_waits: Option<&'a Path>,
    /// The popup before a file action in a worktree view waits for its key (FILES-37).
    pub confirm: bool,
    /// When zendo looks next whether the recap of the worktree is out of date; none: now
    /// (FILES-29).
    pub recap_next: Option<Instant>,
    /// The screen waits for a look to follow the active agent session (FILES-38, TABS-3).
    pub follows: bool,
    /// The root is a git repository; the file of the open document is not there (FILES-40).
    pub in_repo: bool,
    pub open_missing: bool,
    /// The project structure parsed; why `project-structure.toml` does not parse; the file is
    /// there.
    pub has_structure: bool,
    pub structure_error: Option<&'a str>,
    pub has_structure_file: bool,
    /// What the sync of the notes repository wants the user to know.
    pub sync_label: Option<&'a str>,
    /// The text that starts each new thread.
    pub prompt_text: &'a str,
    /// The paths that the screen names and that the last look did not find.
    pub absent: &'a BTreeSet<PathBuf>,
    /// The files that changed since the last visit that counted: the marks of the tree.
    pub marked: &'a BTreeSet<PathBuf>,
    /// When the head of git moved, and the stamps of the files of the rules of git (TABS-22).
    pub head_moved: Option<SystemTime>,
    pub rule_stamps: &'a [(PathBuf, Option<(SystemTime, u64)>)],
    /// The number of the last look that the model asked for.
    pub last_look: u64,
}

impl Files {
    /// What the root and the screen read of the library.
    pub fn view(&self) -> View<'_> {
        View {
            current: self.current.as_ref(),
            opening: self.opening(),
            loading: self.loading(),
            rewrap_at: self.rewrap_at(),
            place: self.place.as_ref(),
            refused: self.refused(),
            root: &self.store.root,
            notes_dir: &self.store.dir,
            peek: self.peek.on(),
            peek_ends: self.peek.ends(),
            prompt: self.prompt.as_ref(),
            prompt_waits: self.prompt_waits(),
            confirm: self.worktree.confirm.is_some(),
            recap_next: self
                .worktree
                .recap_check
                .map(|at| at + crate::core::app::RECAP_EVERY),
            follows: self.follows(),
            in_repo: self.in_repo(),
            open_missing: self.open_missing(),
            has_structure: self.structure.is_some(),
            structure_error: self.structure_error.as_deref(),
            has_structure_file: self.has_structure_file(),
            sync_label: self.sync.as_deref(),
            prompt_text: self.prompt_text(),
            absent: &self.absent,
            marked: self.marked(),
            head_moved: self.git,
            rule_stamps: &self.rule_stamps,
            last_look: self.looks,
        }
    }
}
