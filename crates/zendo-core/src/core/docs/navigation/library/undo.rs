//! The undo of the file actions of the tree: what goes into the undo list of the workspace, the
//! question, the check of the disk and the operation that takes an action back (FILES-135 to
//! FILES-138). The runtime moves the files and
//! keeps the trash; the library decides.
use super::{FilePrompt, Library, Out};
use crate::core::shared::Refusal;
use crate::core::shared::library_io::Cmd;
use crate::core::shared::{
    At, FileId, FileOp, Keep, Trashed, TreeChange, TreeEntry, Undo, UndoFact,
};
use crate::text::zendo_dir;
use std::mem;
use std::path::Path;

/// What the library keeps of the undo of the file tree. The undo list of each workspace is in the
/// history of the documents (`storage::logs`, FILES-136, UNDO-4): the library tells it each action
/// and gets its newest action with `tree.undo`.
#[derive(Debug, Default)]
pub(super) struct History {
    /// The number of the last folder of the trash that a delete of this run named.
    slots: u64,
    /// The action that the question of the undo asks about, and the one whose undo runs, with its
    /// operation: its answer takes it out of the list.
    asked: Option<TreeEntry>,
    /// The action whose check of the disk the library waits for: only its answer counts
    /// (TICKET-1).
    checking: Option<TreeEntry>,
    undoing: Option<(FileOp, TreeEntry)>,
    /// The operations of the tree that the library asked for, each with the workspace where the
    /// user asked: its action goes into the list of that workspace, also when the answer comes
    /// after a switch (FILES-136).
    asked_in: Vec<(FileOp, usize)>,
    /// A `y` came on the question of a delete before the runtime found whether the trash keeps
    /// the item: it counts when the trash keeps it, as nothing is lost then (FILES-139).
    pub(super) yes_waits: bool,
}

impl Library {
    /// The place in the trash for the delete of `path` when the trash keeps it: a new folder,
    /// named by the time in seconds, a number and the depth of the path, which holds the item at
    /// its path; none for a delete for good (FILES-137, FILES-144).
    pub(super) fn trash_slot(&mut self, keep: Keep, at: At, path: &Path) -> Option<Trashed> {
        (keep == Keep::Trash).then(|| {
            self.history.slots += 1;
            let root = &self.store.root;
            let when = (at.local.timestamp(), self.history.slots);
            let (name, rel) = zendo_dir::trash_slot(root, path, when);
            let slot = zendo_dir::trash(root).join(name);
            Trashed {
                item: slot.join(rel),
                slot,
            }
        })
    }

    /// `tree.undo` with `newest`, the newest action of the active workspace: the question about
    /// it, or why it cannot be undone, or the words that there is none (FILES-135, FILES-136,
    /// FILES-138).
    pub(super) fn ask_undo(&mut self, newest: Option<TreeEntry>) -> Vec<Out> {
        let Some(entry) = newest else {
            return super::out::flash("nothing to undo").into_iter().collect();
        };
        if entry.dropped {
            let name = name(undo_path(&entry.undo));
            let said = format!(
                "the trash dropped {name} to stay under 1 GB: this delete cannot be undone"
            );
            return vec![Out::Flash(said), Out::Tree(TreeChange::Remove(entry))];
        }
        self.prompt = Some(FilePrompt::Undo(entry.undo.clone()));
        self.history.asked = Some(entry);
        Vec::new()
    }

    /// `y` on the question of an undo: the runtime looks whether the disk still fits the action.
    pub(super) fn check_undo(&mut self) -> Option<Out> {
        let entry = self.history.asked.take()?;
        self.history.checking = Some(entry.clone());
        Some(Out::Do(Cmd::CheckUndo { entry }))
    }

