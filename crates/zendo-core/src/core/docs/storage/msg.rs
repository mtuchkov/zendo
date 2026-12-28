//! The messages and the out-messages of the storage group (COMP-1, COMP-3): what the docs group
//! gives it, with the facts of the library and the editors that a step needs, and what it asks of
//! the library, the editors and the root.
use super::{conflicts, logs, writes};
use crate::core::shared::backup::{Side, Versions};
use crate::core::shared::backup_io::Light;
use crate::core::shared::backup_io::{Cmd as BackupCmd, News as BackupNews};
use crate::core::shared::disk::Stamp;
use crate::core::shared::file_op::Follow;
use crate::core::shared::library_io::Cmd as LibraryCmd;
use crate::core::shared::own_text::{Kept, OwnText};
use crate::core::shared::writes_io::{Cmd as WritesCmd, News as WritesNews};
use crate::core::shared::{AfterWrite, Ticket};
use crate::text::shared::Shared;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// A load of the documents as the library asks it: the ticket, the load that it replaces, the
/// folder, the files that it reads too, and the open note (S76-22, A6W-91).
pub type Load = (
    Ticket,
    Option<Ticket>,
    PathBuf,
    Vec<PathBuf>,
    Option<PathBuf>,
);

/// A message of the storage group: the message of one child, or a step of the group with the facts
/// of the library and the editors that it needs (COMP-5, COMP-7).
#[derive(Debug)]
pub enum Msg {
    /// A message of the writes.
    Writes(writes::Msg),
    /// What the runtime tells the writes: a write ended or failed, the requests of a path ended,
    /// the file changed outside, the file of a new note, a write that met a backup (WRITE-12,
    /// S76-21, NOTE-35, WRITE-26).
    News(WritesNews),
    /// The load of the library that waits changed, as the library tells it: a write asked while
    /// the load before this change waited is from before no waiting load any more (WRITE-31,
    /// S75-4). The navigation group gives each change first of its outs, so a change that their
    /// routing starts comes later, and the last one that the group gets is the load that waits.
    LoadWaits(Option<Ticket>),
    /// The docs group routed the outs of a message of the group, and of each update that they
    /// started: the writes tell the paths whose write waits, when they changed since they told
    /// them last (`Out::Waiting`). The docs group settles after each message, so the paths that
    /// the library keeps end equal to the paths of the writes (WRITE-13).
    Settle,
    /// A message of the undo history of the documents (UNDO-4).
    Logs(logs::Msg),
    /// A message of the backups that wait (WRITE-23).
    Conflicts(conflicts::Msg),
    /// The newest load read or found busy the files `there`, and names the files `gone` (S76-17,
    /// S76-22, S76-28).
    Saw {
        there: Vec<PathBuf>,
        gone: Vec<PathBuf>,
    },
    /// The save of `body` to `path`, `new` for the first save of a new note: the group asks for
    /// the text that the library has under the names where the save takes its base (`Out::Base`).
    Save {
        path: PathBuf,
        body: Shared,
        new: bool,
    },
    /// The answer to `Out::Base`: `known` is the text that the library has under the first of its
    /// names that it knows (WRITE-13, S76-27).
    SaveOn {
        path: PathBuf,
        body: Shared,
        new: bool,
        known: Option<Shared>,
    },
    /// The text of zendo `own` meets the file `path`, whose text the library has as `disk`: it
    /// goes beside the file (WRITE-19); `chosen`: the file holds the version that the user chose
    /// (S74-22).
    Keep {
        path: PathBuf,
        own: String,
        chosen: bool,
        disk: Option<String>,
    },
    /// The answer to `Out::Chose`: the editors have `typed`, the text that they saved and their own
    /// text, for the file `path` (S74-3, S74-17).
    Chosen {
        path: PathBuf,
        chosen: Option<String>,
        zendo: Option<String>,
        typed: Option<(String, String)>,
    },
    /// The newest load came: for each document that an editor writes and the library has, its
    /// text in the library, what the editors saved and have, and the file as the library has it
    /// (WRITE-12, WRITE-18).
    Loaded(Vec<Loaded>),
    /// A load of the documents that the library asks: the group adds the files of its failed
    /// writes, so that the answer of the load names the ones that are gone (S76-22).
    Load(Load),
    /// The user quits: the texts whose write failed go once more (WRITE-7, S76-12).
    Retry,
    /// The user quits, after the retries: a text of zendo in no file keeps zendo open once
    /// (S74-20).
    Quit,
    /// The model takes the file `old` as `new` now, as `follow` says (FILES-13, S76-27, B4B-90).
    Moved {
        old: PathBuf,
        new: PathBuf,
        follow: Follow,
    },
    /// The library followed the move of `old` to `target` that the core asked for (S76-26,
    /// S76-35, B4B-93).
    Followed { old: PathBuf, target: PathBuf },
    /// The library moved the file or the folder `old` to `target` by a move that the waiting moves
    /// did not know (B4B-190).
    Rebased { old: PathBuf, target: PathBuf },
    /// The file `old` is `new` now by a rename from outside (TOOLS-16).
    Renamed { old: PathBuf, new: PathBuf },
    /// The disk refused a move during a quit, with these words (FAIL-6, B4B-90).
    MoveRefused(String),
    /// The tree asked for the move of `old` to `target` with `asked`, else its answer came
    /// (B4B-221, B4B-222).
    TreeMove {
        old: PathBuf,
        target: PathBuf,
        asked: bool,
    },
}

