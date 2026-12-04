//! The read view as data: its rows from the cache of the view, and where they are on the screen.
use super::*;

/// The read view of a note at a width: its rows, and what the keys and the mouse need of them.
#[derive(Default)]
pub struct ReadRows {
    pub lines: Vec<Line<'static>>,
    /// The rows as plain text.
    pub text: Vec<String>,
    /// The row of each source line.
    pub rows: Vec<usize>,
    /// The words of prose of each row.
    pub words: Vec<usize>,
    /// Whether each row is code (NOTE-28).
    pub code: Vec<bool>,
}

/// The rows of the read view of `note` at `width`. The head is small and follows the state of
/// zendo (the recap, the review); the text is the heavy part. The result is in the cache of
/// the view under the hash of both, so `update` and the view render it one time (VIEW-6).
pub(crate) fn read_rows(app: &App, pass: Pass, note: &Note, width: usize, t: &Theme) -> std::rc::Rc<ReadRows> {
    read_rows_of(app, pass, note, (width, read_key(app, pass, note, width).0), t)
}

/// `read_rows` with the key of the rows, `read_key`.
fn read_rows_of(app: &App, pass: Pass, note: &Note, (width, key): (usize, u64), t: &Theme) -> std::rc::Rc<ReadRows> {
    let lang = code::is_code(&note.path).then(|| code::lang_of(&note.path));
    let key = memo::stamp((key, &lang, t));
    memo::memo("read-rows", key, note.body().len(), || {
        let head = note_head(app, pass, note, width, t, title_rows(&note.title, width, t));
        let first = head.len();
        let lines = doc_lines(app, pass, note);
        let body = match &lang {
            Some(lang) => code::render(&lines, lang, width, t),
            None => markdown::render(&lines.iter().map(|l| (l.clone(), markdown::Mark::None)).collect::<Vec<_>>(), width, t, true),
        };
        let code = std::iter::repeat_n(false, first).chain(body.code.iter().copied()).collect();
        let (lines, rows, words) = with_head(head, first, body);
        let text = lines.iter().map(plain_of).collect();
        ReadRows { lines, text, rows, words, code }
    })
}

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
    /// The rows of the whole document, when the window is cut from them: a document whose rows
    /// the model does not hold.
    pub(crate) whole: Option<std::rc::Rc<ReadRows>>,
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
        Some(n) if code => code_column(area, crate::core::app::info::code_width(app), n.body().lines().count()),
        _ => (Rect::default(), column(area, crate::core::app::info::column_width(app))),
    };
    (gut, col, code)
}

/// The editor of the note pane when it holds `note` (DOC-1): read mode shows its text. While the
/// user peeks at another version, the note is that version, and no editor holds it (FILES-45,
/// FILES-47).
pub fn held_editor<'a>(app: &'a App, pass: Pass, note: &Note) -> Option<&'a crate::text::editor::Editor> {
    if app.docs.files().peek().on().is_some() {
        return None;
    }
    app.docs.writer().seen(pass).held().filter(|(path, _)| *path == note.path).map(|(_, editor)| editor)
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
/// in them (DOC-3). The key comes from the text itself: the cache of the view is shared by the
/// models of one thread, whose versions can be equal.
pub fn read_key(app: &App, pass: Pass, note: &Note, width: usize) -> (u64, Vec<String>) {
    let t = crate::core::app::info::theme(app);
    let head = note_head(app, pass, note, width, t, title_rows(&note.title, width, t));
    let text: Vec<String> = head.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect();
    let body = held_editor(app, pass, note).map_or_else(|| memo::stamp(note.text_hash()), |editor| app.docs.writer().seen(pass).held_hash().unwrap_or_else(|| memo::stamp_lines(&editor.lines)));
    (memo::stamp((&text, &note.path, body, width)), text)
}

/// The rows of the read view of the open document in `area`: the ones of the model when they are
/// of this text, head and width (DOC-2), or the ones of the cache of the view.
pub fn read_geometry(app: &App, pass: Pass, area: Rect) -> Option<std::rc::Rc<crate::core::editor::Geometry>> {
    let note = crate::core::app::info::note(app)?;
    let width = usize::from(read_area(app, area).1.width);
    let (key, head) = read_key(app, pass, note, width);
    if let Some(kept) = app.docs.writer().seen(pass).document().filter(|d| d.key() == key).map(|d| d.geometry()) {
        return Some(std::rc::Rc::clone(kept));
    }
    Some(memo::memo("read-geometry", key, note.body().len(), || {
        let shown = read_rows(app, pass, note, width, crate::core::app::info::theme(app));
        crate::core::editor::Geometry { key, text: shown.text.clone(), rows: shown.rows.clone(), words: shown.words.clone(), head: head.len(), starts: vec![None; shown.text.len()], code: shown.code.clone(), kept: None }
    }))
}

pub fn read_plan(app: &App, pass: Pass, area: Rect) -> ReadPlan {
    let note = crate::core::app::info::note(app);
    let (gut, col, code) = read_area(app, area);
    let word_limit = note.map_or(crate::core::app::DEFAULT_WORDS, |n| crate::core::app::info::word_limit_for(app, &n.path));
    let (shown, whole) = note.map(|n| read_shown(app, pass, n, col, word_limit)).unzip();
    let (word_count, over_limit) = shown.as_ref().map_or((0, None), |shown| (shown.words, shown.over_limit));
    ReadPlan { gut, col, code, shown, whole: whole.flatten(), word_limit, word_count, over_limit }
}

/// The window of read mode of `note` in the column `col`, and the rows of the whole note when the
/// window is cut from them. A note whose rows the model holds styles only the blocks of the window
/// (DOC-10, BUDGET-1); the result is in the cache of the view under the rows of the model, the
/// theme, the scroll, the height and the word limit (VIEW-6).
fn read_shown(app: &App, pass: Pass, note: &Note, col: Rect, word_limit: usize) -> (std::rc::Rc<ReadShown>, Option<std::rc::Rc<ReadRows>>) {
    let t = crate::core::app::info::theme(app);
    let width = usize::from(col.width);
    let (key, _) = read_key(app, pass, note, width);
    let (scroll, height) = (app.docs.writer().seen(pass).view().scroll(), usize::from(col.height));
    let weight = |shown: &ReadShown| shown.text.iter().map(|row| row.len() + 1).sum::<usize>();
    let model = app.docs.writer().seen(pass).document().filter(|d| d.key() == key);
    if let Some(d) = model {
        let kept = d.kept();
        let stamp = memo::stamp((key, d.generation(), d.renders(), kept.block_count(), kept.stale(), t, scroll, height, word_limit));
        let shown = memo::memo_weighed("read-window", stamp, || {
            let head = note_head(app, pass, note, width, t, title_rows(&note.title, width, t));
            let of = ReadOf { kept, head: &head, scroll, height, width, word_limit };
            let shown = super::write::BLOCKS.with_borrow_mut(|stores| {
                stores[0].start();
                let found = window(&of, &mut stores[0], t);
                stores[0].trim();
                found
            });
            let n = weight(&shown);
            (shown, n)
        });
        return (shown, None);
    }
    let whole = read_rows_of(app, pass, note, (width, key), t);
    let stamp = memo::stamp((key, &note.path, t, scroll, height, word_limit));
    let shown = memo::memo_weighed("read-cut", stamp, || {
        let shown = cut(&whole, scroll, height, word_limit);
        let n = weight(&shown);
        (shown, n)
    });
    (shown, Some(whole))
}

#[cfg(test)]
#[path = "read_plan_tests.rs"]
mod tests;
