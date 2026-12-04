//! The rows of write mode: the head of the note as in read mode, then the text. The note pane and
//! the float take the rows of the window from the blocks of the model, also of a code file (DOC-8,
//! DOC-10, BUDGET-1); a model that does not hold the text of the editor yet, before the first fit,
//! takes the blocks of the whole text from the cache of the view.
use super::write_window::{Window, WindowOf, window};
use super::*;
use crate::text::markdown::{Kept, Live};
use crate::core::app::write_rows::{self, RowSpan};

/// Write mode of the document of the editor at a width: its rows, and the spans of the source
/// that they show. The rows of the text can be a window of the view only.
pub struct WriteRows {
    /// The rows of the head.
    pub head: Vec<Line<'static>>,
    /// The row of the view of the first row of `body`, the rows of the text that it has, and the
    /// rows of the view in all.
    pub first: usize,
    pub body: Vec<crate::text::ink::Row>,
    pub total: usize,
    /// The first source line of `body`, and the row of the view of each source line from it.
    pub line0: usize,
    pub line_rows: Vec<usize>,
    /// The source line of the title, which is in the head.
    pub title: Option<usize>,
    pub spans: Vec<RowSpan>,
    /// The words of the text, and the row of the word after the limit that the rows are of.
    pub word_count: usize,
    pub over_limit: Option<usize>,
    /// The last place of the cursor that was asked for, and its span.
    cursor: std::cell::Cell<Option<((usize, usize), usize)>>,
    /// The theme that the draw colors the rows of the text in (MODEL-7).
    theme: Theme,
}

impl WriteRows {
    /// The span of the cursor at `at`: the place of the last ask is kept, so the asks of one key
    /// look it up once.
    pub(super) fn cursor_span(&self, at: (usize, usize)) -> usize {
        if let Some((_, k)) = self.cursor.get().filter(|(was, _)| *was == at) {
            return k;
        }
        let k = write_rows::cursor_span(&self.spans, at).unwrap_or(0);
        self.cursor.set(Some((at, k)));
        k
    }

    /// The row `i` of the view: of the head or of the text, colored by the theme; empty outside
    /// the rows that it has.
    pub fn row(&self, i: usize) -> Line<'static> {
        if let Some(line) = self.head.get(i) {
            return line.clone();
        }
        i.checked_sub(self.first).and_then(|k| self.body.get(k)).map(|row| row.line(&self.theme)).unwrap_or_default()
    }

    /// The row of the view of the source line `line`, none outside the rows that it has.
    pub fn line_row(&self, line: usize) -> Option<usize> {
        line.checked_sub(self.line0).and_then(|k| self.line_rows.get(k)).copied()
    }
}

/// The rows of write mode in the column `col`: the window of the blocks of the model of the editor,
/// the note pane or the float, with the live block of the cursor line, colored by the theme; the
/// view renders no block (MODEL-7, VIEW-4). Only the lines of the window are read.
pub(super) fn write_shown(app: &App, pass: Pass, (t, decor): (&Theme, &crate::text::decor::Decor), col: Rect, word_limit: usize) -> std::rc::Rc<WriteRows> {
    let (w, editor) = (col.width as usize, app.docs.writer().seen(pass).editor());
    let (head, title) = write_head(app, pass, t, w);
    let at = super::live_at(app, pass);
    let model = app.docs.writer().seen(pass).written_document().filter(|d| d.key() == write_key(app, pass, w));
    let (scroll, height) = (app.docs.writer().seen(pass).view().scroll(), usize::from(col.height));
    let fallback;
    let found = match model.and_then(|d| Some((d.kept(), d.live().filter(|l| (l.cursor, l.raw) == at)?))) {
        Some(found) => Some(found),
        None => {
            fallback = around(app, pass, (w, height), at);
            fallback.as_ref().as_ref().map(|(kept, live)| (kept, live))
        }
    };
    let shown = found.and_then(|(kept, live)| window(&WindowOf { kept, live, head: head.len(), scroll, height, word_limit, decor }));
    let shown = shown.unwrap_or_else(|| Window { first: head.len(), total: head.len(), ..Window::default() });
    let n = shown.line_rows.len().min(editor.lines.len().saturating_sub(shown.line0));
    let lines = &editor.lines[shown.line0..shown.line0 + n];
    let spans = spans_of(lines, &shown, title, editor.row, w);
    let Window { first, body, total, line0, line_rows, words: word_count, over_limit, .. } = shown;
    std::rc::Rc::new(WriteRows { head, first, body, total, line0, line_rows, title, spans, word_count, over_limit, cursor: Default::default(), theme: *t })
}

