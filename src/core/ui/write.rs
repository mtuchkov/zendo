//! Write mode: the note looks as in read mode; the line with the cursor shows its source.
use super::*;
use crate::core::app::write_rows::{self, RowSpan};

pub(crate) fn draw_write(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    let plan = write_plan(app, area);
    let (gut, col, code) = (plan.gut, plan.col, plan.code);
    let w = col.width as usize;
    fr.text_width = w;
    fr.regions.push((crate::text::select::Region::Note, col));
    let shown = std::rc::Rc::clone(&plan.shown);
    let (r, head, title, spans) = (&shown.r, shown.head, shown.title, &shown.spans);
    let (cur, vrow, vx) = (plan.cur, plan.vrow, plan.vx);
    // The cursor row shows the source of its own words: the rows around it keep their wrap. Code
    // shows its source on every row.
    let raw = spans.get(cur).filter(|s| s.row < r.lines.len() && !code).map(|s| (s.row, Line::styled(s.text(), Style::new().fg(t.fg))));
    let line_at = |i: usize| match &raw {
        Some((row, line)) if *row == i => line.clone(),
        _ => r.lines[i].clone(),
    };
    (fr.word_limit, fr.word_count, fr.over_limit) = (plan.word_limit, plan.word_count, plan.over_limit);
    let h = col.height as usize;
    // `update` moved the view to the cursor (LAYOUT-3).
    if let Some(row) = fr.over_limit {
        let y0 = col.y as i64 + row as i64 - app.docs.writer.view().scroll() as i64;
        draw_over_limit(f, app, fr, t, area, col, y0.max(col.y as i64) as u16);
    }
    let head_rows: Vec<String> = (0..head.min(HEAD_ROWS).min(r.lines.len())).map(|i| line_at(i).spans.iter().map(|s| s.content.as_ref()).collect()).collect();
    let lit = selected_rows(app, spans, cur);
    let rows: Vec<usize> = r.rows.iter().map(|x| x + head).collect();
    let rel = app.docs.writer.file().map(|p| crate::core::app::info::rel(app, p)).unwrap_or_default();
    let marks = confusing_rows(app, &rel, &rows, r.lines.len());
    let sel_bg = delta::mix(t.bg, t.acc2, 0.42);
    let view: Vec<Line> = (app.docs.writer.view().scroll()..r.lines.len())
        .take(h)
        .map(|i| (i, line_at(i)))
        .map(|(i, l)| match lit.iter().find(|(row, ..)| *row == i) {
            Some((_, a, b)) => paint(l, *a, *b, sel_bg),
            None if i == vrow => tint(l, cursor_line(t), w),
            None if marks.contains(&i) => tint(l, confusing(t), w),
            None => l,
        })
        .collect();
    // The markup of the cursor row can make it longer than the column: it shows on the margin.
    let wide = Rect { width: (area.x + area.width).saturating_sub(col.x).min(col.width + 12), ..col };
    f.render_widget(Paragraph::new(view), wide);
    // The button of the note on the line of its date, as in read mode (SPEC-1).
    if let Some(n) = crate::core::app::info::note(app).filter(|n| app.docs.writer.float().is_none() && app.docs.writer.path() == Some(&n.path)).cloned() {
        draw_spec_button(f, app, fr, t, col, &n, &head_rows);
    }
    // The button in the float, after the first save of a note (SPEC-6, SPEC-8).
    if let Some(date) = app.docs.writer.float().filter(|_| app.docs.writer.path().is_some_and(|p| crate::core::app::spec::is_note(app, p))).map(|fl| float_date_label(fl.opened)) {
        spec_button_on(f, app, fr, t, col, &date, &head_rows);
    }
    if code {
        draw_gutter(f, t, gut, &rows, app.docs.writer.view().scroll(), Some(vrow));
    }
    if let Some(say) = app.docs.writer.say().filter(|s| app.docs.writer.path() == Some(&s.path)) {
        let row = if say.line == app.docs.writer.editor().row { vrow } else if title == Some(say.line) { 0 } else { head + r.rows.get(say.line).copied().unwrap_or(0) };
        say_arrow(f, app, t, area, col, row);
    }
    // The float has the keys, also while the focus of the screen behind is on the chat.
    if app.docs.writer.float().is_some() || !(app.agent.view.shown() && app.focus == Focus::Claude) {
        f.set_cursor_position((col.x + vx.min(wide.width as usize) as u16, col.y + vrow.saturating_sub(app.docs.writer.view().scroll()) as u16));
    }
}

