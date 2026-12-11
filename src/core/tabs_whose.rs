//! Whose file each tab of an agent session shows (docs/zendo/panes/tab-colors.md): a file of the
//! checkout of the session, a file that the checkout holds but does not own, or a file of another
//! checkout (TABS-21, TABS-22). The class needs the disk, so the runtime finds it: the tabs ask
//! for the files that they show, keep the answer to their latest question, and the tab row only
//! reads it (CORE-1, TICKET-2).
use crate::core::shared::{Latest, Ticket};
use std::path::{Path, PathBuf};

/// Whose file a tab shows: the color of the tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Whose {
    /// The checkout of the session owns it: the plain colors of a tab (TABS-5). A tab whose class
    /// is not known yet has them too.
    #[default]
    Ours,
    /// The checkout of the session holds it, but git ignores it or a submodule holds it: the
    /// foreign color (TABS-22).
    Foreign,
    /// Outside the checkout of the session, also in another checkout whose folder is in it: the
    /// danger color (TABS-6, TABS-21).
    Outside,
}

/// The files that a question names: the checkout of the session, and for each tab its path and
/// the file that it shows; with the facts of the disk that the question is for, as the looks of the
/// core found them: a change of them asks again, so the class follows the disk with no look of its
/// own (TABS-21, TABS-22).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Files {
    pub checkout: PathBuf,
    pub tabs: Vec<(String, PathBuf)>,
    /// The tabs whose file the last look did not find.
    pub missing: Vec<String>,
    /// When the head of git moved last: a checkout of another branch, a pull.
    pub head: Option<std::time::SystemTime>,
    /// The number of the walks of the tree that came: one follows each change of the rules of git.
    pub walks: u64,
    /// The stamps of the files of the rules of git that the last answer listed, as a look found
    /// them: an edit of one asks again, also with the tree hidden.
    pub stamps: Vec<(PathBuf, Option<(std::time::SystemTime, u64)>)>,
}

/// What the tabs know of whose files they show.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Classes {
    /// The files of the latest question: the same files ask no second time.
    asked: Files,
    /// The answer: its files, whose each one is, in their order, and the files of the rules of git
    /// that the classes depend on.
    known: Latest<(Files, Vec<Whose>, Vec<PathBuf>)>,
}

/// A message of the classes.
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    /// The tabs show these files now: a question about them, unless the latest one named them.
    Follow(Files),
    /// The answer of the runtime to the question `ticket`: whose each of `files` is, and the files
    /// of the rules of git that it depends on, there or not.
    Found { ticket: Ticket, files: Files, whose: Vec<Whose>, rules: Vec<PathBuf> },
}

impl Classes {
    /// The message changes the classes. A new question gives its ticket, the ticket of the
    /// question that it makes old while that one waits, and its files (TICKET-4, TICKET-6).
    pub fn update(&mut self, msg: Msg) -> Option<(Ticket, Option<Ticket>, Files)> {
        match msg {
            Msg::Follow(files) if files != self.asked => {
                let (ticket, replaced) = self.known.start();
                self.asked = files.clone();
                Some((ticket, replaced, files))
            }
            Msg::Follow(_) => None,
            // Only the answer to the latest question counts (TICKET-1, TICKET-5), and only for its
            // files: tabs made again start their tickets again (TICKET-7).
            Msg::Found { ticket, files, whose, rules } => {
                if files == self.asked {
                    self.known.resolve(ticket, (files, whose, rules));
                }
                None
            }
        }
    }

    /// The files of the rules of git that the last answer depends on: the look stamps them, and a
    /// question changes no look, so no loop of questions starts (TABS-22).
    pub fn rules(&self) -> &[PathBuf] {
        &self.known.value().2
    }

    /// The ticket of the question that waits for its answer.
    pub fn waiting(&self) -> Option<Ticket> {
        self.known.waiting()
    }

    /// Whose the file `file` of the tab `path` of the checkout `checkout` is, when an answer
    /// named that tab with that file.
    pub fn of(&self, checkout: &Path, path: &str, file: &Path) -> Option<Whose> {
        let (files, whose, _) = self.known.value();
        let i = files.tabs.iter().position(|(p, f)| p == path && f == file).filter(|_| files.checkout == checkout)?;
        whose.get(i).copied()
    }
}

#[cfg(test)]
#[path = "tabs_whose_tests.rs"]
mod tests;
