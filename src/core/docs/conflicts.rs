//! The backups `name~~` that wait for the choice of the user (chapter 14 of the zendo book): the
//! text of zendo that a change from outside meets (WRITE-18, WRITE-19), and the backup of a write
//! that did not end (WRITE-23). While a backup waits, the writes of its file wait too (WRITE-26).
//! The runtime reads and changes the two files under the lock of the file; this part decides, and
//! a choice goes to the disk only while both files hold what the question showed (WRITE-29).
//! A component of the docs group (COMP-1): its commands go up in its `Out`, the answers of the
//! runtime come down in its `Msg` (COMP-6), and its view gives what the question shows (VIEW-1).
use crate::core::shared::BaseHash;
use crate::core::shared::agent::api::Api;
use crate::core::shared::disk::Stamp;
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
    /// A file larger than the budget of the windows of a document: its bytes and their hash, and
    /// not its text, which the core does not hold (DOC-27, A6W-110).
    Large {
        len: u64,
        hash: BaseHash,
    },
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
            Version::Bytes(hash) | Version::Large { hash, .. } => Some(hash.clone()),
        }
    }

    /// Whether the version holds valid content: a text, or a large text that the core does not
    /// hold (WRITE-27).
    pub fn valid(&self) -> bool {
        matches!(self, Version::Text(_) | Version::Large { .. })
    }

    pub fn text(&self) -> Option<&str> {
        if let Version::Text(text) = self {
            Some(text)
        } else {
            None
        }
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
        if side == Side::File {
            &self.file
        } else {
            &self.backup
        }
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

/// A command of a backup. It goes into the queue of the path of its file (WRITE-1); the question
/// to the light model has no file and goes on its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Read the file and its backup (WRITE-23).
    Look { path: PathBuf },
    /// Keep `text` in a new backup beside the file (WRITE-19).
    Keep { path: PathBuf, text: String },
    /// The choice of the user, while the two files have the hashes that the question showed
    /// (WRITE-29).
    Choose {
        path: PathBuf,
        keep: Side,
        file: Option<BaseHash>,
        backup: Option<BaseHash>,
    },
    /// Ask the light model `api` `prompt`, the question with `ticket` about the lost changes; its
    /// answer comes back in `News::Explained` (WRITE-20, TICKET-1).
    Explain {
        api: Api,
        ticket: u64,
        prompt: String,
    },
}

