//! The commands that write, move and delete the documents of the user.
use std::borrow::Cow;
use std::path::{Path, PathBuf};

use super::perform::Context;
use crate::atomic::Step;
use crate::core::app::{BaseHash, FileOp, Msg, Refusal};
use crate::docs::notes;

/// WRITE-15: the file is read directly before the write, under its lock (WRITE-17). If it has
/// the hash that the core knows, or there is no file, `body` is written in place (WRITE-8); else
/// nothing is written, and the core gets the file (WRITE-10). A new note, for which the core
/// knows no file, does not take a file that is there: it gets the next free name beside it, and
/// the core hears of it (NOTE-35).
pub(super) fn write_note(context: &Context, path: PathBuf, body: crate::text::shared::Shared, base: Option<BaseHash>, new: bool) -> Vec<Msg> {
    let path = context.real(path);
    let written = |path: PathBuf, done: std::io::Result<Option<String>>| {
        let result = match done {
            Ok(None) => Ok(body.clone()),
            Ok(Some(_)) => Err("a file with this name is there".to_string()),
            Err(error) => Err(error.to_string()),
        };
        Msg::NoteWritten { path: path.clone(), result: result.map_err(|error| format!("{}: {error}", name(&path))) }
    };
    match over(&context.locks, &path, &body, base, new) {
        Ok(Some(Over::Disk(_))) if new => {
            let free = free_beside(&path);
            context.placed.lock().unwrap_or_else(|e| e.into_inner()).insert(path.clone(), free.clone());
            let done = over(&context.locks, &free, &body, None, false).map(|over| over.map(|_| String::new()));
            vec![Msg::NotePlaced { asked: path, at: free.clone() }, written(free.clone(), done)]
        }
        Ok(Some(Over::Disk(disk))) => vec![Msg::NoteOutside { path, disk }],
        Ok(Some(Over::Waits(told))) => vec![*told],
        done => vec![written(path, done.map(|over| over.map(|_| String::new())))],
    }
}

/// What a write found in the place of the base: the file that a change from outside left (for a
/// note its text), or a backup that waits for the choice of the user, with the two files
/// (WRITE-26).
pub(super) enum Over<T> {
    Disk(T),
    Waits(Box<Msg>),
}

/// Writes `body` over the file `path` if the file fits the base; else gives what the file holds.
/// The base is the hash of the bytes of the file (WRITE-13). A file that is not UTF-8 is not
/// written over: its text in zendo would not hold its bytes (FAIL-5); a new note goes beside it.
fn over(locks: &Path, path: &Path, body: &str, base: Option<BaseHash>, new: bool) -> std::io::Result<Option<Over<String>>> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    under_lock(locks, path, &crate::atomic::disk, |old| {
        // The file holds what the core knows, or what the core writes: the write goes on.
        let Some(bytes) = old.filter(|bytes| !base.as_ref().is_some_and(|base| base.is_of(bytes)) && *bytes != body.as_bytes()) else { return Ok(Ok(Cow::Borrowed(body.as_bytes()))) };
        match String::from_utf8(bytes.to_vec()) {
            Ok(disk) => Ok(Err(disk)),
            Err(_) if new => Ok(Err(String::new())),
            Err(_) => Err(not_utf8()),
        }
    })
}

/// The write of a document of the user under its lock (WRITE-15, WRITE-17, ADR 0029): a backup
/// that waits stops it before the file is read; else `next` makes the new bytes of the file from
/// the bytes that it holds now (none when there is no file), or tells why the file is not written
/// over; the write in place with the backup goes through `disk`.
pub(super) fn under_lock<'b, T>(locks: &Path, path: &Path, disk: &dyn Fn(Step) -> std::io::Result<()>, next: impl FnOnce(Option<&[u8]>) -> std::io::Result<Result<Cow<'b, [u8]>, T>>) -> std::io::Result<Option<Over<T>>> {
    let locked = crate::atomic::lock(locks, path)?;
    // A backup that waits stops the write before the file is read: a half file is no change
    // from outside, and the write waits for the choice of the user (WRITE-26).
    if let Some(told) = super::perform_backup::waits(path, &locked) {
        return Ok(Some(Over::Waits(Box::new(told))));
    }
    let old = locked.read()?;
    match next(old.as_deref())? {
        Ok(bytes) => locked.write_with(old.as_deref(), &bytes, disk).map(|()| None),
        Err(disk) => Ok(Some(Over::Disk(disk))),
    }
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
    let placed = context.placed.lock().unwrap_or_else(|e| e.into_inner());
    match op {
        FileOp::Delete { path } => FileOp::Delete { path: placed.real(path) },
        FileOp::Move { old, target, done } => FileOp::Move { old: placed.real(old), target: placed.inside(target), done },
        FileOp::Make { path, title, template } => FileOp::Make { path: placed.inside(path), title, template },
        FileOp::MakeFolder { path } => FileOp::MakeFolder { path: placed.inside(path) },
    }
}

