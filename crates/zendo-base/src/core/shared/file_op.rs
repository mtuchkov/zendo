//! An operation on a file of the repository and why the runtime refused it: the root, the docs
//! group, the library of documents and the runtime name them (FILES-13, FILES-37).
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// An operation on a file of the repository, from the file tree or the notes list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileOp {
    /// Delete the file `path`. In each delete, `trash` is the place in the trash that takes the
    /// item by a rename; none: the delete is for good (FILES-137, FILES-139).
    Delete {
        path: PathBuf,
        trash: Option<Trashed>,
    },
    /// Delete the folder `path` only while it is empty: the runtime deletes no file and no folder
    /// in it (FILES-126).
    DeleteFolder {
        path: PathBuf,
        trash: Option<Trashed>,
    },
    /// Delete the folder `path` with all that it holds, while it holds what the question counted
    /// (`count`): else nothing goes (FILES-127, FILES-130). A link goes as a link (FILES-132).
    /// `unsaved`: the files of text that no file holds yet, by the names of zendo; nothing goes
    /// while one of them is a file in the folder through a link (FILES-129).
    DeleteAll {
        path: PathBuf,
        count: FolderCount,
        trash: Option<Trashed>,
        unsaved: Vec<PathBuf>,
    },
    /// Put the item `trashed` of the trash back at `path`, while `path` is free (FILES-135,
    /// FILES-138).
    Restore {
        trashed: PathBuf,
        path: PathBuf,
    },
    /// Remove the new file `path` while its text is `body`, the text that zendo made: the undo of
    /// a new file (FILES-135, FILES-138).
    Unmake {
        path: PathBuf,
        body: String,
    },
    /// Remove the new folder `path` while it is empty: the undo of a new folder (FILES-135,
    /// FILES-138).
    UnmakeFolder {
        path: PathBuf,
    },
    /// Rename or move: the runtime makes the folder of `target`, and refuses a target that is
    /// there. `done` is the word for the message, "renamed" or "moved"; none for a move that the
    /// model made by itself and shows already.
    Move {
        old: PathBuf,
        target: PathBuf,
        done: Option<&'static str>,
    },
    /// A new file: a markdown note gets `title` in the text of `template`, or alone; a file with
    /// no title is empty. The runtime refuses a path that is there.
    Make {
        path: PathBuf,
        title: Option<String>,
        template: Option<PathBuf>,
    },
    MakeFolder {
        path: PathBuf,
    },
}

/// Why the runtime did not do a file operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A file with the name of the target is there.
    Exists,
    Failed(String),
    /// The backup of `path`, the file or the name that a move takes, waits for the choice of the
    /// user: neither file changes, and `why` names the backup and the step (WRITE-26, S73-1).
    Waits {
        path: PathBuf,
        why: String,
    },
    /// The folder of a delete holds other files or folders than the question counted (FILES-130).
    Changed,
}

/// The place of an item in the trash: a new folder `slot` of the trash, and the item in it at the
/// path that it had, so that the trash itself records where the item goes back (FILES-136,
/// FILES-137).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trashed {
    pub slot: PathBuf,
    pub item: PathBuf,
}

/// Whether the trash can keep the item of a delete, and why not, as the runtime found it before the
/// question (FILES-139 to FILES-142).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    /// The trash keeps it: the delete moves it there (FILES-137).
    Trash,
    /// It is outside the folder that the user trusted (FILES-140).
    Outside,
    /// It is on another file system than the trash (FILES-141).
    OtherDisk,
    /// It holds more than `trash::ITEM` (FILES-142).
    TooLarge,
}

/// An action of the file tree that `tree.undo` takes back, with what its undo needs (FILES-135,
/// FILES-136). The paths are whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Undo {
    /// A delete into the trash: the item of `path` is `trashed` now.
    Deleted { path: PathBuf, trashed: PathBuf },
    /// A rename (`renamed`) or a move of `old` to `target`.
    Moved {
        old: PathBuf,
        target: PathBuf,
        renamed: bool,
    },
    /// A new file, with the text `body` that zendo made.
    Made { path: PathBuf, body: String },
    /// A new folder.
    MadeFolder { path: PathBuf },
}

/// The identity of an item on the disk when an action of the tree was done: an undo goes only
/// while the item has it (FILES-138). A folder compares only its disk and its inode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileId {
    pub dev: u64,
    pub ino: u64,
    pub size: u64,
    pub mtime_ns: i64,
    pub dir: bool,
}

