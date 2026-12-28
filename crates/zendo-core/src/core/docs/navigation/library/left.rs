//! The folders of deletes that did not finish: a crash between the move of a folder aside and the
//! end of its removal leaves it under `.<name>.zendo-delete-<pid>-<n>` beside its name. At the
//! start the runtime finds them; the library moves each one back while its name is free and no
//! process of that number runs, says where the others are, and deletes nothing of them, since the
//! checks of that delete may not have ended (FILES-151).
use super::{Library, Out};
use crate::core::shared::library_io::{Cmd, Left};
use std::mem;
use std::path::Path;

/// The folders of deletes that did not finish that go back now (`waiting`), and the words of the
/// status bar of the ones that went back or stay, which show together once none waits.
#[derive(Debug, Default)]
pub(super) struct Report {
    waiting: usize,
    words: Vec<String>,
}

impl Library {
    /// zendo starts: the runtime looks in the repository and in the notes folder outside it.
    pub(super) fn find_left(&self) -> Out {
        let (root, notes) = (&self.store.root, &self.store.dir);
        let mut roots = vec![root.clone()];
        if !notes.starts_with(root) {
            roots.push(notes.clone());
        }
        Out::Do(Cmd::FindLeft { roots })
    }

    /// What the runtime found or did: a folder whose delete may still run stays as it is; a folder
    /// whose name is free goes back. Once each move back answered, one message of the status bar
    /// names each folder that went back and the whole path of each other one, so that no message
    /// of them hides another.
    pub(super) fn left(&mut self, left: Left) -> Vec<Out> {
        let mut outs = Vec::new();
        match left {
            Left::Found(found) => {
                let ended = found.into_iter().filter(|left| !left.running);
                for left in ended {
                    if left.free {
                        self.left.waiting += 1;
                        let (aside, path) = (left.aside, left.path);
                        outs.push(Out::Do(Cmd::PutBackLeft { aside, path }));
                    } else {
                        let stays = self.stays(&left.path, &left.aside, None);
                        self.left.words.push(stays);
                    }
                }
            }
            Left::Back {
                aside,
                path,
                result,
            } => {
                self.left.waiting = self.left.waiting.saturating_sub(1);
                let name = self.rel(&path);
                let said = match result {
                    Ok(true) => Some(format!("a delete of {name} did not finish; it is back")),
                    Ok(false) => None,
                    Err(why) => Some(self.stays(&path, &aside, Some(&why))),
                };
                self.left.words.extend(said);
            }
        }
        let done = self.left.waiting == 0 && !self.left.words.is_empty();
        let words = done.then(|| mem::take(&mut self.left.words));
        outs.extend(words.map(|words| Out::Flash(words.join("; "))));
        outs
    }

    /// The words of the folder `path` of a delete that did not finish, which stays at `aside`,
    /// with why it did not go back.
    fn stays(&self, path: &Path, aside: &Path, why: Option<&str>) -> String {
        let name = self.rel(path);
        let why = why.map(|why| format!(": {why}")).unwrap_or_default();
        format!(
            "a delete of {name} did not finish; it is in {}{why}",
            aside.display()
        )
    }
}

#[cfg(test)]
#[path = "left_tests.rs"]
mod tests;
