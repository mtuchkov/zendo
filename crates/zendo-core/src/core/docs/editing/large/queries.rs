//! What the parent asks of the large documents: plain facts of the read view and of its owner
//! (pattern 4 of the TEA guide, COMP-2), so that the parent reads no part of their model.
use std::path::{Path, PathBuf};

use super::steps::{in_no_file_words, settled};
use super::{Large, LargeDocs, Writing};

impl LargeDocs {
    /// A read view is open.
    pub fn viewing(&self) -> bool {
        self.view.is_some()
    }

    /// The read view is open on the file `path`.
    pub fn shows(&self, path: &Path) -> bool {
        self.view.as_ref().is_some_and(|view| view.path() == path)
    }

    /// The lines of the document of the view, once a scan that started after its last open
    /// counted them (A6W-120).
    pub fn counted(&self) -> Option<usize> {
        self.shown_owner()?.counted()
    }

    /// Write mode is on in the document of the view.
    pub fn writes(&self) -> bool {
        self.writing().is_some_and(Writing::on)
    }

    /// A save of a large document runs, or waits for a scan that runs: the exit waits for it
    /// (WRITE-7). A draft whose scan after its save failed waits for nothing (A6W-180).
    pub fn saving(&self) -> bool {
        self.owners.values().any(|owner| !settled(owner))
    }

    /// The files of the saves that run or wait for a scan that runs: the quit waits for them
    /// (WRITE-41, DOC-36).
    pub fn saving_files(&self) -> Vec<PathBuf> {
        self.owners
            .values()
            .filter(|owner| !settled(owner))
            .map(|owner| owner.path.clone())
            .collect()
    }

    /// Each document whose edits are in no file, with why (WRITE-43, WRITE-34).
    pub fn in_no_file_all(&self) -> Vec<(PathBuf, &'static str)> {
        self.owners
            .values()
            .filter_map(|owner| owner.in_no_file().map(|why| (owner.path.clone(), why)))
            .collect()
    }

    /// The files whose save runs and has not answered: the exit names them when it gives them up
    /// (FAIL-6, DOC-36).
    pub fn saves_running(&self) -> Vec<PathBuf> {
        let sent = |owner: &&Large| owner.writing().is_some_and(Writing::sent);
        self.owners
            .values()
            .filter(sent)
            .map(|owner| owner.path.clone())
            .collect()
    }

    /// The warning of the edits of the document of the view that kept the quit once: it holds
    /// while they are in no file (WRITE-34, FAIL-4).
    pub fn warning(&self) -> Option<String> {
        let warned = self.writing().is_some_and(Writing::warned);
        let why = self.shown_owner().and_then(Large::in_no_file);
        why.filter(|_| warned)
            .map(|why| in_no_file_words(&self.shown_name(), why))
    }

    /// The times that edits of a document that closed were dropped, each with its words.
    #[cfg(test)]
    pub fn drops(&self) -> u64 {
        self.dropped.len() as u64
    }

    /// The files of the documents that closed and dropped edits, each time (WRITE-43).
    pub fn dropped(&self) -> &[PathBuf] {
        &self.dropped
    }

    /// Edits of the document of the view wait for their autosave (WRITE-9).
    pub fn autosave_waits(&self) -> bool {
        self.writing()
            .is_some_and(|writing| writing.changed_since_save() && !writing.saving())
    }
}

#[cfg(test)]
#[path = "queries_tests.rs"]
mod tests;