impl Msg {
    /// What the runtime tells the backups (WRITE-23, WRITE-20).
    pub(in crate::core::docs) fn backup_news(news: BackupNews) -> Msg {
        Msg::Conflicts(conflicts::Msg::News(news))
    }

    /// The text of zendo `text` goes beside the file `path` (WRITE-19).
    pub(in crate::core::docs) fn backup_keep(path: PathBuf, text: String, chosen: bool) -> Msg {
        Msg::Conflicts(conflicts::Msg::Keep { path, text, chosen })
    }

    /// Look at the file `path` and its backup (WRITE-23).
    pub(in crate::core::docs) fn backup_look(path: PathBuf) -> Msg {
        Msg::Conflicts(conflicts::Msg::Look(path))
    }

    /// The answer of the user to the question of a backup (WRITE-29).
    pub(in crate::core::docs) fn backup_answer(side: Option<Side>) -> Msg {
        Msg::Conflicts(conflicts::Msg::Answer(side))
    }

    /// Show the question of the backup of `path` (WRITE-18).
    pub(in crate::core::docs) fn backup_show(path: PathBuf) -> Msg {
        Msg::Conflicts(conflicts::Msg::Show(path))
    }

    /// The list of the question moves by `by` rows in `room` rows (S77-1).
    pub(in crate::core::docs) fn backup_scroll(by: isize, room: usize) -> Msg {
        Msg::Conflicts(conflicts::Msg::Scroll { by, room })
    }

    /// The list of the question moves by a page in `room` rows (S77-9).
    pub(in crate::core::docs) fn backup_page(up: bool, room: usize) -> Msg {
        Msg::Conflicts(conflicts::Msg::Page { up, room })
    }

    /// The agent explains the lost changes (WRITE-20).
    pub(in crate::core::docs) fn backup_explain(agent: String) -> Msg {
        Msg::Conflicts(conflicts::Msg::Explain { agent })
    }

    /// The answer of the light model about the lost changes (WRITE-20).
    pub(in crate::core::docs) fn backup_light(light: Light) -> Msg {
        Msg::Conflicts(conflicts::Msg::Light(light))
    }

    /// A look that the library took gives the backups (COMP-3, TICKET-1).
    pub(in crate::core::docs) fn backups_seen(seen: BTreeMap<PathBuf, Stamp>) -> Msg {
        Msg::Conflicts(conflicts::Msg::Seen(seen))
    }

    /// A backup that stops the save of a large document waits, with its two files (A6W-110);
    /// `ours`: the save kept the text of zendo in it (WRITE-19).
    pub(in crate::core::docs) fn backup_waits(
        path: PathBuf,
        versions: Versions,
        ours: bool,
    ) -> Msg {
        Msg::Conflicts(conflicts::Msg::Waits {
            path,
            versions,
            ours,
        })
    }

