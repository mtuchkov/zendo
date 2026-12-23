//! The read view as data: where it is on the screen, the key of its rows in the model, and its
//! words. The editor draws the rows (`Docs::draw`).
use super::{
    App, Facts, Line, Pass, Rect, code_column, column, memo, note_head, shows_code, title_rows,
};
use crate::core::app::query;
use crate::core::app::{DEFAULT_WORDS, info};
use std::borrow::Cow;

/// Where the read view of the open document is in `area`, and what it shows: the same for
/// `update`, which keeps the cursor in it, and for the draw (LAYOUT-2).
pub struct ReadPlan {
    /// The line numbers of a code file.
    pub gut: Rect,
    /// The text column.
    pub col: Rect,
    pub code: bool,
    pub word_limit: usize,
    pub word_count: usize,
    /// The row of the word after the limit.
    pub over_limit: Option<usize>,
}

/// The line numbers and the text column of the read view in `area`, and whether it shows code.
pub fn read_area(app: &App, area: Rect) -> (Rect, Rect, bool) {
    let note = info::note_facts(app);
    let code = note.as_ref().is_some_and(|n| shows_code(n.path));
    let (gut, col) = match note {
        Some(n) if code => code_column(area, info::code_width(app), n.lines),
        _ => (Rect::default(), column(area, info::column_width(app))),
    };
    (gut, col, code)
}

/// The source lines and the version of the text of `note` that the note pane holds (DOC-1): read
/// mode shows them. While the user peeks at another version, the note is that version, and no
/// editor holds it (FILES-45, FILES-47).
pub fn held_lines<'a>(app: &'a App, _pass: Pass, note: &Facts<'_>) -> Option<(&'a [String], u64)> {
    if query::docs(app).library_view().peek.is_some() {
        return None;
    }
    query::docs(app).held_lines(note.path)
}

/// The lines of `note` that read mode shows: the text that the note pane holds, else the text of
/// the library. Every map of rows to source lines takes these lines (DOC-1).
pub fn doc_lines<'a>(app: &'a App, pass: Pass, note: &Facts<'_>) -> Cow<'a, [String]> {
    match held_lines(app, pass, note) {
        Some((lines, _)) => Cow::Borrowed(lines),
        None => Cow::Owned(note.body.lines().map(str::to_string).collect()),
    }
}

/// The head rows of `note` at `width` as text, and the key of the rows of its read view: the
/// document, the text that read mode shows, its head and the width. The style of the theme is not
/// in them (DOC-3). The key comes from the text itself, or from the editor that holds it: the cache
/// of the view is shared by the models of one thread, whose versions can be equal.
pub fn read_key(app: &App, pass: Pass, note: &Facts<'_>, width: usize) -> (u64, Vec<String>) {
    let t = info::theme(app);
    let head = note_head(app, pass, note, width, t, title_rows(note.title, width, t));
    read_key_of(app, pass, note, width, &head)
}

/// The key of the rows of the read view of `note` at `width` under the rows `head`, and those rows
/// as text.
pub fn read_key_of(
    app: &App,
    pass: Pass,
    note: &Facts<'_>,
    width: usize,
    head: &[Line<'static>],
) -> (u64, Vec<String>) {
    let text: Vec<String> = head
        .iter()
        .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
        .collect();
    (
        memo::stamp((&text, note.path, read_body(app, pass, note), width)),
        text,
    )
}

/// The stamp of the text of `note` that read mode shows: the text of the library, or of the editor
/// that holds it. A held text with no hash of its lines, which an edit leaves, is stamped by its
/// editor: the identity of the app, the editor and its version name one text, with no line read
/// (BUDGET-1).
pub fn read_body(app: &App, pass: Pass, note: &Facts<'_>) -> u64 {
    let version = |v: u64| memo::stamp((info::identity(app), note.path, v));
    held_lines(app, pass, note).map_or_else(
        || memo::text_stamp(note),
        |(_, v)| query::docs(app).held_hash().unwrap_or_else(|| version(v)),
    )
}

/// The key of the rows of the read view of the open document in `area`: none while no document
/// shows.
pub fn read_key_in(app: &App, pass: Pass, area: Rect) -> Option<u64> {
    let note = info::note_facts(app)?;
    let width = usize::from(read_area(app, area).1.width);
    Some(read_key(app, pass, &note, width).0)
}

/// Where the read view of the open document is in `area`, and its words from the blocks of the
/// model: none before the model has the rows of its key (DOC-10).
pub fn read_plan(app: &App, pass: Pass, area: Rect) -> ReadPlan {
    let note = info::note_facts(app);
    let (gut, col, code) = read_area(app, area);
    let word_limit = note
        .as_ref()
        .map_or(DEFAULT_WORDS, |n| info::word_limit_for(app, n.path));
    let (word_count, over_limit) = note.map_or((0, None), |n| {
        let (key, head) = read_key(app, pass, &n, usize::from(col.width));
        query::docs(app).read_words(key, head.len(), word_limit)
    });
    ReadPlan {
        gut,
        col,
        code,
        word_limit,
        word_count,
        over_limit,
    }
}

#[cfg(test)]
#[path = "read_plan_tests.rs"]
pub(crate) mod tests;
