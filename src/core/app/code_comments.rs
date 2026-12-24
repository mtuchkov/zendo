//! The comments of documentation of a code file (docs/zendo/files/files-code-comments.md, ADR
//! 0037): in read mode, while the server of the file is ready, the core asks it once for the
//! semantic tokens of each text of the file, with a ticket; the lines of the tokens `comment` with
//! the modifier `documentation` that start their line go to the document of the note pane, which
//! renders them as markdown, if its text is still the one that the server read (FILES-119,
//! FILES-120). While the server does not run, every comment shows as it is. The screen holds to the
//! text of its top row when the places come (FILES-124). The code group asks the server for the
//! tokens (`core::codenav`).
use super::{App, Commands, Pass};
use crate::core::app::codenav::code_msg;
use crate::core::app::read::large;
use crate::core::app::{files_apply, fit, info};
use crate::core::codenav::Msg;
use crate::core::docs::editor;
use crate::core::docs::editor::Comments;
use crate::core::{docs, ui};
use crate::text::{code, link_ref, select};
use std::ops::Range;
use std::path::PathBuf;

/// What the note pane shows: a code file in read mode whose text it holds and whose rows the
/// document has, with no float, no version of another session and no plain rows of a large file
/// over it: the places that come apply to that document.
fn seen(app: &App) -> Msg {
    let none = Msg::comments(None, (false, false), None, false);
    let files = app.docs.library_view();
    let plain = !app.docs.float_open()
        && files.opening.is_none()
        && files.peek.is_none()
        && large::lines(app).is_none();
    let Some((path, version)) = app.docs.held_version().filter(|(p, _)| {
        plain && !app.docs.writing() && files.current.is_some_and(|c| c == p) && code::is_code(p)
    }) else {
        return none;
    };
    let Some((shows, has)) = app.docs.read_comments(path, version) else {
        return none;
    };
    let served = app.codenav.serves(path);
    let ready = served && app.codenav.ready(path);
    let doc = Some((path.to_path_buf(), version));
    Msg::comments(doc, (served, ready), has, shows)
}

/// The end of each step: a text whose places the document lacks is asked for, once, while its
/// server is ready; while its server does not run, the comments show as they are (FILES-120).
pub(in crate::core) fn follow(app: &mut App, cmds: &mut Commands) {
    let seen = seen(app);
    code_msg(app, cmds, seen);
}

/// The answer of the server: the lines of the comments of the text that it was asked for go to
/// the document, which takes them only for that text (FILES-119). An error of the server, as while
/// it reads the code, shows nothing: the comments stay as they are, and the text is asked again
/// once (FILES-120).
pub(in crate::core) fn answered(
    app: &mut App,
    cmds: &mut Commands,
    lines: Option<Vec<Range<usize>>>,
) {
    let held = app
        .docs
        .held_version()
        .map(|(p, version)| (p.to_path_buf(), version));
    code_msg(app, cmds, Msg::tokens(lines, held));
}

/// The lines of the comments of the text `path` at `version` go to the document; with no version,
/// its comments show as they are (FILES-119, FILES-120).
pub(in crate::core) fn give(
    app: &mut App,
    cmds: &mut Commands,
    (path, version): (PathBuf, Option<u64>),
    lines: Vec<Range<usize>>,
) {
    let comments = Comments {
        path,
        version,
        lines,
        rows: window(app),
    };
    let msg = editor::Msg::Comments(Box::new(comments));
    files_apply::docs_msg(app, cmds, docs::Msg::Editor(msg));
}

/// The char of the name of a link to a name under the char `col` of the line `line`, `text`, in a
/// rendered comment of a file whose server runs (FILES-122).
pub(in crate::core) fn name_link(app: &App, line: usize, text: &str, col: usize) -> Option<usize> {
    let path = app.docs.read_document_path()?;
    let shown = app.docs.read_shows_comment(line) && app.codenav.serves(path);
    link_ref::name_at(text, col).filter(|_| shown)
}

/// The source text of the selection from `a` to `b` of read mode, a row and a char each, both
/// ends in it, when one of its lines is a line of a rendered comment: a line of a comment whole,
/// with its marks, so that a paste into code stays valid, and a line of code from or to the end of
/// the selection (FILES-123). With `a` at `b`, the line under the cursor.
pub(in crate::core) fn source_of(
    app: &App,
    a: (usize, usize),
    b: (usize, usize),
) -> Option<String> {
    // With no document of the read view, no line shows as a comment: none.
    let note = info::note_facts(app)?;
    let (src, key) = (ui::doc_lines(app, &note), fit::shown_key(app, Pass::Front));
    if app.docs.read_line_count(key) != src.len() {
        return None;
    }
    let to_source = |p| app.docs.read_to_source(key, &src, p);
    let comment = |l: usize| app.docs.read_shows_comment(l);
    let ((l1, c1), (l2, c2)) = (to_source(a.min(b)), to_source(a.max(b)));
    if !(l1..=l2).any(comment) {
        return None;
    }
    let from = if comment(l1) { 0 } else { c1 };
    let to = if comment(l2) { usize::MAX } else { c2 + 1 };
    let part = |l: usize| {
        let (start, end) = (
            if l == l1 { from } else { 0 },
            if l == l2 { to } else { usize::MAX },
        );
        src.get(l).map_or(String::new(), |line| {
            line.chars()
                .skip(start)
                .take(end.saturating_sub(start))
                .collect()
        })
    };
    Some((l1..=l2).map(part).collect::<Vec<_>>().join("\n"))
}

/// The cells of a mouse selection: the comments need its place on the screen, not its type.
#[derive(Clone, Copy, Debug)]
pub(in crate::core) struct ScreenCells {
    /// The selection is in the note.
    pub note: bool,
    /// The first cell of its region.
    pub origin: (u16, u16),
    pub anchor: (u16, u16),
    pub head: (u16, u16),
}

/// The source text of a mouse selection in read mode, as `source_of` (FILES-123).
pub(in crate::core) fn screen_source(app: &App, cells: ScreenCells) -> Option<String> {
    let ScreenCells {
        note,
        origin,
        anchor,
        head,
    } = cells;
    let reads = note && info::reads(app, Pass::Front);
    let key = fit::shown_key(app, Pass::Front);
    let at = |(x, y): (u16, u16)| {
        let row = app.docs.read_scroll() + usize::from(y.saturating_sub(origin.1));
        (
            row,
            select::col_at(
                app.docs.read_row_text(key, row).unwrap_or(""),
                usize::from(x.saturating_sub(origin.0)),
            ),
        )
    };
    let (a, b) = (at(anchor), at(head));
    source_of(app, a.min(b), a.max(b)).filter(|_| reads)
}

/// The rows of read mode that must be current: the screen, the margin after it, and a screen
/// above it (DOC-10).
fn window(app: &App) -> Range<usize> {
    let lay = ui::layout(app, Pass::Front);
    let area = lay.note_area().unwrap_or_else(|| lay.main());
    let height = usize::from(ui::read_area(app, area).1.height);
    let scroll = app.docs.read_scroll();
    scroll.saturating_sub(height)..scroll + height + fit::margin(height)
}

#[cfg(test)]
#[path = "code_comments_tests.rs"]
mod tests;
