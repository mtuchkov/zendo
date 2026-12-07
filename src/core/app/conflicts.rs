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
    pub fn of(&self, side: Side) -> &Version {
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
    /// The keep of the text of zendo failed: the text is only in the editor (S74-1).
    failed: bool,
    /// The hash of the text of zendo that the keep put into the backup (S74-14).
    kept: Option<BaseHash>,
    /// The keep met a backup that was there: the text of zendo waits apart, for a new backup after
    /// the choice of this one (S74-14).
    apart: bool,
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
    /// A write of `text` to `path` waits for the choice: the question comes again (WRITE-26).
    Again { path: PathBuf, text: String },
    /// A change of the file `path` waits for the choice: the question comes again (S74-7).
    Show(PathBuf),
}

/// What the backups tell their parent.
#[derive(Debug, PartialEq, Eq)]
pub enum Out {
    Ask(Reconcile),
    /// The backup of `path` waits: so do its writes (WRITE-26).
    Hold(PathBuf),
    /// No backup of `path` waits any more. `side`: the choice of zendo that the disk has; none:
    /// the backup went with no choice of this zendo. `ours`: the backup held the text of zendo.
    /// `versions`: the two files at the last read. `apart`: the text of zendo waits for a backup of
    /// its own (S74-14).
    Done { path: PathBuf, side: Option<Side>, ours: bool, versions: Option<Versions>, apart: bool },
    /// A failure for the status bar (FAIL-6, WRITE-27).
    Flash(String),
    /// The text of zendo of `path` is in no file: the editor keeps it as not saved (WRITE-3).
    Unsaved(PathBuf),
}

/// The lines of the backup that the question shows at most.
const LOST: usize = 3;

impl Conflicts {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Keep { path, text } => {
                self.waiting.insert(path.clone(), Waiting { ours: true, kept: Some(BaseHash::of(&text)), ..Waiting::default() });
                vec![Out::Ask(Reconcile::Keep { path: path.clone(), text }), Out::Hold(path)]
            }
            Msg::Seen(seen) => self.seen(seen),
            Msg::Found { path, found } => self.found(path, found),
            Msg::Answer(side) => self.answer(side),
            Msg::Again { path, text } => self.again(path, text),
            Msg::Show(path) => {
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
            Found::Failed(why) => self.failed(path, &why),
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
        // A keep that met a backup that was there: that backup is no text of zendo (S74-14).
        if waiting.ours && waiting.kept.is_some_and(|kept| versions.backup.hash() != Some(kept)) {
            (waiting.ours, waiting.apart) = (false, true);
            outs.push(Out::Flash(format!("{name}~~ was there before: zendo asks about it first; the text of zendo stays in the editor, not saved, and goes into a new {name}~~ after the choice")));
            outs.push(Out::Unsaved(path.clone()));
        }
        if versions.file.text().is_none() && versions.backup.text().is_none() {
            outs.push(Out::Flash(no_text_failure(&name)));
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
        vec![Out::Done { path, side, ours: waiting.ours, versions: waiting.versions, apart: waiting.apart }]
    }

    /// The runtime failed. A keep that failed leaves the text of zendo in the editor alone: it is
    /// not saved, and the next write tries the keep again (S74-1). Else the question stays.
    fn failed(&mut self, path: PathBuf, why: &str) -> Vec<Out> {
        let name = name(&path);
        let Some(waiting) = self.waiting.get_mut(&path) else { return vec![Out::Flash(format!("{name}: {why}"))] };
        waiting.chosen = None;
        if !(waiting.ours && waiting.versions.is_none()) {
            return vec![Out::Flash(format!("{name}: {why}"))];
        }
        waiting.failed = true;
        vec![Out::Flash(format!("{name}: zendo could not keep its text in {name}~~ ({why}): the text is only in the editor, not saved; the next save tries again")), Out::Unsaved(path)]
    }

    /// A write of `text` waits for the choice: the question comes again, and `name~~` keeps its
    /// text (WRITE-26); a keep that failed goes again with `text` (S74-1); with no valid version,
    /// the failure shows again (S74-10).
    fn again(&mut self, path: PathBuf, text: String) -> Vec<Out> {
        let Some(waiting) = self.waiting.get_mut(&path) else { return Vec::new() };
        waiting.later = false;
        if std::mem::take(&mut waiting.failed) {
            return vec![Out::Ask(Reconcile::Keep { path, text })];
        }
        let no_text = waiting.versions.as_ref().is_some_and(|v| v.file.text().is_none() && v.backup.text().is_none());
        if no_text { vec![Out::Flash(no_text_failure(&name(&path)))] } else { Vec::new() }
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

#[path = "conflicts_text.rs"]
mod text;
pub use text::meet;
use text::{lost, name, no_text_failure, question};

#[cfg(test)]
#[path = "conflicts_tests.rs"]
mod tests;
