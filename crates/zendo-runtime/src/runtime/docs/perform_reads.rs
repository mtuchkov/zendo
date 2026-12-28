//! The reads of the documents of the user for the commands, away from the loop of the UI: an open,
//! the preview of the find panel, the notes of a load, the text of a version (DOC-9, FIND-3).
use crate::core::shared::find_io::News as FindNews;
use crate::core::shared::{Visible, disk::Source, library_io::News as LibraryNews, note::Note};
use crate::core::{app, shared};
use crate::docs::{disk, notes};
use crate::runtime::perform::Context;
use crate::text::{code, markdown};
use std::cmp::Reverse;
use std::path::{Path, PathBuf};
use std::string::FromUtf8Error;

/// The read, the parse and the wrap of an open, away from the loop of the UI (DOC-9): the text
/// that the library has, else the note of the file with its time. Only the blocks of the screen and
/// the margin at the place of the open render; in a code file each line gets its state too, so
/// that a jump renders only its window. Nothing is highlighted: the view asks for the highlight of
/// its window (DOC-3, R2C-11).
pub(in crate::runtime) fn open_document(
    context: &Context,
    ticket: u64,
    path: PathBuf,
    text: Option<String>,
    (wrap, visible): (shared::Wrap, Visible),
) -> LibraryNews {
    // A file that is there and that zendo cannot read opens with its reason, not as an empty
    // note (FAIL-6, S71-21); a file that is not there is a new note.
    // A file longer than the windows of a large document hold opens from them, with the height of
    // the screen that the open asked with (DOC-27).
    if text.is_none() && notes::larger_than(&path, context.large) {
        return LibraryNews::LargeOpened {
            ticket,
            path,
            budget: context.large,
            height: visible.height,
        };
    }
    let loaded = text
        .is_none()
        .then(|| notes::load_in(&context.locks, &path));
    let refused = loaded
        .as_ref()
        .and_then(|l| l.as_ref().err())
        .filter(|_| path.exists())
        .map(unreadable);
    let read = loaded.and_then(Result::ok);
    let body = text.as_deref().or(read.as_ref().map(|n| n.body()));
    let around = (visible.height, visible.lead, visible.margin);
    let kept = body.map(|body| {
        Box::new(markdown::Kept::opened(
            &path,
            body,
            (wrap.code(), wrap.width(body)),
            visible.line,
            around,
        ))
    });
    LibraryNews::Opened {
        ticket,
        path,
        read: read.map(Box::new),
        kept,
        refused,
    }
}

/// Why a file does not open, without its name, which the core puts in front (S71-28): the words of
/// the refused write for a file that is not UTF-8 text.
fn unreadable(error: &anyhow::Error) -> String {
    if notes::is_busy(error) {
        return "a second zendo writes it now: open it again later".to_string();
    }
    match error.downcast_ref::<FromUtf8Error>() {
        Some(_) => super::perform_files::NOT_UTF8.to_string(),
        None => error.to_string(),
    }
}

/// The read of the preview of the find panel, away from the loop of the UI: the file, and the
/// blocks of its body at the width `size.0`, with only the rows of a screen of `size.1` rows
/// around the source line `line` rendered (FIND-3, BUDGET-1).
pub(in crate::runtime) fn find_preview(
    context: &Context,
    ticket: app::Ticket,
    path: &Path,
    line: usize,
    (width, height): (usize, usize),
) -> FindNews {
    use crate::text::markdown::Kept;
    // A large document has no preview: it is not read whole (A6b draft).
    let note = (!notes::larger_than(path, context.large))
        .then(|| notes::load_in(&context.locks, path).ok())
        .flatten();
    let kept = note.as_ref().map(|note| {
        let mut kept = (if code::is_code(path) {
            Kept::code(&code::lang_of(path))
        } else {
            Kept::new(true)
        })
        .named(path);
        kept.open(&markdown::plain(note.body()), width, line, (height, height));
        Box::new(kept)
    });
    FindNews::Preview {
        ticket,
        note: note.map(Box::new),
        kept,
    }
}

/// The notes of `dir` and the files `extra` that can be read, the newest first; the files of
/// `extra` that are there no more, not the ones that the load may not look at (S76-22); and the files that a second zendo writes now, whose text the
/// core keeps (S71-23). A folder that cannot be read gives its reason, not an empty list (FAIL-1).
/// A file longer than `large` is not read whole, except `open`, the open note of the library (A6W-91).
pub(in crate::runtime) fn load_notes(
    locks: &Path,
    dir: &Path,
    (extra, open): (&[PathBuf], Option<&Path>),
    large: u64,
) -> Result<Loaded, String> {
    let (mut all, mut busy) =
        notes::load_all_busy(dir, locks, large).map_err(|error| format!("{error:#}"))?;
    let read = |path: &Path| {
        !all.iter().any(|note| note.path == path)
            && (Some(path) == open || !notes::larger_than(path, large))
    };
    let more: Vec<&Path> = extra
        .iter()
        .map(PathBuf::as_path)
        .chain(open.filter(|open| !extra.iter().any(|path| path == open)))
        .filter(|path| read(path))
        .collect();
    for path in more {
        match notes::load_in(locks, path) {
            Ok(note) => all.push(note),
            Err(error) if notes::is_busy(&error) => busy.push(path.to_path_buf()),
            Err(_) => {}
        }
    }
    all.sort_by_key(|note| Reverse(note.modified));
    Ok((
        all,
        extra
            .iter()
            .filter(|path| matches!(path.try_exists(), Ok(false)))
            .cloned()
            .collect(),
        busy,
    ))
}

/// The notes of a load, the files that are gone, and the files whose read was busy.
pub(in crate::runtime) type Loaded = (Vec<Note>, Vec<PathBuf>, Vec<PathBuf>);

/// The text of a read, for the message of the root (`WasRead`); none when there is no such file or
/// commit.
pub(in crate::runtime) fn read_text(context: &Context, source: Source) -> Option<String> {
    match source {
        Source::At { root, rel, rev } => super::tree_git_read::at_base(&root, &rel, &rev).text,
        source => disk::read(&context.locks, &source),
    }
}
