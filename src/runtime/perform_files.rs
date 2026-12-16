//! The commands that write, move and delete the documents of the user.
use std::borrow::Cow;
use std::path::{Path, PathBuf};

use super::Executor;
use super::perform::Context;
use super::write_locked::{Over, under_lock};
use crate::core::app::{BaseHash, FileOp, Msg, Refusal, fit};
use crate::docs::{delta, disk, notes};
use crate::atomic;
use crate::atomic::Locked;
use crate::core::{app, find, library, shared, work as core_work, writes};
use crate::core::shared::Visible;
use crate::core::work::Diffed;
use crate::text::{code, decor, markdown};
use crate::text::decor::{Diff, DiffAsk};
use std::{fs, io};
use std::cmp::Reverse;
use std::collections::HashMap;
use std::io::ErrorKind;
use std::string::FromUtf8Error;

/// WRITE-15: the file is read directly before the write, under its lock (WRITE-17). If it has
/// the hash that the core knows, or there is no file, `body` is written in place (WRITE-8); else
/// nothing is written, and the core gets the file (WRITE-10). A new note, for which the core
/// knows no file, does not take a file that is there: it gets the next free name beside it, and
/// the core hears of it (NOTE-35).
pub(super) fn write_note(context: &Context, write: writes::Cmd) -> Vec<Msg> {
    let writes::Cmd::Write { path, body, base, new, .. } = write;
    let path = context.real(path);
    let written = |path: PathBuf, done: io::Result<Option<String>>| {
        let result = match done {
            Ok(None) => Ok(body.clone()),
            Ok(Some(_)) => Err("a file with this name is there".to_string()),
            Err(error) => Err(error.to_string()),
        };
        let result = result.map_err(|error| format!("{}: {error}", name(&path)));
        Msg::docs(writes::News::Written { path, result })
    };
    match over(&context.locks, &path, &body, base, new) {
        Ok(Some(Over::Disk(_))) if new => {
            let free = free_beside(&path);
            context.placed.lock().unwrap().insert(path.clone(), free.clone());
            let done = over(&context.locks, &free, &body, None, false).map(|over| over.map(|_| String::new()));
            vec![Msg::docs(writes::News::Placed { asked: path, at: free.clone() }), written(free.clone(), done)]
        }
        Ok(Some(Over::Disk(disk))) => vec![Msg::docs(writes::News::Outside { path, disk })],
        Ok(Some(Over::Waits(told))) => vec![*told],
        done => vec![written(path, done.map(|over| over.map(|_| String::new())))],
    }
}

/// Writes `body` over the file `path` if the file fits the base; else gives what the file holds.
/// The base is the hash of the bytes of the file (WRITE-13). A file that is not UTF-8 is not
/// written over: its text in zendo would not hold its bytes (FAIL-5); a new note goes beside it.
fn over(locks: &Path, path: &Path, body: &str, base: Option<BaseHash>, new: bool) -> io::Result<Option<Over<String, Box<Msg>>>> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let waits = |locked: &Locked| Ok(super::perform_backup::waits(path, locked).map(Box::new));
    under_lock(locks, path, &atomic::disk, waits, |old| {
        // The file holds what the core knows, or what the core writes: the write goes on.
        let Some(bytes) = old.filter(|bytes| !base.as_ref().is_some_and(|base| base.is_of(bytes)) && *bytes != body.as_bytes()) else { return Ok(Ok(Cow::Borrowed(body.as_bytes()))) };
        match String::from_utf8(bytes.to_vec()) {
            Ok(disk) => Ok(Err(disk)),
            Err(_) if new => Ok(Err(String::new())),
            Err(_) => Err(not_utf8()),
        }
    })
}

/// The name of a file for a message: the user knows the folder (FAIL-6).
fn name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// The first name beside `path` that no file has: `name-2.md`, `name-3.md`.
fn free_beside(path: &Path) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let names = (2..).map(|n| path.with_file_name(format!("{stem}-{n}{ext}")));
    names.take(10_000).find(|name| !name.exists()).unwrap_or_else(|| path.to_path_buf())
}

