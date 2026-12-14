//! The read view as data: its rows from the blocks of the model, and where they are on the screen.
use super::{
    App, Note, Pass, ReadOf, ReadShown, Rect, code_column, column, memo, note_head, shows_code,
    title_rows, window,
};

/// Where the read view of the open document is in `area`, and what it shows: the same for
/// `update`, which keeps the cursor in it, and for the draw (LAYOUT-2).
pub struct ReadPlan {
    /// The line numbers of a code file.
    pub gut: Rect,
    /// The text column.
    pub col: Rect,
    pub code: bool,
    /// The rows of the window: the screen and a screen above and below it. None: the document has
    /// no version to show.
    pub shown: Option<std::rc::Rc<ReadShown>>,
    pub word_limit: usize,
    pub word_count: usize,
    /// The row of the word after the limit.
    pub over_limit: Option<usize>,
}

/// The line numbers and the text column of the read view in `area`, and whether it shows code.
pub fn read_area(app: &App, area: Rect) -> (Rect, Rect, bool) {
    let note = crate::core::app::info::note(app);
    let code = note.is_some_and(|n| shows_code(&n.path));
    let (gut, col) = match note {
        Some(n) if code => code_column(
            area,
            crate::core::app::info::code_width(app),
            n.line_count(),
        ),
        _ => (
            Rect::default(),
            column(area, crate::core::app::info::column_width(app)),
        ),
    };
    (gut, col, code)
}

/// The editor of the note pane when it holds `note` (DOC-1): read mode shows its text. While the
/// user peeks at another version, the note is that version, and no editor holds it (FILES-45,
/// FILES-47).
pub fn held_editor<'a>(
    app: &'a App,
    pass: Pass,
    note: &Note,
) -> Option<&'a crate::text::editor::Editor> {
    if app.docs.library_view().peek.is_some() {
        return None;
    }
    app.docs
        .writer()
        .seen(pass)
        .held()
        .filter(|(path, _)| *path == note.path)
        .map(|(_, editor)| editor)
}

/// The lines of `note` that read mode shows: the text that the note pane holds, else the text of
/// the library. Every map of rows to source lines takes these lines (DOC-1).
pub fn doc_lines<'a>(app: &'a App, pass: Pass, note: &Note) -> std::borrow::Cow<'a, [String]> {
    match held_editor(app, pass, note) {
        Some(editor) => std::borrow::Cow::Borrowed(&editor.lines),
        None => std::borrow::Cow::Owned(note.body().lines().map(str::to_string).collect()),
    }
}

/// The head rows of `note` at `width` as text, and the key of the rows of its read view: the
/// document, the text that read mode shows, its head and the width. The style of the theme is not
/// in them (DOC-3). The key comes from the text itself, or from the editor that holds it: the cache
/// of the view is shared by the models of one thread, whose versions can be equal.
pub fn read_key(app: &App, pass: Pass, note: &Note, width: usize) -> (u64, Vec<String>) {
    let t = crate::core::app::info::theme(app);
    let head = note_head(app, pass, note, width, t, title_rows(&note.title, width, t));
    let text: Vec<String> = head
        .iter()
        .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
        .collect();
    (
        memo::stamp((&text, &note.path, read_body(app, pass, note), width)),
        text,
    )
}

/// The stamp of the text of `note` that read mode shows: the text of the library, or of the editor
/// that holds it. A held text with no hash of its lines, which an edit leaves, is stamped by its
/// editor: the identity of the app, the editor and its version name one text, with no line read
/// (BUDGET-1).
pub fn read_body(app: &App, pass: Pass, note: &Note) -> u64 {
    let seen = app.docs.writer().seen(pass);
    let version = |editor: &crate::text::editor::Editor| {
        memo::stamp((
            crate::core::app::info::identity(app),
            &note.path,
            editor.version(),
        ))
    };
    held_editor(app, pass, note).map_or_else(
        || memo::text_stamp(note),
        |editor| seen.held_hash().unwrap_or_else(|| version(editor)),
    )
}

/// The rows of the read view of the open document in `area`: the ones of the model when they are
/// of this text, head and width (DOC-2); none before the model has them, which no view renders.
pub fn read_geometry(
    app: &App,
    pass: Pass,
    area: Rect,
) -> Option<std::rc::Rc<crate::core::editor::Geometry>> {
    let note = crate::core::app::info::note(app)?;
    let width = usize::from(read_area(app, area).1.width);
    let (key, _) = read_key(app, pass, note, width);
    app.docs
        .writer()
        .seen(pass)
        .document()
        .filter(|d| d.key() == key)
        .map(|d| std::rc::Rc::clone(d.geometry()))
}

pub fn read_plan(app: &App, pass: Pass, area: Rect) -> ReadPlan {
    read_plan_lit(app, pass, area, crate::text::decor::Decor::none())
}

/// The read plan with the highlight of code from the cache of the view `decor` (DOC-3).
pub(crate) fn read_plan_lit(
    app: &App,
    pass: Pass,
    area: Rect,
    decor: &crate::text::decor::Decor,
) -> ReadPlan {
    let note = crate::core::app::info::note(app);
    let (gut, col, code) = read_area(app, area);
    let word_limit = note.map_or(crate::core::app::DEFAULT_WORDS, |n| {
        crate::core::app::info::word_limit_for(app, &n.path)
    });
    let shown = note.map(|n| read_shown(app, pass, n, (col, word_limit), decor));
    let (word_count, over_limit) = shown
        .as_ref()
        .map_or((0, None), |shown| (shown.words, shown.over_limit));
    ReadPlan {
        gut,
        col,
        code,
        shown,
        word_limit,
        word_count,
        over_limit,
    }
}

/// The window of read mode of `note` in the column `col`: the rows of the window from the blocks of
/// the model, colored for the theme, and no block rendered (DOC-10, MODEL-7, BUDGET-1). Before the
/// model has the rows of this text, head and width, a draw that comes before the first fit, the
/// view shows a placeholder: an empty pane (VIEW-7).
fn read_shown(
    app: &App,
    pass: Pass,
    note: &Note,
    (col, word_limit): (Rect, usize),
    decor: &crate::text::decor::Decor,
) -> std::rc::Rc<ReadShown> {
    let t = crate::core::app::info::theme(app);
    let width = usize::from(col.width);
    let (key, _) = read_key(app, pass, note, width);
    let (scroll, height) = (
        app.docs.writer().seen(pass).view().scroll(),
        usize::from(col.height),
    );
    let Some(d) = app
        .docs
        .writer()
        .seen(pass)
        .document()
        .filter(|d| d.key() == key)
    else {
        return std::rc::Rc::default();
    };
    let head = note_head(app, pass, note, width, t, title_rows(&note.title, width, t));
    std::rc::Rc::new(window(
        &ReadOf {
            kept: d.kept(),
            head: &head,
            scroll,
            height,
            word_limit,
            decor,
        },
        t,
    ))
}

#[cfg(test)]
#[path = "read_plan_tests.rs"]
mod tests;