/// Write mode of the document of the editor at a width: its rows, and the spans of the source
/// that they show.
pub struct WriteRows {
    /// The render, with the head in its lines.
    pub r: markdown::Rendered,
    /// The rows of the head.
    pub head: usize,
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
    fn cursor_span(&self, at: (usize, usize)) -> usize {
        if let Some((_, k)) = self.cursor.get().filter(|(was, _)| *was == at) {
            return k;
        }
        let k = write_rows::cursor_span(&self.spans, at).unwrap_or(0);
        self.cursor.set(Some((at, k)));
        k
    }
}

/// Where write mode is in `area`, and what it shows: the same for `update`, which moves the view
/// to the cursor, and for the draw (LAYOUT-2).
pub struct WritePlan {
    pub gut: Rect,
    pub col: Rect,
    pub code: bool,
    pub shown: std::rc::Rc<WriteRows>,
    /// The span of the cursor, its row, and its column.
    pub cur: usize,
    pub vrow: usize,
    pub vx: usize,
    pub word_limit: usize,
    pub word_count: usize,
    pub over_limit: Option<usize>,
}

pub fn write_plan(app: &App, area: Rect) -> WritePlan {
    // The float has a background of its own, and its ink (FLOAT-16).
    let t = if app.docs.writer.float().is_some() { crate::core::app::info::theme(app).on_float() } else { *crate::core::app::info::theme(app) };
    let editor = app.docs.writer.editor();
    let code = app.docs.writer.file().is_some_and(code::is_code);
    let (gut, col) = if code { code_column(area, crate::core::app::info::code_width(app), editor.lines.len()) } else { (Rect::default(), column(area, crate::core::app::info::column_width(app))) };
    let word_limit = app.docs.writer.path().map_or(crate::core::app::DEFAULT_WORDS, |p| crate::core::app::info::word_limit_for(app, p));
    let shown = write_shown(app, &t, col.width as usize, word_limit);
    let at = (editor.row, editor.col);
    let cur = shown.cursor_span(at);
    let (vrow, vx) = shown.spans.get(cur).map_or((0, 0), |s| (s.row, s.x_of(at)));
    let (word_count, over_limit) = (shown.word_count, shown.over_limit);
    WritePlan { gut, col, code, cur, vrow, vx, word_limit, word_count, over_limit, shown }
}

thread_local! {
    /// The blocks of write mode of the note pane and of the float: each holds the blocks of its
    /// document as it shows now (DOC-7).
    static BLOCKS: std::cell::RefCell<[markdown::BlockStore; 2]> = Default::default();
}

/// The blocks that write mode rendered so far: a test counts the work of a message (DOC-7).
pub fn write_blocks_made() -> usize {
    BLOCKS.with_borrow(|stores| stores.iter().map(markdown::BlockStore::made).sum())
}