impl Cmd {
    /// The file of the command; none for the question to the light model.
    pub fn path(&self) -> Option<&PathBuf> {
        match self {
            Cmd::Look { path } | Cmd::Keep { path, .. } | Cmd::Choose { path, .. } => Some(path),
            Cmd::Explain { .. } => None,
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
    /// The changes of the backup that the file loses (WRITE-20), and the first row of their list
    /// that shows.
    lost: Vec<Lost>,
    scroll: usize,
    /// The keep of the text of zendo failed: the text is only in the editor (S74-1).
    failed: bool,
    /// The hash of the text of zendo that the keep put into the backup (S74-14).
    kept: Option<BaseHash>,
    /// The keep met a backup that was there: the text of zendo waits apart, for a new backup after
    /// the choice of this one (S74-14).
    apart: bool,
    /// A read found the backup with the text of the keep: a later other text is a change by hand
    /// (S74-22).
    kept_seen: bool,
    /// The backup of zendo changed since zendo wrote it (S74-22).
    changed: bool,
    /// The file holds the version that the user chose before (S74-22).
    after_choice: bool,
    /// What Claude says about the lost changes of these two files (WRITE-20).
    explain: Option<Explain>,
}

#[derive(Debug, Default)]
pub struct Conflicts {
    waiting: BTreeMap<PathBuf, Waiting>,
    /// The backups of the last look, with their stamps.
    seen: BTreeMap<PathBuf, Stamp>,
    /// The files whose look has not told, or told that a second zendo writes them: the next look
    /// asks again.
    asked: BTreeSet<PathBuf>,
    /// The ticket of the last question to the light model about lost changes (TICKET-1).
    explains: u64,
    /// The name of the agent that explains the lost changes, from the last click (CODEXCLI-4).
    agent: String,
    /// The light model that explains the lost changes (WRITE-20).
    light: Light,
}

/// A message of the backups that wait.
#[derive(Debug)]
pub enum Msg {
    /// The text of zendo `text` and a change of the file `path` from outside meet (WRITE-19).
    /// `chosen`: the file holds the version that the user chose before (S74-22).
    Keep {
        path: PathBuf,
        text: String,
        chosen: bool,
    },
    /// The backups that a look found (WRITE-23, WRITE-28).
    Seen(BTreeMap<PathBuf, Stamp>),
    /// What a save of a large document found at the file `path` and its backup that waits
    /// (WRITE-26, A6W-110).
    Waits { path: PathBuf, versions: Versions },
    /// A write of `path` met a backup that waits: its writes wait, and the backups look at the two
    /// files (WRITE-26).
    Look(PathBuf),
    /// What the runtime tells of a command of the backups (COMP-6).
    News(News),
    /// The answer of the user to the question that shows: a side, or later.
    Answer(Option<Side>),
    /// A write of `text` to `path` waits for the choice: the question comes again (WRITE-26).
    Again { path: PathBuf, text: String },
    /// A change of the file `path` waits for the choice: the question comes again (S74-7).
    Show(PathBuf),
    /// The list of the changes of the question that shows moves by `by` rows; it shows in `room`
    /// rows of the screen (WRITE-20, S77-1).
    Scroll { by: isize, room: usize },
    /// The list moves by a page, `up` or down, in `room` rows of the screen (S77-3, S77-9).
    Page { up: bool, room: usize },
    /// The user asks the agent `agent` to explain the lost changes of the question that shows
    /// (WRITE-20).
    Explain { agent: String },
    /// The light model that asks for the explanations changed, as the root knows it (WRITE-20,
    /// NAMES-21).
    Light(Light),
}

/// What the runtime tells the backups: the answer of a command of theirs, which the root gives on
/// through the docs group (COMP-6).
#[derive(Debug)]
pub enum News {
    /// What the runtime found at the file `path` and its backup, or did with them (WRITE-23).
    Found { path: PathBuf, found: Found },
    /// The answer of the model to the question with `ticket`, or why there is none (TICKET-1).
    Explained {
        ticket: u64,
        answer: Result<String, String>,
    },
}

/// What the backups tell their parent.
#[derive(Debug, PartialEq, Eq)]
pub enum Out {
    Ask(Cmd),
    /// The backup of `path` waits: so do its writes (WRITE-26).
    Hold(PathBuf),
    /// No backup of `path` waits any more. `side`: the choice of zendo that the disk has; none:
    /// the backup went with no choice of this zendo. `ours`: the backup held the text of zendo.
    /// `versions`: the two files at the last read. `apart`: the text of zendo waits for a backup of
    /// its own (S74-14).
    Done {
        path: PathBuf,
        side: Option<Side>,
        ours: bool,
        versions: Option<Versions>,
        apart: bool,
    },
    /// A failure for the status bar (FAIL-6, WRITE-27).
    Flash(String),
    /// The text of zendo of `path` is in no file: the editor keeps it as not saved (WRITE-3).
    Unsaved(PathBuf),
    /// A command of the backup of `path` failed (WRITE-27); the parent tells it on (COMP-3).
    Failed(PathBuf),
}

impl Conflicts {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Keep { path, text, chosen } => {
                self.waiting.insert(
                    path.clone(),
                    Waiting {
                        ours: true,
                        kept: Some(BaseHash::of(&text)),
                        after_choice: chosen,
                        ..Waiting::default()
                    },
                );
                vec![
                    Out::Ask(Cmd::Keep {
                        path: path.clone(),
                        text,
                    }),
                    Out::Hold(path),
                ]
            }
            Msg::Seen(seen) => self.seen(seen),
            Msg::Look(path) => {
                self.waiting.entry(path.clone()).or_default();
                self.asked.insert(path.clone());
                vec![Out::Ask(Cmd::Look { path: path.clone() }), Out::Hold(path)]
            }
            Msg::Waits { path, versions } => self.found(path, Found::Both(versions)),
            Msg::News(News::Found { path, found }) => self.found(path, found),
            Msg::Answer(side) => self.answer(side),
            Msg::Again { path, text } => self.again(path, text),
            Msg::Scroll { by, room } => self.scroll(by, room),
            Msg::Page { up, room } => self.page(up, room),
            Msg::Explain { agent } => self.explain(agent),
            Msg::Light(light) => {
                self.light = light;
                Vec::new()
            }
            Msg::News(News::Explained { ticket, answer }) => self.explained(ticket, answer),
            Msg::Show(path) => {
                self.waiting
                    .get_mut(&path)
                    .into_iter()
                    .for_each(|waiting| waiting.later = false);
                Vec::new()
            }
        }
    }

    /// A look: each backup that is new or changed, that went, or whose look did not tell, is read
    /// again (WRITE-23, WRITE-28).
    fn seen(&mut self, seen: BTreeMap<PathBuf, Stamp>) -> Vec<Out> {
        let changed = seen
            .iter()
            .filter(|(path, stamp)| self.seen.get(*path) != Some(stamp))
            .map(|(path, _)| path);
        let went = self
            .seen
            .keys()
            .filter(|path| !seen.contains_key(*path) && self.waiting.contains_key(*path));
        let again: BTreeSet<PathBuf> = changed.chain(went).chain(&self.asked).cloned().collect();
        self.seen = seen;
        self.asked.extend(again.iter().cloned());
        again
            .into_iter()
            .map(|path| Out::Ask(Cmd::Look { path }))
            .collect()
    }

    /// The answer of the user to the question that shows: the choice goes with the hashes of what
    /// the question showed (WRITE-29); none puts the question off.
    fn answer(&mut self, side: Option<Side>) -> Vec<Out> {
        let Some(path) = self.asking().map(|(path, _)| path.clone()) else {
            return Vec::new();
        };
        let waiting = self
            .waiting
            .get_mut(&path)
            .expect("the question of a backup that waits");
        let Some(keep) = side else {
            waiting.later = true;
            return Vec::new();
        };
        waiting.chosen = Some(keep);
        // The choice ends a question to Claude: its answer goes (TICKET-1, WRITE-20).
        waiting
            .explain
            .take_if(|explain| matches!(explain, Explain::Asking(_)));
        let versions = waiting
            .versions
            .as_ref()
            .expect("a question shows the two files");
        vec![Out::Ask(Cmd::Choose {
            path,
            keep,
            file: versions.file.hash(),
            backup: versions.backup.hash(),
        })]
    }

    /// A backup of `path` waits.
    pub fn holds(&self, path: &Path) -> bool {
        self.waiting.contains_key(path)
    }
}

mod text;
pub use text::{Lost, Row, rows};
use text::{lost, name, no_text_failure, question};

mod view;
pub use view::{View, window};
mod explain;
mod found;
use explain::Explain;
pub use explain::Light;

#[cfg(test)]
#[path = "conflicts_tests.rs"]
mod tests;