pub(super) fn file_op(locks: &Path, op: &FileOp) -> Result<Option<String>, Refusal> {
    let failed = |error: std::io::Error| Refusal::Failed(error.to_string());
    let folder_of = |path: &Path| path.parent().map_or(Ok(()), std::fs::create_dir_all);
    match op {
        FileOp::Delete { path } => std::fs::remove_file(path).map(|()| None).map_err(failed),
        FileOp::Move { target, .. } | FileOp::Make { path: target, .. } if target.exists() => Err(Refusal::Exists),
        FileOp::Move { old, target, .. } => folder_of(target).and_then(|()| std::fs::rename(old, target)).map(|()| None).map_err(failed),
        FileOp::Make { path, title, template } => {
            let template = template.as_ref().and_then(|file| std::fs::read_to_string(file).ok());
            let body = title.as_ref().map(|title| crate::core::app::new_text(title, template.as_deref())).unwrap_or_default();
            folder_of(path).and_then(|()| crate::atomic::in_place(locks, path, &body)).map(|()| Some(body)).map_err(failed)
        }
        FileOp::MakeFolder { path } => std::fs::create_dir_all(path).map(|()| None).map_err(failed),
    }
}

/// The read, the parse and the wrap of an open, away from the loop of the UI (DOC-9): the text
/// that the library has, else the note of the file with its time. Only the blocks of the screen and
/// the margin at the place of the open render; in a code file each line gets its state too, so
/// that a jump renders only its window. Nothing is highlighted: the view asks for the highlight of
/// its window (DOC-3, R2C-11).
pub(super) fn open_document(context: &Context, ticket: u64, path: PathBuf, text: Option<String>, (wrap, visible): (crate::core::app::Wrap, crate::core::app::Visible)) -> Msg {
    // A file that is there and that zendo cannot read opens with its reason, not as an empty
    // note (FAIL-6, S71-21); a file that is not there is a new note.
    // A file longer than the windows of a large document hold opens from them (A6b draft).
    if text.is_none() && notes::larger_than(&path, context.large) {
        return Msg::LargeOpened { ticket, path, budget: context.large };
    }
    let loaded = text.is_none().then(|| notes::load_in(&context.locks, &path));
    let refused = loaded.as_ref().and_then(|l| l.as_ref().err()).filter(|_| path.exists()).map(unreadable);
    let read = loaded.and_then(Result::ok);
    let body = text.as_deref().or(read.as_ref().map(|n| n.body()));
    let kept = body.map(|body| {
        let mut kept = (if wrap.code() { crate::text::markdown::Kept::code(&crate::text::code::lang_of(&path)) } else { crate::text::markdown::Kept::new(true) }).named(&path);
        let (height, lead) = (visible.height, visible.lead.min(visible.height));
        let below = height + crate::core::app::fit::margin(height) - lead;
        kept.open(&crate::text::markdown::plain(body), wrap.width(body), visible.line, (height + lead, below));
        Box::new(kept)
    });
    Msg::DocumentOpened { ticket, path, read: read.map(Box::new), kept, refused }
}

/// Why a file does not open, without its name, which the core puts in front (S71-28): the words of
/// the refused write for a file that is not UTF-8 text.
fn unreadable(error: &anyhow::Error) -> String {
    if notes::is_busy(error) {
        return "a second zendo writes it now: open it again later".to_string();
    }
    match error.downcast_ref::<std::string::FromUtf8Error>() {
        Some(_) => NOT_UTF8.to_string(),
        None => error.to_string(),
    }
}

/// A file that is not UTF-8 text keeps its bytes (FAIL-5).
const NOT_UTF8: &str = "the file is not UTF-8 text, and zendo does not write over it: save it as UTF-8 in another editor";

/// The error of a write over a file that is not UTF-8 text (FAIL-5).
pub(super) fn not_utf8() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, NOT_UTF8)
}