    /// `step` goes on when the writes of `path` are done (UNDO-12).
    pub(in crate::core::docs) fn writes_then(path: PathBuf, step: AfterWrite) -> Msg {
        Msg::Writes(writes::Msg::Then { path, step })
    }

    /// An exit stopped once for the text of `path` (S76-3).
    pub(in crate::core::docs) fn writes_exit_stopped(path: PathBuf) -> Msg {
        Msg::Writes(writes::Msg::ExitStopped(path))
    }

    /// The document `path` is deleted: its failed write has no more try (S76-16).
    pub(in crate::core::docs) fn writes_deleted(path: PathBuf) -> Msg {
        Msg::Writes(writes::Msg::Deleted(path))
    }

    /// What the runtime tells the writes, after the documents loaded again for a load from before
    /// the write: the writes take it with no second look at the loads (WRITE-31).
    pub(in crate::core::docs) fn written(news: WritesNews) -> Msg {
        Msg::Writes(writes::Msg::News(news))
    }

    /// The history of `rel` goes (UNDO-4).
    pub(in crate::core::docs) fn log_gone(rel: String) -> Msg {
        Msg::Logs(logs::Msg::Remove(rel))
    }

    /// The history of `old` is the history of `new` now (UNDO-4).
    pub(in crate::core::docs) fn log_renamed(old: String, new: String) -> Msg {
        Msg::Logs(logs::Msg::Rename { old, new })
    }

    /// Keep the history `kept` of `rel` (UNDO-4).
    pub(in crate::core::docs) fn log_put(rel: String, kept: Kept) -> Msg {
        Msg::Logs(logs::Msg::Put { rel, kept })
    }

    /// Give the history of `rel` back, when there is one (UNDO-4).
    pub(in crate::core::docs) fn log_resume(rel: String) -> Msg {
        Msg::Logs(logs::Msg::Resume(rel))
    }
}

/// A document of the newest load that an editor writes: its path, its text in the library, the text
/// that the editors saved and their own text, and the file with its new lines (WRITE-12).
#[derive(Debug)]
pub struct Loaded {
    pub path: PathBuf,
    pub text: String,
    pub unsaved: Option<(String, String)>,
    pub disk: Option<String>,
}

