//! The backups `name~~` that wait for the choice of the user (chapter 14 of the zendo book): the
//! text of zendo that a change from outside meets (WRITE-18, WRITE-19), and the backup of a write
//! that did not end (WRITE-23). While a backup waits, the writes of its file wait too (WRITE-26).
//! The runtime reads and changes the two files under the lock of the file; this part decides, and
//! a choice goes to the disk only while both files hold what the question showed (WRITE-29).
use super::BaseHash;
use crate::docs::disk::Stamp;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// One of the two versions of a file that has a backup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    File,
    Backup,
}

/// What one of the two files holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Version {
    Missing,
    Text(String),
    /// Bytes that are not UTF-8 text: no valid content (WRITE-27).
    Bytes(BaseHash),
}

impl Version {
    pub fn of(bytes: Option<Vec<u8>>) -> Self {
        match bytes.map(String::from_utf8) {
            None => Version::Missing,
            Some(Ok(text)) => Version::Text(text),
            Some(Err(e)) => Version::Bytes(BaseHash::of_bytes(e.as_bytes())),
        }
    }

    /// The hash of the bytes; none for a file that is not there.
    pub fn hash(&self) -> Option<BaseHash> {
        match self {
            Version::Missing => None,
            Version::Text(text) => Some(BaseHash::of(text)),
            Version::Bytes(hash) => Some(*hash),
        }
    }

    pub fn text(&self) -> Option<&str> {
        if let Version::Text(text) = self { Some(text) } else { None }
    }
}

/// The file and its backup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Versions {
    pub file: Version,
    pub backup: Version,
}

impl Versions {
    fn of(&self, side: Side) -> &Version {
        if side == Side::File { &self.file } else { &self.backup }
    }
}

/// What the runtime found at a file, or did with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// No backup is there.
    None,
    /// A second zendo holds the lock of the file: its own write runs.
    Busy,
    Both(Versions),
    /// The choice is on the disk: the file holds the version of the side, and the backup is gone.
    Chosen(Side),
    Failed(String),
}

/// A command of a backup. It goes into the queue of the path of its file (WRITE-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reconcile {
    /// Read the file and its backup (WRITE-23).
    Look { path: PathBuf },
    /// Keep `text` in a new backup beside the file (WRITE-19).
    Keep { path: PathBuf, text: String },
    /// The choice of the user, while the two files have the hashes that the question showed
    /// (WRITE-29).
    Choose { path: PathBuf, keep: Side, file: Option<BaseHash>, backup: Option<BaseHash> },
}

impl Reconcile {
    pub fn path(&self) -> &PathBuf {
        match self {
            Reconcile::Look { path } | Reconcile::Keep { path, .. } | Reconcile::Choose { path, .. } => path,
        }
    }
}

/// A file whose backup waits.
#[derive(Debug, Default)]
struct Waiting {
    /// The two files at the last read; none while the text of zendo goes into the backup.
    versions: Option<Versions>,
    /// The backup holds the text of zendo of this run (WRITE-19); else it is the backup of a write
    /// that did not end (WRITE-23).
    ours: bool,
    /// The choice that went to the runtime.
    chosen: Option<Side>,
    /// The user put the question off: it comes again at the next write of the file (WRITE-26).
    later: bool,
    /// The lines of the backup that the file does not have, the first ones, and their number.
    lost: (Vec<String>, usize),
}

#[derive(Debug, Default)]
pub struct Conflicts {
    waiting: BTreeMap<PathBuf, Waiting>,
    /// The backups of the last look, with their stamps.
    seen: BTreeMap<PathBuf, Stamp>,
    /// The files whose look has not told, or told that a second zendo writes them: the next look
    /// asks again.
    asked: BTreeSet<PathBuf>,
}

/// A message of the backups that wait.
#[derive(Debug)]
pub enum Msg {
    /// The text of zendo `text` and a change of the file `path` from outside meet (WRITE-19).
    Keep { path: PathBuf, text: String },
    /// The backups that a look found (WRITE-23, WRITE-28).
    Seen(BTreeMap<PathBuf, Stamp>),
    Found { path: PathBuf, found: Found },
    /// The answer of the user to the question that shows: a side, or later.
    Answer(Option<Side>),
    /// A write of `path` waits for the choice: the question comes again (WRITE-26).
    Again(PathBuf),
}

/// What the backups tell their parent.
#[derive(Debug, PartialEq, Eq)]
pub enum Out {
    Ask(Reconcile),
    /// The backup of `path` waits: so do its writes (WRITE-26).
    Hold(PathBuf),
    /// No backup of `path` waits any more. `side`: the choice of zendo that the disk has, whose
    /// text is `text`; none: the backup went without it. `ours`: the backup held the text of zendo.
    Done { path: PathBuf, side: Option<Side>, ours: bool, text: Option<String> },
    /// A failure for the status bar (FAIL-6, WRITE-27).
    Flash(String),
}

/// The lines of the backup that the question shows at most.
const LOST: usize = 3;

