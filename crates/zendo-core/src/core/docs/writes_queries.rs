//! The facts of the writes of documents that the runtime has not confirmed (WRITE-13), for the
//! root and the runtime: the model of the writes stays in the group (MODEL-2, PILLAR-4).
use super::Docs;
use std::path::{Path, PathBuf};

impl Docs {
    /// No write of a document runs (S76-36).
    pub fn writes_none_run(&self) -> bool {
        self.storage.writes_none_run()
    }

    /// The files whose write runs: no failed one, and none that waits for a choice.
    pub fn writes_running(&self) -> Vec<PathBuf> {
        self.storage.writes_running()
    }

    /// The files under `folder` whose text no file holds yet: a draft of the note pane or of the
    /// float, the write mode of a large document, a write that runs or failed, and a text of zendo
    /// that waits for the choice of a version and that no file holds (FILES-129).
    pub fn unsaved_under(&self, folder: &Path) -> Vec<PathBuf> {
        let mut files = self.unsaved();
        files.retain(|file| file.starts_with(folder));
        files
    }

    /// The files whose text no file holds yet, as `unsaved_under` names them, in any folder.
    pub fn unsaved(&self) -> Vec<PathBuf> {
        let editors = self.editing.unsaved_docs().into_iter();
        let large = self.editing.large_unsaved_paths();
        let writes = self
            .writes_running()
            .into_iter()
            .chain(self.writes_failed())
            .chain(self.texts_in_no_file());
        let mut files: Vec<PathBuf> = editors.chain(large).chain(writes).collect();
        files.sort();
        files.dedup();
        files
    }

    /// The files whose last write failed: their text is not saved (WRITE-7).
    pub fn writes_failed(&self) -> Vec<PathBuf> {
        self.storage.writes_failed()
    }

    /// The files that another program deleted after their write failed, and that a write of zendo
    /// made again (S76-17, S76-22).
    pub fn writes_again(&self) -> Vec<PathBuf> {
        self.storage.writes_again()
    }
}
