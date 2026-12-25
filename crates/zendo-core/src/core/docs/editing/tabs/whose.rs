//! Whose file each tab of an agent session shows (docs/zendo/panes/tab-colors.md): a file of the
//! checkout of the session, a file that the checkout holds but does not own, or a file of another
//! checkout (TABS-21, TABS-22). The class needs the disk, so the runtime finds its facts, and the
//! tabs make the class of them (`whose`): the tabs ask for the files that they show, keep the
//! answer to their latest question, and the tab row only reads it (CORE-1, CORE-3, TICKET-2).
pub use crate::core::shared::tab_row::{Facts, Files, Nested, Whose};
use crate::core::shared::{Latest, Ticket};
use std::path::{Path, PathBuf};

/// Whose a file is by its facts (TABS-21, TABS-22). A file outside the checkout is outside; a file
/// of the `.git` folder of the checkout is foreign. In a folder with a `.git` of its own, the
/// outermost one decides: a linked worktree and a clone of its own are another checkout, outside;
/// a `.git` file that is no worktree, and a `.git` folder that `.gitmodules` names, are a
/// submodule, foreign. In no other repository a file that git ignores is foreign. A file that is
/// not there is ours: the disk tells nothing of it.
pub fn whose(facts: &Facts) -> Whose {
    match (facts.inside, facts.in_git, facts.nested, facts.ignored) {
        (false, ..) => Whose::Outside,
        (true, true, ..) => Whose::Foreign,
        (true, false, Some(Nested::Worktree | Nested::Unlisted), _) => Whose::Outside,
        (true, false, Some(Nested::GitFile | Nested::Listed), _) | (true, false, None, true) => {
            Whose::Foreign
        }
        (true, false, None, false) => Whose::Ours,
    }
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
    /// The answer of the runtime to the question `ticket`: the facts of the disk of each of
    /// `files`, and the files of the rules of git that they depend on, there or not.
    Found {
        ticket: Ticket,
        files: Files,
        facts: Vec<Facts>,
        rules: Vec<PathBuf>,
    },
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
            Msg::Found {
                ticket,
                files,
                facts,
                rules,
            } => {
                if files == self.asked {
                    self.known
                        .resolve(ticket, (files, facts.iter().map(whose).collect(), rules));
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
        let i = files
            .tabs
            .iter()
            .position(|(p, f)| p == path && f == file)
            .filter(|_| files.checkout == checkout)?;
        whose.get(i).copied()
    }
}

#[cfg(test)]
#[path = "whose_tests.rs"]
mod tests;