    /// The runtime looked at the disk for the undo of `entry`, which the library waits for: the
    /// operation that takes it back, or why not in words; the action leaves the list unless its
    /// place is taken (FILES-138, TICKET-1).
    pub(super) fn undo_checked(&mut self, entry: TreeEntry, fact: UndoFact) -> Vec<Out> {
        if self.history.checking.as_ref() != Some(&entry) {
            return Vec::new();
        }
        self.history.checking = None;
        if let Some((why, stays)) = refusal_words(&entry.undo, fact) {
            let flash = Out::Flash(format!("undo failed: {why}"));
            let gone = (!stays).then_some(Out::Tree(TreeChange::Remove(entry)));
            return [Some(flash), gone].into_iter().flatten().collect();
        }
        let op = match entry.undo.clone() {
            Undo::Deleted { path, trashed } => FileOp::Restore { trashed, path },
            Undo::Moved {
                old,
                target,
                renamed,
            } => FileOp::Move {
                old: target,
                target: old,
                done: Some(if renamed {
                    "renamed back"
                } else {
                    "moved back"
                }),
            },
            Undo::Made { path, body } => FileOp::Unmake { path, body },
            Undo::MadeFolder { path } => FileOp::UnmakeFolder { path },
        };
        self.history.undoing = Some((op.clone(), entry));
        vec![Out::File(op)]
    }

    /// The runtime did `op`; `body` is the text of a new file. The undo that ran takes its action
    /// out of the list; a delete into the trash, a rename, a move of the tree and a new file or
    /// folder go into it with the identity of their item, which the runtime reads first; the trash
    /// sheds what is over its limit after a delete into it (FILES-136, FILES-144).
    pub(super) fn remember(&mut self, op: &FileOp, body: Option<&str>) -> Vec<Out> {
        let asked = self.take_asked(op);
        if let Some((_, entry)) = self.history.undoing.take_if(|(undone, _)| undone == op) {
            return vec![Out::Tree(TreeChange::Remove(entry))];
        }
        let undo = match op {
            FileOp::Delete {
                path,
                trash: Some(slot),
            }
            | FileOp::DeleteFolder {
                path,
                trash: Some(slot),
            }
            | FileOp::DeleteAll {
                path,
                trash: Some(slot),
                ..
            } => Undo::Deleted {
                path: path.clone(),
                trashed: slot.item.clone(),
            },
            FileOp::Move {
                old,
                target,
                done: Some(done @ ("renamed" | "moved")),
            } => Undo::Moved {
                old: old.clone(),
                target: target.clone(),
                renamed: *done == "renamed",
            },
            FileOp::Make { path, .. } => Undo::Made {
                path: path.clone(),
                body: body.unwrap_or_default().to_string(),
            },
            FileOp::MakeFolder { path } => Undo::MadeFolder { path: path.clone() },
            _ => return Vec::new(),
        };
        let clean = matches!(undo, Undo::Deleted { .. }).then(|| self.clean_trash());
        let ws = asked.unwrap_or(self.session);
        [Some(Out::Do(Cmd::Identify { undo, ws })), clean]
            .into_iter()
            .flatten()
            .collect()
    }

    /// The workspace where the user asked for `op`, the newest such ask, which its answer takes
    /// out, whether the runtime did the operation or refused it (FILES-136).
    pub(super) fn take_asked(&mut self, op: &FileOp) -> Option<usize> {
        let asked = &mut self.history.asked_in;
        let at = asked.iter().rposition(|(asked, _)| asked == op)?;
        Some(asked.remove(at).1)
    }

    /// The runtime refused `op`: an undo whose place is taken, or that waits for a backup, keeps
    /// its action; for each other cause the action leaves the list (FILES-138).
    pub(super) fn refused_undo(&mut self, op: &FileOp, refusal: &Refusal) -> Option<Out> {
        let _ = self.take_asked(op);
        let (_, entry) = self.history.undoing.take_if(|(undone, _)| undone == op)?;
        let stays = matches!(refusal, Refusal::Exists | Refusal::Waits { .. });
        (!stays).then_some(Out::Tree(TreeChange::Remove(entry)))
    }

    /// The identity of the item of `undo` came: the action goes into the list of the active
    /// workspace (FILES-136).
    pub(super) fn identified(undo: Undo, id: Option<FileId>, ws: usize) -> Out {
        let entry = TreeEntry {
            undo,
            id,
            dropped: false,
        };
        Out::Tree(TreeChange::Did { ws, entry })
    }