/// What the storage group tells the docs group: what goes to the root, and what the library and
/// the editors take.
#[derive(Debug)]
pub enum Out {
    /// The runtime wrote a file: the steps that waited for its writes go on (WRITE-3, UNDO-12).
    Go(Vec<AfterWrite>),
    /// The write of `path` failed with `error`; `stopped`: an exit stopped once for this text
    /// already (WRITE-3, S76-3).
    WriteFailed {
        path: PathBuf,
        error: String,
        stopped: bool,
    },
    /// The runtime gave a new note the file `at` in place of `asked` (NOTE-35).
    NotePlaced { asked: PathBuf, at: PathBuf },
    /// The step waits for the writes of its document (UNDO-12).
    WritesWait,
    /// The paths whose write waits changed to these, on a settle (`Msg::Settle`): the library
    /// keeps them, and a load leaves them out (WRITE-13).
    Waiting(Vec<PathBuf>),
    /// A write of a document for the runtime, which the root sends with its own commands (WRITE-2).
    Write(WritesCmd),
    /// A held write that goes now, as a command in the part of the library, after the moves of the
    /// same step (B4B-82, B4B-93).
    HeldWrite(WritesCmd),
    /// A move that waited for the move before it goes to the runtime (S76-35).
    Move { old: PathBuf, target: PathBuf },
    /// A move that the core asked for goes to the runtime now, with the commands of the root: no
    /// waiting move goes to its old name (S76-35).
    MoveNow { old: PathBuf, target: PathBuf },
    /// A command of the backups (WRITE-23).
    Ask(BackupCmd),
    /// Words of the backups for the status line.
    Flash(String),
    /// A command of the backup of `path` failed, and its text in no file kept a quit once
    /// (WRITE-7, S74-26).
    BackupFailed(PathBuf),
    /// A text of zendo in no file keeps zendo open once, with these words (B4B-94, S74-20).
    Stays(String),
    /// The text of `path` whose write failed goes once more (WRITE-7).
    Retry { path: PathBuf, body: Shared },
    /// The undo history changed: the history file is written again, with this text (UNDO-4).
    Logs(OwnText),
    /// The history that the editor asked for goes on in the editor (UNDO-4).
    Resume(Kept),
    /// The library has `body` as the text of `path` (WRITE-13).
    HasText { path: PathBuf, body: Shared },
    /// The note pane in read mode that holds `path` shows its new text (DOC-1).
    Rebase { path: PathBuf, text: Shared },
    /// The editors that write `path` take the change from outside `text` (WRITE-12).
    External { path: PathBuf, text: String },
    /// The editors and the library take `text` as the text of `path` (S74-3).
    Take { path: PathBuf, text: String },
    /// The text of `path` in the editors is not saved (WRITE-3).
    NotWritten(PathBuf),
    /// The documents load again (S74-2).
    Reload,
    /// The save of `body` to `path` takes its base from the text that the library has under the
    /// first of `names` that it knows: the docs group answers with `Msg::SaveOn` (WRITE-13).
    Base {
        path: PathBuf,
        body: Shared,
        new: bool,
        names: Vec<PathBuf>,
    },
    /// The runtime wrote a file while a load that waited when the model asked for the write still
    /// waits: it may have read the file before the write. The documents load again, after the
    /// write in the ordered lane, and the news goes on after them (WRITE-31, S75-4).
    Old(WritesNews),
    /// The load of `Msg::Load`, built here so that each load also reads the files of the failed
    /// writes, and the load that it replaces: the docs group asks the runtime for it (S76-22).
    Load {
        load: LibraryCmd,
        replaces: Option<Ticket>,
    },
    /// The text of zendo `own` meets the file `path`: the docs group answers with `Msg::Keep` and
    /// the text that the library has (WRITE-19).
    KeepBoth {
        path: PathBuf,
        own: String,
        chosen: bool,
    },
    /// The user chose a side of the backup of `path`, which the file holds as `chosen`; `zendo`:
    /// the text of zendo in the backup. The docs group answers with `Msg::Chosen` and what the
    /// editors have (S74-3).
    Chose {
        path: PathBuf,
        chosen: Option<String>,
        zendo: Option<String>,
    },
}

/// What the writes tell of the choice of a version of a backup: what the editors and the library
/// take, the words, and the rest as `writes_said`; the storage group sends the write on the
/// chosen file (S74-3).
pub(super) fn chosen_said(out: writes::Out) -> Option<Out> {
    match out {
        writes::Out::Take { path, text } => Some(Out::Take { path, text }),
        writes::Out::HasText { path, body } => Some(Out::HasText { path, body }),
        writes::Out::Flash(words) => Some(Out::Flash(words)),
        writes::Out::Reload => Some(Out::Reload),
        writes::Out::KeepBoth { path, own } => Some(Out::KeepBoth {
            path,
            own,
            chosen: true,
        }),
        out => writes_said(out),
    }
}

/// What the writes tell the docs group: the steps that go on, a failed write, the file of a new
/// note, a step that waits, the paths whose write waits; the docs group takes no other out of the
/// writes.
pub(super) fn writes_said(out: writes::Out) -> Option<Out> {
    match out {
        writes::Out::Go(steps) => Some(Out::Go(steps)),
        writes::Out::Failed {
            path,
            error,
            stopped,
        } => Some(Out::WriteFailed {
            path,
            error,
            stopped,
        }),
        writes::Out::Placed { asked, at } => Some(Out::NotePlaced { asked, at }),
        writes::Out::Waits => Some(Out::WritesWait),
        writes::Out::Waiting(paths) => Some(Out::Waiting(paths)),
        writes::Out::NotWritten(path) => Some(Out::NotWritten(path)),
        writes::Out::BackupFailed(path) => Some(Out::BackupFailed(path)),
        _ => None,
    }
}
