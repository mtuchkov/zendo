//! The local branch `main` that the worktree changed view and the delta need as the default base of
//! a worktree (FILES-97): when the repository has `origin/main` and no local `main`, the tree asks
//! the runtime to make it once, holds the answers of its scans meanwhile, says in the status bar
//! what came of it, and lists the changes again (FILES-147, FILES-148).
use super::{Cmd, FileTree, MainMake, Out};
use crate::core::shared::tree::Scanned;
use std::path::PathBuf;

/// The words of the status bar when `main` came (FILES-147).
const MADE: &str = "created main from origin/main";

impl FileTree {
    /// The default base `main` of the checkout `dir` is missing, and `origin/main` is there: the
    /// first need makes it; none while it is made, or after git refused (FILES-147, FILES-148).
    pub(super) fn need_main(&mut self, dir: PathBuf) -> Option<Out> {
        if self.main != MainMake::Idle {
            return None;
        }
        self.main = MainMake::Making;
        Some(Out::Do(Cmd::MakeMain { dir }))
    }

    /// The answer of a scan, as the tree takes it: an answer that needs `main` waits while `main`
    /// is made, and its first need makes it (the command, if any); after a refusal of git, the
    /// view says why (FILES-147, FILES-148). An answer of a scan that the tree shows no more, as
    /// the user chose another base or left the view, needs nothing (FILES-100, TICKET-1).
    pub(super) fn main_scanned(&mut self, mut answer: Scanned) -> Result<Scanned, Option<Out>> {
        let shown = self.tree.watched() == Some(&answer.scan)
            && self.tree.want(&answer.scan.root) == answer.scan.want;
        if !answer.main_from_origin || !shown {
            return Ok(answer);
        }
        if let MainMake::Refused(line) = &self.main {
            answer.changes = Some(Err(line.clone()));
            return Ok(answer);
        }
        Err(self.need_main(answer.scan.root.clone()))
    }

    /// What came of the make of `main`, while the tree waits for it (TICKET-1): `main` came, or
    /// was there, as another run made it; or git refused, which the status bar says in one line.
    /// The worktree changed view lists its changes again (FILES-147, FILES-148).
    pub(super) fn main_made(&mut self, made: Result<bool, String>) -> Vec<Out> {
        if self.main != MainMake::Making {
            return Vec::new();
        }
        let said = match made {
            Ok(made) => {
                self.main = MainMake::Idle;
                made.then(|| MADE.to_string())
            }
            Err(e) => {
                let line = refused(&e);
                self.main = MainMake::Refused(line.clone());
                Some(line)
            }
        };
        let there = self.main == MainMake::Idle;
        said.map(Out::Flash)
            .into_iter()
            .chain(there.then_some(Out::MainMade))
            .chain(self.tree.scan_anew().map(Cmd::ScanTree).map(Out::Do))
            .collect()
    }
}

/// One line for a refusal of git: its last line, without `fatal: ` (FILES-148).
fn refused(e: &str) -> String {
    let line = e.lines().rev().map(str::trim).find(|l| !l.is_empty());
    let line = line.unwrap_or_default();
    let line = line.strip_prefix("fatal: ").unwrap_or(line);
    format!("cannot create main from origin/main: {line}")
}

#[cfg(test)]
#[path = "main_make_tests.rs"]
mod tests;
