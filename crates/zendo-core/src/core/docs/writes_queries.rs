//! The facts of the writes of documents that the runtime has not confirmed (WRITE-13), for the
//! root and the runtime: the model of the writes stays in the group (MODEL-2, PILLAR-4).
use super::Docs;
use std::path::{Path, PathBuf};

impl Docs {
    /// No write of a document runs (S76-36).
    pub fn writes_none_run(&self) -> bool {
        self.writes.none_runs()
    }

    /// A write of the document `path` waits for the runtime, or failed (WRITE-13).
    pub fn writes_waits(&self, path: &Path) -> bool {
        self.writes.waits(path)
    }

    /// The files whose write runs: no failed one, and none that waits for a choice.
    pub fn writes_running(&self) -> Vec<PathBuf> {
        self.writes.view().running
    }

    /// The files whose last write failed: their text is not saved (WRITE-7).
    pub fn writes_failed(&self) -> Vec<PathBuf> {
        self.writes.view().failed
    }

    /// The files that another program deleted after their write failed, and that a write of zendo
    /// made again (S76-17, S76-22).
    pub fn writes_again(&self) -> Vec<PathBuf> {
        self.writes.view().again
    }

    /// Each file whose last write failed, with its text that is not saved (WRITE-7, S76-12).
    pub fn writes_unsaved(&self) -> Vec<(PathBuf, String)> {
        let unsaved = self.writes.unsaved();
        unsaved
            .map(|(path, text, _)| (path.clone(), text.to_string()))
            .collect()
    }
}
