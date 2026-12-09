//! The place of an open of a large document (A6W-92, A6W-120): it goes to the view only once a
//! scan that started after the open counted the lines of the file, so that a line that the file
//! got after an older scan is not said to be past the end.
use crate::core::app::Cmd;

impl super::Large {
    /// The document opens again while it shows: the file is scanned again, from the windows that
    /// the owner keeps, and the place of the open waits for that scan, also when a scan that
    /// started before the open still runs.
    pub fn reopen(&mut self) -> Vec<Cmd> {
        self.wanted = self.scans + 1;
        self.touched()
    }

    /// The lines of the document, once a scan that started after its last open ended.
    pub fn counted(&self) -> Option<usize> {
        self.lines().filter(|_| self.ended >= self.wanted)
    }
}