/// The blocks of the text of the editor at the width `w`, with the live block of the cursor line
/// `at`: a model that does not hold the text of the editor with that cursor line yet, before its
/// fit. As an open, only the blocks of a screen of `height` rows above the cursor line and two
/// below it render (DOC-9, DOC-10); the others show their source. The result is in the cache of the
/// view under the editor and its version, the cursor line and the width, with no theme, weighed by
/// its source and the rows that render (VIEW-6).
fn around(app: &App, pass: Pass, (w, height): (usize, usize), at: (usize, bool)) -> std::rc::Rc<Option<(Kept, Live)>> {
    let seen = app.docs.writer().seen(pass);
    let (editor, lang) = (seen.editor(), seen.file().filter(|p| code::is_code(p)).map(code::lang_of));
    let key = memo::stamp((crate::core::app::info::identity(app), seen.float_number(), seen.path(), editor.version(), at, &lang, (w, height)));
    memo::memo_weighed("write-whole", key, || {
        let mut kept = lang.as_deref().map_or_else(|| Kept::new(true), Kept::code).named(seen.path().map_or(std::path::Path::new(""), |p| p.as_path()));
        let src: Vec<(String, markdown::Mark)> = editor.lines.iter().map(|l| (l.clone(), markdown::Mark::None)).collect();
        kept.open(&src, w, at.0, (height, 2 * height));
        let weight = src.iter().map(|(l, _)| l.len() + 1).sum::<usize>() + 4 * height.max(1) * std::mem::size_of::<crate::text::ink::Row>();
        (kept.live(at.0, at.1).map(|live| (kept, live)), weight)
    })
}

/// The rows on the screen as spans of the source `lines`, which start at the first line of the
/// rows `shown`: the title rows in the head, when the title is in the rows, then the rows of the
/// text where they start.
pub(super) fn spans_of(lines: &[String], shown: &Window, title: Option<usize>, cursor: usize, w: usize) -> Vec<RowSpan> {
    let line0 = shown.line0;
    let title = title.filter(|i| (line0..line0 + lines.len()).contains(i));
    let mut starts: Vec<(usize, (usize, usize), usize)> = match title {
        Some(i) if i == cursor => crate::text::editor::wrap_line(&lines[i - line0], w).into_iter().enumerate().map(|(k, (a, _))| (k, (i, a), 0)).collect(),
        Some(i) => vec![(0, (i, 0), 0)],
        None => Vec::new(),
    };
    starts.extend(shown.starts.iter().copied());
    let mut line_rows = shown.line_rows[..lines.len()].to_vec();
    if let Some(i) = title {
        line_rows[i - line0] = 0;
    }
    write_rows::spans(lines, line0, &starts, &line_rows)
}

/// The head of write mode, and the source line of the title, which is in the head: as source
/// while the cursor is on it. A code file has the head with its name.
fn write_head(app: &App, pass: Pass, t: &Theme, w: usize) -> (Vec<Line<'static>>, Option<usize>) {
    let lines = &app.docs.writer().seen(pass).editor().lines;
    if let Some(p) = app.docs.writer().seen(pass).file().filter(|p| code::is_code(p)) {
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let head = match crate::core::app::info::note(app).filter(|n| n.path == p) {
            Some(n) => note_head(app, pass, n, w, t, title_rows(&n.title, w, t)),
            None => title_rows(&name, w, t),
        };
        return (head, None);
    }
    let title = title_line(lines);
    let on_title = title.is_some_and(|i| i == app.docs.writer().seen(pass).editor().row);
    let title_rows = match title {
        Some(i) if on_title => markdown::raw_rows(&lines[i], w, t),
        // The float with an empty title: `new note` in its place (FLOAT-22).
        Some(i) if app.docs.writer().seen(pass).float().is_some() && lines[i].trim_start_matches('#').trim().is_empty() => vec![Line::styled("new note", Style::new().fg(t.dim))],
        Some(i) => title_rows(lines[i].trim_start_matches('#').trim(), w, t),
        None if app.docs.writer().seen(pass).float().is_some() => vec![Line::styled("new note", Style::new().fg(t.dim))],
        None => Vec::new(),
    };
    // The float has its own head: the title, and the time when it opened (FLOAT-7).
    let note = crate::core::app::info::note(app).filter(|n| app.docs.writer().seen(pass).float().is_none() && app.docs.writer().seen(pass).path() == Some(&n.path));
    let mut out = match note {
        Some(n) => note_head(app, pass, n, w, t, title_rows),
        None => title_rows,
    };
    out.extend(float_date(app, pass, t));
    (out, title)
}

/// The source line of the title: the first line with text after the front matter, when it is `# `.
pub(super) fn title_line(lines: &[String]) -> Option<usize> {
    let front = lines.first().is_some_and(|l| l.trim() == "---");
    let after = if front { lines.iter().skip(1).position(|l| l.trim() == "---").map_or(0, |k| k + 2) } else { 0 };
    let i = (after..lines.len()).find(|k| !lines[*k].trim().is_empty())?;
    lines[i].starts_with("# ").then_some(i)
}
