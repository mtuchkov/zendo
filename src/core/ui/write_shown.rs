//! The rows of write mode: the head of the note as in read mode, then the text. The note pane takes
//! the rows of the window from the blocks of the model, also of a code file (DOC-8, DOC-10,
//! BUDGET-1); the float, and a model that does not hold the text of the editor yet, render the
//! whole text.
use super::write_window::{Window, WindowOf, window};
use super::*;
use crate::core::app::write_rows::{self, RowSpan};

/// Write mode of the document of the editor at a width: its rows, and the spans of the source
/// that they show. The rows of the text can be a window of the view only.
pub struct WriteRows {
    /// The rows of the head.
    pub head: Vec<Line<'static>>,
    /// The row of the view of the first row of `body`, the rows of the text that it has, and the
    /// rows of the view in all.
    pub first: usize,
    pub body: Vec<Line<'static>>,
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

    /// The row `i` of the view: of the head or of the text; empty outside the rows that it has.
    pub fn row(&self, i: usize) -> Line<'static> {
        if let Some(line) = self.head.get(i) {
            return line.clone();
        }
        i.checked_sub(self.first).and_then(|k| self.body.get(k)).cloned().unwrap_or_default()
    }

    /// The row of the view of the source line `line`, none outside the rows that it has.
    pub fn line_row(&self, line: usize) -> Option<usize> {
        line.checked_sub(self.line0).and_then(|k| self.line_rows.get(k)).copied()
    }
}

/// The rows of write mode in the column `col`. The result is in the cache of the view under the
/// editor (the app, and the note pane or the float by its number) and the version of its text, the
/// path, the head, the row of its cursor, whose source shows, and the word limit (VIEW-6); the
/// window of the note pane also under its scroll and the blocks of the model. A found result reads
/// no line of the text. The versions of the note pane go on from editor to editor
/// (`Editor::after`), so a version names one text of the pane; each float starts its own versions
/// under its own number.
pub(super) fn write_shown(app: &App, pass: Pass, t: &Theme, col: Rect, word_limit: usize) -> std::rc::Rc<WriteRows> {
    let (w, editor) = (col.width as usize, app.docs.writer().seen(pass).editor());
    let lang = app.docs.writer().seen(pass).file().filter(|p| code::is_code(p)).map(code::lang_of);
    let (head, title) = write_head(app, pass, t, w);
    let model = app.docs.writer().seen(pass).document().filter(|d| app.docs.writer().seen(pass).float().is_none() && d.key() == write_key(app, pass, w));
    let (scroll, height) = (app.docs.writer().seen(pass).view().scroll(), usize::from(col.height));
    let blocks = model.map(|d| (d.key(), d.generation(), d.kept().block_count(), d.kept().stale(), scroll, height));
    let key = memo::stamp((crate::core::app::info::identity(app), app.docs.writer().seen(pass).float_number(), app.docs.writer().seen(pass).path(), editor.version(), &head, title, editor.row, &lang, w, t, word_limit, blocks));
    memo::memo_weighed("write-rows", key, || {
        let of = model.map(|d| WindowOf { kept: d.kept(), cursor: editor.row, title, head: head.len(), scroll, height, width: w, word_limit });
        let float = usize::from(app.docs.writer().seen(pass).float().is_some());
        let shown = of.and_then(|of| {
            BLOCKS.with_borrow_mut(|stores| {
                stores[0].start();
                let found = window(&of, &mut stores[0], t);
                stores[0].trim();
                found
            })
        });
        let shown = shown.unwrap_or_else(|| whole(app, pass, t, (w, float), word_limit, (head.len(), title), lang.as_deref()));
        let n = shown.line_rows.len().min(editor.lines.len().saturating_sub(shown.line0));
        LINES_READ.set(LINES_READ.get() + n);
        let lines = &editor.lines[shown.line0..shown.line0 + n];
        let weight = lines.iter().map(|line| line.len() + 1).sum::<usize>() + shown.body.len();
        let spans = spans_of(lines, &shown, title, editor.row, w);
        let Window { first, body, total, line0, line_rows, words: word_count, over_limit, .. } = shown;
        (WriteRows { head, first, body, total, line0, line_rows, title, spans, word_count, over_limit, cursor: Default::default() }, weight)
    })
}

/// The rows of the whole text of the editor: a code file highlighted, else block by block from the
/// store of the note pane or of the float, `store` (DOC-7).
fn whole(app: &App, pass: Pass, t: &Theme, (w, store): (usize, usize), word_limit: usize, (head, title): (usize, Option<usize>), lang: Option<&str>) -> Window {
    let editor = app.docs.writer().seen(pass).editor();
    let r = match lang {
        Some(lang) => code::render(&editor.lines, lang, w, t),
        None => {
            let src: Vec<(String, Mark)> = editor.lines.iter().map(|l| (l.clone(), Mark::None)).collect();
            // Block by block from the cache: a move to another line renders two blocks (DOC-7).
            let raw = (title != Some(editor.row)).then_some(editor.row);
            BLOCKS.with_borrow_mut(|stores| stores[store].render(&src, raw, w, t))
        }
    };
    let starts = r.starts.iter().enumerate().filter_map(|(k, start)| start.map(|(l, c)| (k, l, c)));
    let indent = |k: usize| r.lines[k].spans.iter().flat_map(|s| s.content.chars()).take_while(|c| *c == ' ').count();
    let starts = starts.map(|(k, l, c)| (head + k, (l, c), if c > 0 && lang.is_none() { indent(k) } else { 0 })).collect();
    let line_rows = (0..editor.lines.len()).map(|l| head + r.rows.get(l).copied().unwrap_or(0)).collect();
    let (words, over_limit) = (r.words.iter().sum(), over_limit(&r.words, word_limit).map(|row| row + head));
    Window { first: head, total: head + r.lines.len(), body: r.lines, line0: 0, line_rows, starts, words, over_limit }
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