/// The operation on the files as they are: a note that got a different name is under that name,
/// and a name inside a folder that moved before is inside its new name, also the target of a move
/// (B4B-190).
pub(super) fn in_place(context: &Context, op: FileOp) -> FileOp {
    let placed = context.placed.lock().unwrap();
    match op {
        FileOp::Delete { path } => FileOp::Delete { path: placed.real(path) },
        FileOp::Move { old, target, done } => FileOp::Move { old: placed.real(old), target: placed.inside(target), done },
        FileOp::Make { path, title, template } => FileOp::Make { path: placed.inside(path), title, template },
        FileOp::MakeFolder { path } => FileOp::MakeFolder { path: placed.inside(path) },
    }
}

pub(super) fn file_op(locks: &Path, op: &FileOp) -> Result<Option<String>, Refusal> {
    file_op_when(Executor::alive(), locks, op)
}

/// `file_op`, when zendo is `alive`: else its error, and no change of a file (FAIL-9). The gate
/// is here, directly before the change, and not only at the start of the command.
pub(super) fn file_op_when(alive: io::Result<()>, locks: &Path, op: &FileOp) -> Result<Option<String>, Refusal> {
    let failed = |error: io::Error| Refusal::Failed(error.to_string());
    alive.map_err(failed)?;
    let folder_of = |path: &Path| path.parent().map_or(Ok(()), fs::create_dir_all);
    match op {
        FileOp::Delete { path } => fs::remove_file(path).map(|()| None).map_err(failed),
        FileOp::Move { target, .. } | FileOp::Make { path: target, .. } if target.exists() => Err(Refusal::Exists),
        FileOp::Move { old, target, .. } => folder_of(target).and_then(|()| fs::rename(old, target)).map(|()| None).map_err(failed),
        FileOp::Make { path, title, template } => {
            let template = template.as_ref().and_then(|file| fs::read_to_string(file).ok());
            let body = title.as_ref().map(|title| library::new_text(title, template.as_deref())).unwrap_or_default();
            folder_of(path).and_then(|()| atomic::in_place(locks, path, &body)).map(|()| Some(body)).map_err(failed)
        }
        FileOp::MakeFolder { path } => fs::create_dir_all(path).map(|()| None).map_err(failed),
    }
}

/// The read, the parse and the wrap of an open, away from the loop of the UI (DOC-9): the text
/// that the library has, else the note of the file with its time. Only the blocks of the screen and
/// the margin at the place of the open render; in a code file each line gets its state too, so
/// that a jump renders only its window. Nothing is highlighted: the view asks for the highlight of
/// its window (DOC-3, R2C-11).
pub(super) fn open_document(context: &Context, ticket: u64, path: PathBuf, text: Option<String>, (wrap, visible): (shared::Wrap, Visible)) -> library::News {
    // A file that is there and that zendo cannot read opens with its reason, not as an empty
    // note (FAIL-6, S71-21); a file that is not there is a new note.
    // A file longer than the windows of a large document hold opens from them (A6b draft).
    if text.is_none() && notes::larger_than(&path, context.large) {
        return library::News::LargeOpened { ticket, path, budget: context.large };
    }
    let loaded = text.is_none().then(|| notes::load_in(&context.locks, &path));
    let refused = loaded.as_ref().and_then(|l| l.as_ref().err()).filter(|_| path.exists()).map(unreadable);
    let read = loaded.and_then(Result::ok);
    let body = text.as_deref().or(read.as_ref().map(|n| n.body()));
    let kept = body.map(|body| {
        let mut kept = (if wrap.code() { markdown::Kept::code(&code::lang_of(&path)) } else { markdown::Kept::new(true) }).named(&path);
        let (height, lead) = (visible.height, visible.lead.min(visible.height));
        let below = height + fit::margin(height) - lead;
        kept.open(&markdown::plain(body), wrap.width(body), visible.line, (height + lead, below));
        Box::new(kept)
    });
    library::News::Opened { ticket, path, read: read.map(Box::new), kept, refused }
}

/// Why a file does not open, without its name, which the core puts in front (S71-28): the words of
/// the refused write for a file that is not UTF-8 text.
fn unreadable(error: &anyhow::Error) -> String {
    if notes::is_busy(error) {
        return "a second zendo writes it now: open it again later".to_string();
    }
    match error.downcast_ref::<FromUtf8Error>() {
        Some(_) => NOT_UTF8.to_string(),
        None => error.to_string(),
    }
}

/// A file that is not UTF-8 text keeps its bytes (FAIL-5).
const NOT_UTF8: &str = "the file is not UTF-8 text, and zendo does not write over it: save it as UTF-8 in another editor";