impl FileId {
    /// The item that has `self` is still the item of `entry`, with its size and its time of
    /// change for a file: the item of a delete in the trash (FILES-138).
    pub fn same(&self, entry: &FileId) -> bool {
        self.same_item(entry)
            && (self.dir || (self.size, self.mtime_ns) == (entry.size, entry.mtime_ns))
    }

    /// The item that has `self` is the item of `entry` on the disk, whatever its text: a renamed,
    /// moved or new file (FILES-138).
    pub fn same_item(&self, entry: &FileId) -> bool {
        (self.dev, self.ino, self.dir) == (entry.dev, entry.ino, entry.dir)
    }
}

/// What the runtime found on the disk for the undo of an action of the tree; the library words
/// it and decides whether the action stays in the list (FILES-138).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UndoFact {
    /// The disk fits the action.
    Fits,
    /// Something takes the place that the undo would fill.
    Taken,
    /// The item is at its place again, with the identity of the entry.
    Back,
    /// The item is not there: not in the trash, or not at its place.
    NotThere,
    /// The item is another one than the entry, or changed.
    Changed,
    /// The new folder holds something now.
    Full,
    /// The item could not be read, for this reason.
    Unreadable(String),
}

/// One action of the undo list of the file tree of a workspace, as `.zendo/db.log.json` holds it
/// (FILES-136, UNDO-4): the action, the identity of its item after it, and whether the trash
/// dropped the item of a delete to stay under its limit (FILES-144).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeEntry {
    pub undo: Undo,
    #[serde(default)]
    pub id: Option<FileId>,
    #[serde(default)]
    pub dropped: bool,
}

/// A change of the undo list of the file tree, which the library asks of the history of the
/// documents through the docs group (FILES-136).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeChange {
    /// A new action of the workspace `ws`, where the user asked for it.
    Did { ws: usize, entry: TreeEntry },
    /// The action leaves the list: undone, or it cannot be undone any more (FILES-138).
    Remove(TreeEntry),
    /// The trash dropped its folders `slots`: the deletes of their items cannot be undone
    /// (FILES-144).
    Dropped(Vec<PathBuf>),
}

/// What a folder holds, as the runtime counted it for the question of its delete (FILES-127).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FolderCount {
    /// The files in it and in its folders; a link counts as a file.
    pub files: usize,
    /// The folders in it, at any depth, not itself.
    pub folders: usize,
    /// The files of `files` that the text view of the tree does not show: ignored or hidden.
    pub hidden: usize,
    /// The hash of the paths, the kinds and the sizes of all that it holds: a change between the
    /// question and the delete changes it (FILES-130).
    pub print: u64,
}

impl FolderCount {
    /// The folder holds nothing.
    pub fn is_empty(&self) -> bool {
        self.files == 0 && self.folders == 0
    }
}

/// A request of the runtime for a file, which the library passes up to its parent (decision D3 of
/// #188).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileRequest {
    /// Open the file `path` of the repository, in the version of the active agent session
    /// (FILES-42).
    OpenFile(PathBuf),
    /// Open the file `path` in its tab, at the line `line` from 1, as a link opens it (TABS-1,
    /// TABS-2, LINK-2).
    OpenInTab { path: PathBuf, line: Option<u32> },
}

/// A file action from the tree: `d`, `r` or `m` on a file, or a new file or folder.
#[derive(Clone, Debug)]
pub enum TreeAct {
    File(Option<PathBuf>, char),
    New { folder: bool },
}

impl TreeAct {
    pub fn name(&self) -> &'static str {
        match self {
            TreeAct::File(_, 'd' | 'D') => "delete",
            TreeAct::File(_, 'r') => "rename",
            TreeAct::File(..) => "move",
            TreeAct::New { folder: true } => "new folder",
            TreeAct::New { folder: false } => "new file",
        }
    }
}

/// How the docs group follows a move of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follow {
    /// The file moved: the editors and the writes follow now.
    Now,
    /// The core asked for the move: the editors and the writes follow at its answer.
    Asked,
    /// The runtime refused a move that the core asked for, and the model takes it back.
    Back,
}

#[cfg(test)]
#[path = "file_op_tests.rs"]
mod tests;