thread_local! {
    /// The lines of the editors that write mode read for its rows on this thread.
    static LINES_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The lines of the editors that write mode read for its rows: a test sees that rows found in the
/// cache of the view cost no work in the size of the note (BUDGET-1).
pub fn write_lines_read() -> usize {
    LINES_READ.get()
}

/// The rows of write mode at the width `w`: the head of the note as in read mode, then the text.
/// The result is in the cache of the view under the editor (the app, and the note pane or the
/// float by its number) and the version of its text, the path, the head, the row of its cursor,
/// whose source shows, and the word limit (VIEW-6): a found result reads no line of the text. The
/// versions of the note pane go on from editor to editor (`Editor::after`), so a version names
/// one text of the pane; each float starts its own versions under its own number.
fn write_shown(app: &App, t: &Theme, w: usize, word_limit: usize) -> std::rc::Rc<WriteRows> {
    let editor = app.docs.writer.editor();
    let lang = app.docs.writer.file().filter(|p| code::is_code(p)).map(code::lang_of);
    let (head, title) = write_head(app, t, w);
    let key = memo::stamp((app.identity, app.docs.writer.float_number(), app.docs.writer.path(), editor.version(), &head, title, editor.row, &lang, w, t, word_limit));
    memo::memo_weighed("write-rows", key, || {
        LINES_READ.set(LINES_READ.get() + editor.lines.len());
        let weight = editor.lines.iter().map(|line| line.len() + 1).sum();
        let first = head.len();
        let mut r = match &lang {
            Some(lang) => code::render(&editor.lines, lang, w, t),
            None => {
                let src: Vec<(String, Mark)> = editor.lines.iter().map(|l| (l.clone(), Mark::None)).collect();
                // Block by block from the cache: a move to another line renders two blocks (DOC-7).
                let raw = (title != Some(editor.row)).then_some(editor.row);
                let float = app.docs.writer.float().is_some();
                BLOCKS.with_borrow_mut(|stores| stores[usize::from(float)].render(&src, raw, w, t))
            }
        };
        let mut lines = head;
        lines.append(&mut r.lines);
        r.lines = lines;
        let spans = row_spans(&editor.lines, editor.row, &r, (first, title), w, lang.is_some());
        let (word_count, over_limit) = (r.words.iter().sum(), over_limit(&r.words, word_limit).map(|row| row + first));
        (WriteRows { r, head: first, title, spans, word_count, over_limit, cursor: Default::default() }, weight)
    })
}

/// The head of write mode, and the source line of the title, which is in the head: as source
/// while the cursor is on it. A code file has the head with its name.
fn write_head(app: &App, t: &Theme, w: usize) -> (Vec<Line<'static>>, Option<usize>) {
    let lines = &app.docs.writer.editor().lines;
    if let Some(p) = app.docs.writer.file().filter(|p| code::is_code(p)) {
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let head = match crate::core::app::info::note(app).filter(|n| n.path == p) {
            Some(n) => note_head(app, n, w, t, title_rows(&n.title, w, t)),
            None => title_rows(&name, w, t),
        };
        return (head, None);
    }
    let title = title_line(lines);
    let on_title = title.is_some_and(|i| i == app.docs.writer.editor().row);
    let title_rows = match title {
        Some(i) if on_title => markdown::raw_rows(&lines[i], w, t),
        // The float with an empty title: `new note` in its place (FLOAT-22).
        Some(i) if app.docs.writer.float().is_some() && lines[i].trim_start_matches('#').trim().is_empty() => vec![Line::styled("new note", Style::new().fg(t.dim))],
        Some(i) => title_rows(lines[i].trim_start_matches('#').trim(), w, t),
        None if app.docs.writer.float().is_some() => vec![Line::styled("new note", Style::new().fg(t.dim))],
        None => Vec::new(),
    };
    // The float has its own head: the title, and the time when it opened (FLOAT-7).
    let note = crate::core::app::info::note(app).filter(|n| app.docs.writer.float().is_none() && app.docs.writer.path() == Some(&n.path));
    let mut out = match note {
        Some(n) => note_head(app, n, w, t, title_rows),
        None => title_rows,
    };
    out.extend(float_date(app, t));
    (out, title)
}

/// The source line of the title: the first line with text after the front matter, when it is `# `.
fn title_line(lines: &[String]) -> Option<usize> {
    let front = lines.first().is_some_and(|l| l.trim() == "---");
    let after = if front { lines.iter().skip(1).position(|l| l.trim() == "---").map_or(0, |k| k + 2) } else { 0 };
    let i = (after..lines.len()).find(|k| !lines[*k].trim().is_empty())?;
    lines[i].starts_with("# ").then_some(i)
}

/// The rows on the screen as spans of the source: the title rows in the head, then the rows of the
/// text where they start.
fn row_spans(lines: &[String], cursor: usize, r: &markdown::Rendered, (head, title): (usize, Option<usize>), w: usize, code: bool) -> Vec<RowSpan> {
    let shown = |row: usize| -> String { r.lines.get(row).map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).unwrap_or_default() };
    let mut starts: Vec<(usize, (usize, usize), usize)> = match title {
        Some(i) if i == cursor => crate::text::editor::wrap_line(&lines[i], w).into_iter().enumerate().map(|(k, (a, _))| (k, (i, a), 0)).collect(),
        Some(i) => vec![(0, (i, 0), 0)],
        None => Vec::new(),
    };
    for (k, start) in r.starts.iter().enumerate() {
        let Some((l, c)) = *start else { continue };
        let indent = if c > 0 && !code { shown(head + k).chars().take_while(|ch| *ch == ' ').count() } else { 0 };
        starts.push((head + k, (l, c), indent));
    }
    let line_rows: Vec<usize> = (0..lines.len()).map(|l| if title == Some(l) { 0 } else { head + r.rows.get(l).copied().unwrap_or(0) }).collect();
    write_rows::spans(lines, &starts, &line_rows)
}

/// The selected rows: `(row, from, to)` in columns. The cursor row is exact; the others are whole.
fn selected_rows(app: &App, spans: &[RowSpan], cur: usize) -> Vec<(usize, usize, usize)> {
    let Some((a, b)) = app.docs.writer.editor().selection() else { return Vec::new() };
    spans
        .iter()
        .enumerate()
        .filter_map(|(k, s)| {
            let start = s.chars.first().map_or(s.end, |c| c.0);
            if k == cur {
                let (from, to) = (s.x_of(a.max(start)), s.x_of(b.min(s.end)));
                (from < to).then_some((s.row, from, to))
            } else {
                (start < b && s.end > a).then_some((s.row, 0, usize::MAX))
            }
        })
        .collect()
}