    /// The operations of the tree among `outs` are asked in the workspace of now (FILES-136); the
    /// oldest go when more than a few wait.
    pub(super) fn asked_in_workspace(&mut self, outs: &[Out]) {
        let ws = self.session;
        let asked = outs.iter().filter_map(|out| match out {
            Out::File(op) => Some((op.clone(), ws)),
            _ => None,
        });
        self.history.asked_in.extend(asked);
        let over = self.history.asked_in.len().saturating_sub(16);
        self.history.asked_in.drain(..over);
    }

    /// Ask the runtime whether the trash can keep the item `rel` of the question of a delete
    /// (FILES-139).
    pub(super) fn check_keep(&self, rel: &Path) -> Out {
        let root = self.store.root.clone();
        let path = root.join(rel);
        Out::Do(Cmd::CheckKeep { root, path })
    }

    /// The runtime found whether the trash keeps `path`: the question of its delete takes it, when
    /// it still asks about `path` (TICKET-1). A `y` that came before goes on when the trash keeps
    /// the item; else the question shows why and waits for a new `y` (FILES-139).
    pub(super) fn keep_checked(&mut self, path: &Path, found: Keep, at: At) -> Option<Out> {
        let yes = mem::take(&mut self.history.yes_waits) && found == Keep::Trash;
        let root = self.store.root.clone();
        let Some(FilePrompt::Delete { rel, keep } | FilePrompt::DeleteFolder { rel, keep }) =
            &mut self.prompt
        else {
            return None;
        };
        if root.join(&*rel) != path {
            return None;
        }
        *keep = Some(found);
        if !yes {
            return None;
        }
        let rel = rel.clone();
        match self.prompt.take() {
            Some(FilePrompt::DeleteFolder { .. }) => self.count_folder(&root, &rel, found),
            _ => self.delete(&root, &rel, found, at),
        }
    }

    /// Clean the trash at the start of zendo (FILES-144).
    pub(super) fn clean_trash(&self) -> Out {
        Out::Do(Cmd::CleanTrash {
            trash: zendo_dir::trash(&self.store.root),
        })
    }
}

/// Why the undo of `undo` does not go, for the fact `fact` of the disk, and whether the action
/// stays in the list: only while its place is taken (FILES-138); none when the disk fits.
fn refusal_words(undo: &Undo, fact: UndoFact) -> Option<(String, bool)> {
    let item = name(undo_path(undo));
    let folder = matches!(undo, Undo::MadeFolder { .. });
    let item = if folder { format!("{item}/") } else { item };
    let why = match (fact, undo) {
        (UndoFact::Fits, _) => return None,
        (UndoFact::Taken, Undo::Deleted { path, .. } | Undo::Moved { old: path, .. }) => {
            return Some((format!("{} is there", name(path)), true));
        }
        (UndoFact::Taken, _) => return Some((format!("{item} is there"), true)),
        (UndoFact::Back, _) => format!("{item} is back already"),
        (UndoFact::NotThere, Undo::Deleted { .. }) => {
            format!("the trash does not hold {item} any more")
        }
        (UndoFact::NotThere, _) => format!("{item} is not there"),
        (UndoFact::Changed, Undo::Deleted { .. }) => format!("{item} changed in the trash"),
        (UndoFact::Changed, Undo::Moved { .. }) => format!("{item} changed since the move"),
        (UndoFact::Changed, _) => format!("{item} changed since it was made"),
        (UndoFact::Full, _) => format!("the folder {item} holds files now"),
        (UndoFact::Unreadable(error), _) => format!("{item}: {error}"),
    };
    Some((why, false))
}

/// The path that the question of the undo of `undo` names.
fn undo_path(undo: &Undo) -> &Path {
    match undo {
        Undo::Deleted { path, .. } | Undo::Made { path, .. } | Undo::MadeFolder { path } => path,
        Undo::Moved { target, .. } => target,
    }
}

/// The name of a file for a message.
fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
#[path = "undo_tests.rs"]
mod tests;