/// The error of a write over a file that is not UTF-8 text (FAIL-5).
pub(super) fn not_utf8() -> io::Error {
    io::Error::new(ErrorKind::InvalidData, NOT_UTF8)
}

/// The read of the preview of the find panel, away from the loop of the UI: the file, and the
/// blocks of its body at the width `size.0`, with only the rows of a screen of `size.1` rows
/// around the source line `line` rendered (FIND-3, BUDGET-1).
pub(super) fn find_preview(context: &Context, ticket: app::Ticket, path: &Path, line: usize, (width, height): (usize, usize)) -> find::News {
    use crate::text::markdown::Kept;
    // A large document has no preview: it is not read whole (A6b draft).
    let note = (!notes::larger_than(path, context.large)).then(|| notes::load_in(&context.locks, path).ok()).flatten();
    let kept = note.as_ref().map(|note| {
        let mut kept = (if code::is_code(path) { Kept::code(&code::lang_of(path)) } else { Kept::new(true) }).named(path);
        kept.open(&markdown::plain(note.body()), width, line, (height, height));
        Box::new(kept)
    });
    find::News::Preview { ticket, note: note.map(Box::new), kept }
}

/// The highlight of the code of a window into the cache of the view, away from the loop (DOC-3,
/// ASYNC-4): the parse of a run, or the asks of a frame, whose parses start and run here, one after
/// the other, as the executor starts them (the driver of the tests). A message asks for a draw when
/// the cache got something new.
pub(super) fn highlight(context: &Context, highlight: decor::Highlight) -> Vec<Msg> {
    use crate::text::decor::{Filled, Highlight, run};
    let runs = match highlight {
        Highlight::Run(id, ask) => vec![(id, ask)],
        asks => context.decor.lock().unwrap().begin(&asks),
    };
    runs.into_iter().filter_map(|(id, ask)| (run(&context.decor, id, ask) == Filled::New).then_some(Msg::Highlighted)).collect()
}

/// The diff of the delta pane into the cache of the view, away from the loop (ASYNC-4, VIEW-4): the
/// message tells the model its rows and the diffs that the cache keeps, and asks for a draw
/// (VIEW-7). A diff that the cache has comes again with no work.
fn diff(context: &Context, ask: DiffAsk) -> core_work::News {
    use crate::core::work::News;
    let lock = || context.decor.lock().unwrap();
    let diffed = |rows| Diffed { key: ask.key, path: ask.path.clone(), rows };
    if let Some((rows, kept)) = lock().reuse_diff(ask.key) {
        return News::Diffed(Box::new(diffed(rows)), kept);
    }
    let d = delta::compute(&ask.old, &ask.new, 2);
    let rows = (!d.is_empty()).then(|| delta::rows(&d, ask.width));
    let answer = diffed(rows.as_ref().map(Vec::len));
    let kept = lock().keep_diff(ask.key, Diff { label: ask.label, added: d.added, removed: d.removed, rows });
    News::Diffed(Box::new(answer), kept)
}

/// A command of the work, done: the diff of the delta pane, the text of the changes of the note
/// for the chat (WORK-8), or the text of a base of the delta with what the base was (WORK-15,
/// WORK-17). The answer goes to the work through the docs group (COMP-6).
pub(super) fn work(context: &Context, command: core_work::Cmd) -> Msg {
    use crate::core::work::{Cmd, News};
    let news = match command {
        Cmd::Diff(ask) => diff(context, *ask),
        Cmd::DeltaText(ask) => News::Told { diff: delta::unified(&ask.old, &ask.new, &ask.rel), label: ask.label },
        Cmd::Read { rel, ticket, root, rev: Some(rev) } => News::Read { read: Box::new(super::tree_git_read::at_base(&root, &rel, &rev)), rel, ticket },
        Cmd::Read { rel, ticket, root, rev: None } => News::Read { read: Box::new(super::tree_git_read::at_head(&root, &rel)), rel, ticket },
    };
    Msg::docs(news)
}

