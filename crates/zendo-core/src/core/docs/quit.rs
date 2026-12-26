//! The quit as the docs group decides it (seam 7 of `docs/zendo/internals/seams.md`, WRITE-7): the
//! texts whose write failed go once more, and a text of zendo that no file holds keeps zendo open
//! once. The root saves write mode before, and passes the answer on.
use super::{Docs, Out, storage};
use crate::core::shared as core_shared;

impl Docs {
    /// The user quits: a text whose write failed gets one more try; a deleted document has none
    /// (WRITE-7, S76-12, S76-16). Each text of zendo in no file that no exit stopped for keeps
    /// zendo open once: the group tells `Out::Stays`, with words that name each such text
    /// (B4B-94, S74-20, S74-6).
    pub(super) fn quit(&mut self, at: core_shared::At) -> Vec<Out> {
        let mut outs = self.storage_update(storage::Msg::Retry, at);
        outs.extend(self.storage_update(storage::Msg::Quit, at));
        outs
    }

    /// The warning of the texts of zendo in no file that kept the quit once: it holds while they
    /// wait for the choice of a version (WRITE-34, FAIL-4).
    pub fn quit_warning(&self) -> Option<String> {
        self.storage.quit_warning()
    }
}

#[cfg(test)]
#[path = "quit_tests.rs"]
mod tests;
