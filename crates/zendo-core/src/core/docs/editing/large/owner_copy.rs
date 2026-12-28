//! The copy of the base of a large document, as its owner asks for it (DOC-37, DOC-39, DOC-40,
//! ADR 0053): the first edit over a base asks for its copy, off the loop, and no key waits for it;
//! a copy that the draft does not need any more goes; the document that closes removes its copies.
//! The runtime makes and removes the copies; the owner decides when.
use super::{Cmd, Large, Out};
use crate::core::shared::Ticket;

impl Large {
    /// The commands of the copies after a step or an answer: the removal of each copy that is not
    /// needed, and the ask of a copy of the base of a draft with edits that has none (DOC-37).
    pub(super) fn copies(&mut self) -> Vec<Out> {
        let mut outs = self.copies_gone();
        let (doc, path) = (self.doc, self.path.clone());
        let Some(writing) = self.writing.as_mut() else {
            return outs;
        };
        let due = writing.draft().edits().edited() && !writing.conflict() && !writing.saving();
        if let Some((ticket, key)) = due.then(|| writing.copy().ask(doc)).flatten() {
            let base = Box::new(writing.draft().base().clone());
            outs.push(Out::Do(Cmd::Keep {
                doc,
                ticket,
                path,
                base,
                key,
            }));
        }
        outs
    }

    /// The removal of each copy that is not needed any more.
    fn copies_gone(&mut self) -> Vec<Out> {
        let doc = self.doc;
        let gone = self.writing.as_mut().map(|w| w.copy().take_gone());
        gone.into_iter()
            .flatten()
            .map(|key| Out::Do(Cmd::Forget { doc, key }))
            .collect()
    }

    /// The answer of the copy `ticket`: it holds the base, or the file had other bytes, or the copy
    /// failed, and the words name the file (DOC-40). The next save asks again, unless it is the
    /// save of a conflict, whose file is off the base.
    pub(super) fn base_kept(&mut self, ticket: Ticket, answer: &Result<bool, String>) -> Vec<Out> {
        let Some(writing) = self.writing.as_mut() else {
            return Vec::new();
        };
        if !writing.copy().answered(ticket, answer == &Ok(true)) {
            return Vec::new();
        }
        let mut outs = self.copies_gone();
        if let Err(error) = answer {
            outs.push(self.no_copy(error));
        }
        outs
    }

    /// The words of a copy of the base that failed with `error`, which name the file (DOC-40):
    /// the next save asks for it again.
    pub(super) fn no_copy(&self, error: &str) -> Out {
        let name = self.path.file_name().unwrap_or_default().to_string_lossy();
        Out::Flash(format!(
            "{name}: no copy of the file: {error}; until the next save makes one, only an append from outside keeps the edits"
        ))
    }

    /// The words of a save that wrote the file but could not renew the copy of its base with
    /// `error` (DOC-40): the next edit asks for a new copy.
    pub(super) fn no_renewal(&self, error: &str) -> Out {
        let name = self.path.file_name().unwrap_or_default().to_string_lossy();
        Out::Flash(format!(
            "{name}: saved, but no copy of the file: {error}; the next edit asks for a new one"
        ))
    }

    /// The document closes: its copies go (DOC-37).
    pub(super) fn copies_close(&mut self) -> Vec<Out> {
        if let Some(writing) = self.writing.as_mut() {
            let left = writing.copy().left();
            *writing.copy() = left;
        }
        self.copies_gone()
    }
}
