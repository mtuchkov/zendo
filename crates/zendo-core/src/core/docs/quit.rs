//! The quit as the docs group decides it (seam 7 of `docs/zendo/internals/seams.md`, WRITE-7): the
//! texts whose write failed go once more, and a text of zendo that no file holds keeps zendo open
//! once. The root saves write mode before, and passes the answer on.
use super::{Docs, Out, loads, writes};
use crate::core::shared as core_shared;
use std::path::PathBuf;

impl Docs {
    /// The user quits: a text whose write failed gets one more try; a deleted document has none
    /// (WRITE-7, S76-12, S76-16). Each text of zendo in no file that no exit stopped for keeps
    /// zendo open once: the group tells `Out::Stays`, with words that name each such text
    /// (B4B-94, S74-20, S74-6).
    pub(super) fn quit(&mut self, at: core_shared::At) -> Vec<Out> {
        let retry = |docs: &mut Docs, out| match out {
            writes::Out::Retry { path, body } => loads::save(docs, (path, body, false), at),
            _ => Vec::new(),
        };
        let again = self.writes_update(writes::Msg::Retry);
        let mut outs: Vec<Out> = again.into_iter().flat_map(|o| retry(self, o)).collect();
        let in_no_file = self.texts_in_no_file();
        let stays = self.writes_update(writes::Msg::Quit(in_no_file));
        if stays.contains(&writes::Out::Stays) {
            outs.push(Out::Flash(self.quit_warning().unwrap_or_default()));
            outs.push(Out::Stays);
        }
        outs
    }

    /// The warning of the texts of zendo in no file that kept the quit once: it holds while they
    /// wait for the choice of a version (WRITE-34, FAIL-4).
    pub fn quit_warning(&self) -> Option<String> {
        let held = self.texts_in_no_file().into_iter();
        let held: Vec<PathBuf> = held.filter(|p| self.writes.stopped_for(p)).collect();
        stays_words(&held)
    }
}

/// The words of the texts of zendo in no file `held` that keep the quit once.
fn stays_words(held: &[PathBuf]) -> Option<String> {
    let name = |path: &PathBuf| {
        path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    let names: Vec<String> = held.iter().map(name).collect();
    (!names.is_empty()).then(|| {
        format!(
            "{}: the text of zendo is in no file: it waits for the choice of a version; choose it, or quit again to leave without it",
            names.join(", ")
        )
    })
}

#[cfg(test)]
#[path = "quit_tests.rs"]
mod tests;
