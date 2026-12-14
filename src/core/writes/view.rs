//! What the screen and the words of the exit show of the writes (VIEW-1): the files whose write
//! runs when the exit gives up, the files whose last write failed, and the files that a write of
//! zendo made again after another program deleted them (WRITE-7, S76-24).
use super::Writes;
use std::path::PathBuf;

/// The writes that the words of the exit name.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct View {
    /// The files whose write runs: no failed one, and none that waits for a choice.
    pub running: Vec<PathBuf>,
    /// The files whose last write failed: their text is not saved.
    pub failed: Vec<PathBuf>,
    /// The files that another program deleted after their write failed, and that a write of
    /// zendo made again.
    pub again: Vec<PathBuf>,
}

impl Writes {
    /// What the words of the exit name of the writes.
    pub fn view(&self) -> View {
        let failed = self.unsaved().map(|(path, ..)| path.clone()).collect();
        View {
            running: self.running_paths(),
            failed,
            again: self.again.clone(),
        }
    }
}
