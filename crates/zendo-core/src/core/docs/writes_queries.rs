//! The facts of the writes of documents that the runtime has not confirmed (WRITE-13), for the
//! root and the runtime: the model of the writes stays in the group (MODEL-2, PILLAR-4).
use super::Docs;
use std::path::PathBuf;

impl Docs {
    /// No write of a document runs (S76-36).
    pub fn writes_none_run(&self) -> bool {
        self.storage.writes_none_run()
    }

    /// The files whose write runs: no failed one, and none that waits for a choice; with the
    /// files whose save of a large document runs (DOC-36).
    pub fn writes_running(&self) -> Vec<PathBuf> {
        let mut running = self.storage.writes_running();
        running.extend(self.editing.large_saves_running());
        running
    }

    /// The files whose writes the quit waits for: the writes that run, and the saves of large
    /// documents with the scans after them (WRITE-41, DOC-36).
    pub fn writes_waited(&self) -> Vec<PathBuf> {
        let mut files = self.storage.writes_running();
        for file in self.editing.large_saving_files() {
            if !files.contains(&file) {
                files.push(file);
            }
        }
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
