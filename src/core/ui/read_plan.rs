//! The read view as data: its rows from the cache of the view, and where they are on the screen.
use super::*;

/// The read view of a note at a width: its rows, and what the keys and the mouse need of them.
#[derive(Default)]
pub struct ReadRows {
    /// What the rows are of, but the theme: the key of their geometry (DOC-2).
    pub key: u64,
    pub lines: Vec<Line<'static>>,
    /// The rows as plain text.
    pub text: Vec<String>,
    /// The row of each source line.
    pub rows: Vec<usize>,
    /// The words of prose of each row.
    pub words: Vec<usize>,
}

/// The rows of the read view of `note` at `width`. The head is small and follows the state of
/// zendo (the recap, the review); the text is the heavy part. The result is in the cache of
/// the view under the hash of both, so `update` and the view render it one time (VIEW-6).
pub(crate) fn read_rows(app: &App, note: &Note, width: usize, t: &Theme) -> std::rc::Rc<ReadRows> {
    let head = note_head(app, note, width, t, title_rows(&note.title, width, t));
    let lang = code::is_code(&note.path).then(|| code::lang_of(&note.path));
    let key = memo::stamp((&head, &note.body, &lang, width, t));
    let head_text: Vec<String> = head.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect();
    let geometry = memo::stamp((&head_text, &note.body, &lang, width));
    memo::memo("read-rows", key, note.body.len(), || {
        let first = head.len();
        let body = match &lang {
            Some(lang) => code::render(&note.body.lines().map(str::to_string).collect::<Vec<_>>(), lang, width, t),
            None => markdown::render(&markdown::plain(&note.body), width, t, true),
        };
        let (lines, rows, words) = with_head(head, first, body);
        let text = lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect();
        ReadRows { key: geometry, lines, text, rows, words }
    })
}

impl ReadRows {
    /// The rows without their styles: what the model keeps (DOC-2, DOC-3).
    pub fn geometry(&self) -> crate::core::editor::Geometry {
        crate::core::editor::Geometry { key: self.key, text: self.text.clone(), rows: self.rows.clone(), words: self.words.clone() }
    }
}

pub(crate) fn read_lines(app: &App, note: &Note, width: usize, t: &Theme) -> (Vec<Line<'static>>, Vec<usize>, Vec<usize>) {
    let shown = read_rows(app, note, width, t);
    (shown.lines.clone(), shown.rows.clone(), shown.words.clone())
}

/// Where the read view of the open document is in `area`, and what it shows: the same for
/// `update`, which keeps the cursor in it, and for the draw (LAYOUT-2).
pub struct ReadPlan {
    /// The line numbers of a code file.
    pub gut: Rect,
    /// The text column.
    pub col: Rect,
    pub code: bool,
    /// None: the document has no version to show.
    pub shown: Option<std::rc::Rc<ReadRows>>,
    pub word_limit: usize,
    pub word_count: usize,
    /// The row of the word after the limit.
    pub over_limit: Option<usize>,
}

pub fn read_plan(app: &App, area: Rect) -> ReadPlan {
    let note = crate::core::app::info::note(app);
    let code = note.is_some_and(|n| shows_code(&n.path));
    let (gut, col) = match note {
        Some(n) if code => code_column(area, crate::core::app::info::code_width(app), n.body.lines().count()),
        _ => (Rect::default(), column(area, crate::core::app::info::column_width(app))),
    };
    let shown = note.map(|n| read_rows(app, n, col.width as usize, crate::core::app::info::theme(app)));
    let word_limit = note.map_or(crate::core::app::DEFAULT_WORDS, |n| crate::core::app::info::word_limit_for(app, &n.path));
    let word_count = shown.as_ref().map_or(0, |shown| shown.words.iter().sum());
    let over_limit = shown.as_ref().and_then(|shown| over_limit(&shown.words, word_limit));
    ReadPlan { gut, col, code, shown, word_limit, word_count, over_limit }
}
