//! The folders of deletes that did not finish: a crash between the move of a folder aside and the
//! end of its removal leaves it under `.<name>.zendo-delete-<pid>-<n>` beside its name. At the
//! start the runtime finds them; the library moves each one back while its name is free and no
//! process of that number runs, says where the others are, and deletes nothing of them, since the
//! checks of that delete may not have ended (FILES-151).
use super::{Library, Out};
use crate::core::shared::library_io::{Cmd, Left, LeftDelete};
use std::path::Path;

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
    /// whose name is free goes back; the status bar names the others with the whole path, and
    /// each folder that went back.
    pub(super) fn left(&self, left: Left) -> Vec<Out> {
        match left {
            Left::Found(found) => {
                let ended = found.into_iter().filter(|left| !left.running);
                let (free, taken): (Vec<LeftDelete>, Vec<LeftDelete>) =
                    ended.partition(|left| left.free);
                let stays: Vec<String> = taken
                    .iter()
                    .map(|left| self.stays(&left.path, &left.aside, None))
                    .collect();
                let back = free.into_iter().map(|left| {
                    Out::Do(Cmd::PutBackLeft {
                        aside: left.aside,
                        path: left.path,
                    })
                });
                let said = (!stays.is_empty()).then(|| Out::Flash(stays.join("; ")));
                back.chain(said).collect()
            }
            // A folder that was gone, as another zendo moved it back, says nothing.
            Left::Back {
                result: Ok(false), ..
            } => Vec::new(),
            Left::Back {
                path,
                result: Ok(true),
                ..
            } => {
                let name = self.rel(&path);
                vec![Out::Flash(format!(
                    "a delete of {name} did not finish; it is back"
                ))]
            }
            Left::Back {
                aside,
                path,
                result: Err(why),
            } => vec![Out::Flash(self.stays(&path, &aside, Some(&why)))],
        }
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