impl Conflicts {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Keep { path, text } => {
                self.waiting.insert(path.clone(), Waiting { ours: true, ..Waiting::default() });
                vec![Out::Ask(Reconcile::Keep { path: path.clone(), text }), Out::Hold(path)]
            }
            Msg::Seen(seen) => self.seen(seen),
            Msg::Found { path, found } => self.found(path, found),
            Msg::Answer(side) => self.answer(side),
            Msg::Again(path) => {
                self.waiting.get_mut(&path).into_iter().for_each(|waiting| waiting.later = false);
                Vec::new()
            }
        }
    }

    /// A look: each backup that is new or changed, that went, or whose look did not tell, is read
    /// again (WRITE-23, WRITE-28).
    fn seen(&mut self, seen: BTreeMap<PathBuf, Stamp>) -> Vec<Out> {
        let changed = seen.iter().filter(|(path, stamp)| self.seen.get(*path) != Some(stamp)).map(|(path, _)| path);
        let went = self.seen.keys().filter(|path| !seen.contains_key(*path) && self.waiting.contains_key(*path));
        let again: BTreeSet<PathBuf> = changed.chain(went).chain(&self.asked).cloned().collect();
        self.seen = seen;
        self.asked.extend(again.iter().cloned());
        again.into_iter().map(|path| Out::Ask(Reconcile::Look { path })).collect()
    }

    fn found(&mut self, path: PathBuf, found: Found) -> Vec<Out> {
        if found != Found::Busy {
            self.asked.remove(&path);
        }
        match found {
            Found::Busy => Vec::new(),
            Found::None => self.done(path, None),
            Found::Chosen(side) => self.done(path, Some(side)),
            Found::Failed(why) => {
                self.waiting.get_mut(&path).into_iter().for_each(|waiting| waiting.chosen = None);
                vec![Out::Flash(format!("{}: {why}", name(&path)))]
            }
            Found::Both(versions) => self.both(path, versions),
        }
    }

    /// The two files as they are: the question shows, also again after a choice that met other
    /// files (WRITE-29). With no text in either, a failure shows (WRITE-27); two equal files lose
    /// nothing, and the backup goes with no question.
    fn both(&mut self, path: PathBuf, versions: Versions) -> Vec<Out> {
        let name = name(&path);
        let waiting = self.waiting.entry(path.clone()).or_default();
        waiting.later &= waiting.chosen.is_none();
        waiting.chosen = None;
        waiting.lost = lost(versions.file.text().unwrap_or(""), versions.backup.text().unwrap_or(""));
        let mut outs = vec![Out::Hold(path.clone())];
        if versions.file.text().is_none() && versions.backup.text().is_none() {
            outs.push(Out::Flash(format!("{name} and {name}~~ hold no text that zendo can read: compare them in another editor, keep the right one as {name}, then delete {name}~~")));
        } else if versions.file == versions.backup {
            waiting.chosen = Some(Side::File);
            outs.push(Out::Ask(Reconcile::Choose { path, keep: Side::File, file: versions.file.hash(), backup: versions.backup.hash() }));
        }
        waiting.versions = Some(versions);
        outs
    }

    /// No backup of `path` waits: the choice `side` is on the disk, or the backup went.
    fn done(&mut self, path: PathBuf, side: Option<Side>) -> Vec<Out> {
        let Some(waiting) = self.waiting.remove(&path) else { return Vec::new() };
        let text = side.and_then(|side| waiting.versions.as_ref()?.of(side).text().map(str::to_string));
        vec![Out::Done { path, side, ours: waiting.ours, text }]
    }

    /// The answer of the user to the question that shows: the choice goes with the hashes of what
    /// the question showed (WRITE-29); none puts the question off.
    fn answer(&mut self, side: Option<Side>) -> Vec<Out> {
        let Some(path) = self.shown().map(|(path, _)| path.to_path_buf()) else { return Vec::new() };
        let waiting = self.waiting.get_mut(&path).expect("the question of a backup that waits");
        let Some(keep) = side else {
            waiting.later = true;
            return Vec::new();
        };
        waiting.chosen = Some(keep);
        let versions = waiting.versions.as_ref().expect("a question shows the two files");
        vec![Out::Ask(Reconcile::Choose { path, keep, file: versions.file.hash(), backup: versions.backup.hash() })]
    }

    /// The file whose question shows, and the words of the question: none while no backup waits
    /// for a choice of the user.
    pub fn shown(&self) -> Option<(&Path, String)> {
        let asks = |w: &&Waiting| !w.later && w.chosen.is_none() && w.versions.as_ref().is_some_and(|v| v.file.text().is_some() || v.backup.text().is_some());
        let (path, waiting) = self.waiting.iter().find(|(_, waiting)| asks(waiting))?;
        Some((path, question(&name(path), waiting)))
    }

    /// A backup of `path` waits.
    pub fn holds(&self, path: &Path) -> bool {
        self.waiting.contains_key(path)
    }
}

/// The name of a file for a message (FAIL-6).
fn name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

#[path = "conflicts_text.rs"]
mod text;
pub use text::meet;
use text::{lost, question};

#[cfg(test)]
#[path = "conflicts_tests.rs"]
mod tests;
