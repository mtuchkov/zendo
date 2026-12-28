//! What the root and the screen read of the library of documents, as data (VIEW-1): the open
//! document and the one that opens, the notes, the held key of another version, the question about
//! a file, and what the last look at the disk found. They read the library only through this view,
//! the typed questions of the docs group and its messages (COMP-2, COMP-3).
use super::Library;
use super::prompt::FilePrompt;
use crate::core::shared::{Other, Place};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;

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
    /// The question about a file (FILES-37).
    pub prompt: Option<&'a FilePrompt>,
    /// The popup before a file action in a worktree view waits for its key (FILES-37).
    pub confirm: bool,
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
    /// The start instructions of each agent session of a thread, if any (CLAUDE-9).
    pub instructions: Option<&'a str>,
    /// Only the file of the old name of the start instructions is there (CLAUDE-85).
    pub only_old_prompt: bool,
    /// Why the file of the start instructions that is there does not read (FAIL-1).
    pub instructions_error: Option<&'a str>,
    /// The paths that the screen names and that the last look did not find.
    pub absent: &'a BTreeSet<PathBuf>,
    /// The files that changed since the last visit that counted: the marks of the tree.
    pub marked: &'a BTreeSet<PathBuf>,
}

impl Library {
    /// What the root and the screen read of the library.
    pub fn view(&self) -> View<'_> {
        let peek = self.peek.view();
        View {
            current: self.current.as_ref(),
            opening: self.opening(),
            loading: self.loading(),
            rewrap_at: self.rewrap_at(),
            place: self.place.as_ref(),
            refused: self.refused(),
            root: &self.store.root,
            notes_dir: &self.store.dir,
            peek: peek.on,
            peek_ends: peek.ends,
            prompt: self.prompt.as_ref(),
            confirm: self.worktree.confirm.is_some(),
            in_repo: self.in_repo(),
            open_missing: self.open_missing(),
            has_structure: self.structure.is_some(),
            structure_error: self.structure_error.as_deref(),
            has_structure_file: self.has_structure_file(),
            sync_label: self.sync.as_deref(),
            instructions: self.instructions(),
            only_old_prompt: self.only_old_prompt(),
            instructions_error: self.instructions_error(),
            absent: &self.absent,
            marked: self.marked(),
        }
    }
}