/// The read of the preview of the find panel, away from the loop of the UI: the file, and the
/// blocks of its body at the width `size.0`, with only the rows of a screen of `size.1` rows
/// around the source line `line` rendered (FIND-3, BUDGET-1).
pub(super) fn find_preview(context: &Context, ticket: crate::core::app::Ticket, path: &Path, line: usize, (width, height): (usize, usize)) -> Msg {
    use crate::text::markdown::Kept;
    // A large document has no preview: it is not read whole (A6b draft).
    let note = (!notes::larger_than(path, context.large)).then(|| notes::load_in(&context.locks, path).ok()).flatten();
    let kept = note.as_ref().map(|note| {
        let mut kept = (if crate::text::code::is_code(path) { Kept::code(&crate::text::code::lang_of(path)) } else { Kept::new(true) }).named(path);
        kept.open(&crate::text::markdown::plain(note.body()), width, line, (height, height));
        Box::new(kept)
    });
    Msg::FindPreview { ticket, note: note.map(Box::new), kept }
}

/// The first candidate of the link whose target is there, in the texts in their order (LINK-3).
/// The home folder is the one of the user of the process.
pub(super) fn find_link(ask: &crate::core::app::LinkAsk) -> Option<crate::docs::link_find::Opening> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let bases = crate::docs::link_find::Bases { dirs: &ask.dirs, notes: &ask.notes, home: home.as_deref(), doc: ask.doc.as_deref() };
    ask.found.iter().find_map(|found| crate::docs::link_find::resolve(found, &bases))
}

/// The highlight of the code of a window into the cache of the view, away from the loop (DOC-3,
/// ASYNC-4): the parse of a run, or the asks of a frame, whose parses start and run here, one after
/// the other, as the executor starts them (the driver of the tests). A message asks for a draw when
/// the cache got something new.
pub(super) fn highlight(context: &Context, highlight: crate::text::decor::Highlight) -> Vec<Msg> {
    use crate::text::decor::{Filled, Highlight, run};
    let runs = match highlight {
        Highlight::Run(id, ask) => vec![(id, ask)],
        asks => context.decor.lock().unwrap_or_else(|e| e.into_inner()).begin(&asks),
    };
    runs.into_iter().filter_map(|(id, ask)| (run(&context.decor, id, ask) == Filled::New).then_some(Msg::Highlighted)).collect()
}

/// The diff of the delta pane into the cache of the view, away from the loop (ASYNC-4, VIEW-4): the
/// message tells the model its rows and the diffs that the cache keeps, and asks for a draw
/// (VIEW-7). A diff that the cache has comes again with no work.
pub(super) fn diff(context: &Context, ask: crate::text::decor::DiffAsk) -> Vec<Msg> {
    let lock = || context.decor.lock().unwrap_or_else(|e| e.into_inner());
    let diffed = |rows| crate::core::app::Diffed { key: ask.key, path: ask.path.clone(), rows };
    if let Some((rows, kept)) = lock().reuse_diff(ask.key) {
        return vec![Msg::Diffed(Box::new(diffed(rows)), kept)];
    }
    let d = crate::docs::delta::compute(&ask.old, &ask.new, 2);
    let rows = (!d.is_empty()).then(|| crate::docs::delta::rows(&d, ask.width));
    let answer = diffed(rows.as_ref().map(Vec::len));
    let kept = lock().keep_diff(ask.key, crate::text::decor::Diff { label: ask.label, added: d.added, removed: d.removed, rows });
    vec![Msg::Diffed(Box::new(answer), kept)]
}

/// The notes of `dir` and the files `extra` that can be read, the newest first; the files of
/// `extra` that are there no more, not the ones that the load may not look at (S76-22); and the files that a second zendo writes now, whose text the
/// core keeps (S71-23). A folder that cannot be read gives its reason, not an empty list (FAIL-1).
/// A file longer than `large` is not read whole: it opens from its windows (A6b draft).
pub(super) fn load_notes(locks: &Path, dir: &Path, extra: &[PathBuf], large: u64) -> Result<Loaded, String> {
    let store = notes::Store::new(PathBuf::new(), dir.to_path_buf());
    let (mut all, mut busy) = store.load_all_busy(locks, large).map_err(|error| format!("{error:#}"))?;
    let more: Vec<&PathBuf> = extra.iter().filter(|path| !all.iter().any(|note| &note.path == *path) && !notes::larger_than(path, large)).collect();
    for path in more {
        match notes::load_in(locks, path) {
            Ok(note) => all.push(note),
            Err(error) if notes::is_busy(&error) => busy.push(path.clone()),
            Err(_) => {}
        }
    }
    all.sort_by_key(|note| std::cmp::Reverse(note.modified));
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
    steps: std::collections::HashMap<PathBuf, (u64, PathBuf, PathBuf)>,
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
    pub(super) fn remove(&mut self, from: &std::path::Path) {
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

#[cfg(test)]
#[path = "perform_files_tests.rs"]
mod tests;
