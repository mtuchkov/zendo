//! What the runtime reads off the disk and gives the core as values: what a look asks and what it
//! found (`Look`, `Seen`, `Stamp`), the structure file as it is now, where a text comes from, and
//! what the file of a chip gave. The runtime fills them (`runtime::docs::disk_look`,
//! `docs::disk`); this module is the data.
use crate::core::shared::structure::Structure;
use crate::core::shared::tree::base::Rev;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::SystemTime;

/// What to look at.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Look {
    pub root: PathBuf,
    /// The notes folder.
    pub notes: PathBuf,
    /// The open document.
    pub open: Option<PathBuf>,
    /// The paths whose branch the screen can show.
    pub branches: Vec<PathBuf>,
    /// The number of agent sessions: each one can have a worktree.
    pub sessions: usize,
    /// The paths that the screen names: the look tells which ones are not there.
    pub exist: Vec<PathBuf>,
    /// The files to stamp: the rules of git that the colors of the tabs depend on (TABS-22).
    pub stamp: Vec<PathBuf>,
    /// The number of the look, which its answer has too: the core tells an answer that is
    /// older than one that it has, and the answer to a look that it asked for (TICKET-1).
    pub number: u64,
}

/// When the file and its backup `name~~` changed last, and how long they are: a look tells a
/// change of either (WRITE-28).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stamp {
    pub file: Option<(SystemTime, u64)>,
    pub backup: Option<(SystemTime, u64)>,
}

/// What the look found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// The root has a `.git`.
    pub repo: bool,
    /// When the structure file changed last; none: no file.
    pub structure: Option<SystemTime>,
    /// The number of the notes, and the newest change of a note or of the open document.
    pub notes: (usize, Option<SystemTime>),
    /// The notes and the open document whose backup `name~~` is there: no change from outside
    /// (WRITE-24), but its end ends the write of a second zendo, whose change the read of a load
    /// may have missed (S71-27).
    pub backups: BTreeMap<PathBuf, Stamp>,
    /// The open document of the look, and whether its file is there.
    pub open: Option<(PathBuf, bool)>,
    /// The branch of the checkout of each path that the look named.
    pub branches: Vec<(PathBuf, Option<String>)>,
    /// The agent sessions whose worktree is there.
    pub worktrees: BTreeSet<usize>,
    /// The paths of `exist` that are not there.
    pub absent: BTreeSet<PathBuf>,
    /// The text of the prompt file of the repository; none: no file.
    pub prompt: Option<String>,
    /// When the head of git moved last, in the checkout of the open document, else of the root.
    pub git: Option<SystemTime>,
    /// Each file of `stamp`, with when it changed last and how long it is; none: not there.
    pub stamps: Vec<(PathBuf, Option<(SystemTime, u64)>)>,
    /// The number of the look that this is the answer to.
    pub number: u64,
}

/// The structure file of `root` as it is now.
#[derive(Clone, Debug, Default)]
pub struct StructureNow {
    /// None: no file. An error: the first line of why it does not parse.
    pub structure: Option<Result<Structure, String>>,
    /// The things in the file that zendo does not understand.
    pub issues: usize,
    pub seen: Option<SystemTime>,
}

/// Where a text comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    File(PathBuf),
    /// Whether the path is a file: an empty text when it is, with no read of its content.
    IsFile(PathBuf),
    /// Which file the path names, through symbolic links and the case of its letters: a text that
    /// two paths of one file share, with no read of its content; none when it is not there
    /// (TABS-29).
    Identity(PathBuf),
    /// The file `rel`, from the root, in the last commit of its checkout: of its worktree when
    /// it is in one (FILES-34).
    Head {
        root: PathBuf,
        rel: String,
    },
    /// The document `doc`, from the root, in the last commit of `main` (FILES-48).
    Main {
        root: PathBuf,
        doc: String,
    },
    /// The file `rel`, from the root, in the commit `rev` of its checkout (WORK-6, WORK-14).
    At {
        root: PathBuf,
        rel: String,
        rev: Rev,
    },
}

/// What the file of a chip gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opened {
    /// The text of the file, for the chip window.
    Text(String),
    /// The file is open in the program of the system (CLAUDE-52).
    Outside,
    /// The file is gone, or does not open: the words for the chip window (CLAUDE-53).
    Failed(String),
}