/// The notes of `dir` and the files `extra` that can be read, the newest first; the files of
/// `extra` that are there no more, not the ones that the load may not look at (S76-22); and the files that a second zendo writes now, whose text the
/// core keeps (S71-23). A folder that cannot be read gives its reason, not an empty list (FAIL-1).
/// A file longer than `large` is not read whole, except `open`, the open note of the library (A6W-91).
pub(super) fn load_notes(locks: &Path, dir: &Path, (extra, open): (&[PathBuf], Option<&Path>), large: u64) -> Result<Loaded, String> {
    let store = notes::Store::new(PathBuf::new(), dir.to_path_buf());
    let (mut all, mut busy) = store.load_all_busy(locks, large).map_err(|error| format!("{error:#}"))?;
    let read = |path: &Path| !all.iter().any(|note| note.path == path) && (Some(path) == open || !notes::larger_than(path, large));
    let more: Vec<&Path> = extra.iter().map(PathBuf::as_path).chain(open.filter(|open| !extra.iter().any(|path| path == open))).filter(|path| read(path)).collect();
    for path in more {
        match notes::load_in(locks, path) {
            Ok(note) => all.push(note),
            Err(error) if notes::is_busy(&error) => busy.push(path.to_path_buf()),
            Err(_) => {}
        }
    }
    all.sort_by_key(|note| Reverse(note.modified));
    Ok((all, extra.iter().filter(|path| matches!(path.try_exists(), Ok(false))).cloned().collect(), busy))
}

/// The notes of a load, the files that are gone, and the files whose read was busy.
pub(super) type Loaded = (Vec<notes::Note>, Vec<PathBuf>, Vec<PathBuf>);

/// The steps from the names of the core to the names of the files, each with its number and the
/// name that the core asked it under: a step is for the commands that named its name before it, so
/// a name follows on only to a later step (S76-32). A step is under the name that the file left,
/// so that a name that an earlier step took there goes on from it (B4B-190).
#[derive(Debug, Default)]
pub(super) struct Placed {
    steps: HashMap<PathBuf, (u64, PathBuf, PathBuf)>,
    made: u64,
}

impl Placed {
    /// The file of `from` is `to` now.
    pub(super) fn insert(&mut self, from: PathBuf, to: PathBuf) {
        self.moved(from.clone(), from, to);
    }

    /// The file that the core asked to move as `asked` left the name `from` for `to`.
    pub(super) fn moved(&mut self, asked: PathBuf, from: PathBuf, to: PathBuf) {
        self.made += 1;
        self.steps.insert(from, (self.made, to, asked));
    }

    /// The core follows the file of `from`: its step goes, under the name that the file left or the
    /// name that the core asked under.
    pub(super) fn remove(&mut self, from: &Path) {
        self.steps.retain(|left, (_, _, asked)| left != from && asked != from);
    }

    /// Where `path` is: its step, and each later step from there on, also the move of a folder
    /// that holds it (B4B-171). A step from another file into the name is later than the steps of
    /// that name, so it does not lead on to them.
    pub(super) fn real(&self, path: PathBuf) -> PathBuf {
        self.follow(path, true)
    }

    /// Where a name that the core gives a file that is not there yet is: inside the new name of
    /// each folder of it that moved, but not where a file of the same name went (B4B-190).
    pub(super) fn inside(&self, path: PathBuf) -> PathBuf {
        self.follow(path, false)
    }

    /// `path` through the steps of its folders, and with `whole` the steps of itself too.
    fn follow(&self, mut path: PathBuf, whole: bool) -> PathBuf {
        let mut after = 0;
        let holds = |from: &Path, path: &Path| path.starts_with(from) && (whole || from != path);
        while let Some((from, (made, to, _))) = self.steps.iter().filter(|(from, (made, ..))| *made > after && holds(from, &path)).min_by_key(|(_, (made, ..))| *made) {
            let rest = path.strip_prefix(from).unwrap_or(Path::new("")).to_path_buf();
            (path, after) = (if rest.as_os_str().is_empty() { to.clone() } else { to.join(rest) }, *made);
        }
        path
    }
}

/// The text of a read.
pub(super) fn was_read(context: &Context, why: app::Why, source: disk::Source) -> Msg {
    use crate::docs::disk::Source;
    match (why, source) {
        (why, Source::At { root, rel, rev }) => Msg::WasRead { why, text: super::tree_git_read::at_base(&root, &rel, &rev).text },
        (why, source) => Msg::WasRead { why, text: disk::read(&context.locks, &source) },
    }
}

#[cfg(test)]
#[path = "perform_files_tests.rs"]
mod tests;
