//! Write mode: the note looks as in read mode; the line with the cursor shows its source.
use super::{
    App, Cache, Focus, Frame, HEAD_ROWS, Line, Paragraph, Pass, Rect, Style, Theme, code,
    code_column, column, confusing, confusing_rows, cursor_line, delta, draw_gutter,
    draw_over_limit, draw_spec_button, float_date, float_date_label, markdown, note_head,
    occurrences_on, paint, say_arrow, spec_button_on, stamp, tint, title_rows,
};
use crate::core::app::code_nav::occurrences;
use crate::core::app::query;
use crate::core::app::write_rows::RowSpan;
use crate::core::app::{DEFAULT_WORDS, info, spec};
use crate::text::decor::Decor;
use crate::text::select::Region;
use std::rc::Rc;
pub use write_shown::WriteRows;
use write_shown::write_shown;

pub(crate) fn draw_write(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    let pass = fr.pass;
    let plan = write_plan_lit(app, pass, area, fr.decor());
    let (gut, col, code) = (plan.gut, plan.col, plan.code);
    let w = col.width as usize;
    fr.text_width = w;
    fr.regions.push((Region::Note, col));
    let shown = Rc::clone(&plan.shown);
    let (head, title, spans) = (shown.head.len(), shown.title, &shown.spans);
    let (cur, vrow, vx) = (plan.cur, plan.vrow, plan.vx);
    // The cursor row shows the source of its own words: the rows around it keep their wrap. Code
    // shows its source on every row.
    let raw = spans
        .get(cur)
        .filter(|s| s.row < shown.total && !code)
        .map(|s| (s.row, Line::styled(s.text(), Style::new().fg(t.fg))));
    let line_at = |i: usize| match &raw {
        Some((row, line)) if *row == i => line.clone(),
        _ => shown.row(i),
    };
    (fr.word_limit, fr.word_count, fr.over_limit) =
        (plan.word_limit, plan.word_count, plan.over_limit);
    let h = col.height as usize;
    let scroll = query::docs(app).writer().seen(pass).view().scroll();
    // `update` moved the view to the cursor (LAYOUT-3).
    if let Some(row) = fr.over_limit {
        let y0 = col.y as i64 + row as i64 - scroll as i64;
        draw_over_limit(f, app, fr, t, area, col, y0.max(col.y as i64) as u16);
    }
    let head_rows: Vec<String> = (0..head.min(HEAD_ROWS).min(shown.total))
        .map(|i| {
            line_at(i)
                .spans
                .iter()
                .map(|s| s.content.as_ref())
                .collect()
        })
        .collect();
    let view = screen_rows(app, pass, t, &plan, (scroll, h), line_at);
    // The markup of the cursor row can make it longer than the column: it shows on the margin.
    let wide = Rect {
        width: (area.x + area.width)
            .saturating_sub(col.x)
            .min(col.width + 12),
        ..col
    };
    f.render_widget(Paragraph::new(view), wide);
    draw_spec_buttons(f, app, fr, t, col, &head_rows);
    if code {
        draw_gutter(
            f,
            t,
            gut,
            (shown.line0, &shown.line_rows),
            scroll,
            Some(vrow),
        );
    }
    if let Some(row) = say_row_write(app, pass, &shown, (vrow, title)) {
        say_arrow(f, t, (area, col), (row, scroll));
    }
    // The float has the keys, also while the focus of the screen behind is on the chat.
    if query::docs(app).writer().seen(pass).float().is_some()
        || !(query::agent(app).view().shown() && query::focus(app) == Focus::Claude)
    {
        f.set_cursor_position((
            col.x + vx.min(wide.width as usize) as u16,
            col.y + vrow.saturating_sub(scroll) as u16,
        ));
    }
}

/// The `h` rows of the screen from the row `scroll`, each from `line_at`: the selection over the
/// occurrences of the name under the cursor, the cursor row, and the confusing rows.
fn screen_rows(
    app: &App,
    pass: Pass,
    t: &Theme,
    plan: &WritePlan,
    (scroll, h): (usize, usize),
    line_at: impl Fn(usize) -> Line<'static>,
) -> Vec<Line<'static>> {
    let (shown, cur, vrow, w) = (&plan.shown, plan.cur, plan.vrow, plan.col.width as usize);
    let lit = selected_rows(app, pass, &shown.spans, cur);
    let rel = query::docs(app)
        .writer()
        .seen(pass)
        .file()
        .map(|p| info::rel(app, p))
        .unwrap_or_default();
    let marks = confusing_rows(
        app,
        &rel,
        (shown.line0, &shown.line_rows),
        shown.first + shown.body.len(),
    );
    let sel_bg = delta::mix(t.bg, t.acc2, 0.42);
    // The occurrences of the name under the cursor have their backgrounds, by the cells of their
    // rows (NAV-28).
    let occurrences = occurrences::write_marks(app, &shown.spans);
    (scroll..shown.total)
        .take(h)
        .map(|i| (i, line_at(i)))
        .map(|(i, l)| match lit.iter().find(|(row, ..)| *row == i) {
            // The selection stands over the occurrences (NAV-28).
            Some((_, a, b)) => paint(occurrences_on(l, i, &occurrences, t), *a, *b, sel_bg),
            None if i == vrow => occurrences_on(tint(l, cursor_line(t), w), i, &occurrences, t),
            None if marks.contains(&i) => tint(l, confusing(t), w),
            None => occurrences_on(l, i, &occurrences, t),
        })
        .collect()
}

/// The `[ → spec ]` button of the note on the line of its date, as in read mode (SPEC-1), or in
/// the float after the first save of a note (SPEC-6, SPEC-8). `head_rows`: the text of the first
/// rows.
fn draw_spec_buttons(
    f: &mut Frame,
    app: &App,
    fr: &mut Cache,
    t: &Theme,
    col: Rect,
    head_rows: &[String],
) {
    let pass = fr.pass;
    if let Some(n) = info::note_facts(app).filter(|n| {
        query::docs(app).writer().seen(pass).float().is_none()
            && query::docs(app).writer().seen(pass).path() == Some(&n.path.to_path_buf())
    }) {
        draw_spec_button(f, app, fr, t, col, &n, head_rows);
    }
    if let Some(date) = query::docs(app)
        .writer()
        .seen(pass)
        .float()
        .filter(|_| {
            query::docs(app)
                .writer()
                .seen(pass)
                .path()
                .is_some_and(|p| spec::is_note(app, p))
        })
        .map(|fl| float_date_label(fl.opened))
    {
        let scroll = query::docs(app).writer().seen(pass).view().scroll();
        spec_button_on(f, fr, t, col, (&date, head_rows), scroll);
    }
}

/// The row of the mark of "say it here" in this file: the cursor row `vrow` when the mark is on the
/// line of the cursor, the first row for the line of the title, else the row of its line.
fn say_row_write(
    app: &App,
    pass: Pass,
    shown: &WriteRows,
    (vrow, title): (usize, Option<usize>),
) -> Option<usize> {
    let say = query::docs(app)
        .writer()
        .seen(pass)
        .say()
        .filter(|s| query::docs(app).writer().seen(pass).path() == Some(&s.path))?;
    if say.line == query::docs(app).writer().seen(pass).editor().row {
        Some(vrow)
    } else if title == Some(say.line) {
        Some(0)
    } else {
        shown.line_row(say.line)
    }
}

/// Where write mode is in `area`, and what it shows: the same for `update`, which moves the view
/// to the cursor, and for the draw (LAYOUT-2).
pub struct WritePlan {
    pub gut: Rect,
    pub col: Rect,
    pub code: bool,
    pub shown: Rc<WriteRows>,
    /// The span of the cursor, its row, and its column.
    pub cur: usize,
    pub vrow: usize,
    pub vx: usize,
    pub word_limit: usize,
    pub word_count: usize,
    pub over_limit: Option<usize>,
}

/// The gutter and the column of write mode in `area`, and whether the text is code: with no rows.
pub fn write_columns(app: &App, pass: Pass, area: Rect) -> (Rect, Rect, bool) {
    if query::docs(app)
        .writer()
        .seen(pass)
        .file()
        .is_some_and(code::is_code)
    {
        let (gut, col) = code_column(
            area,
            info::code_width(app),
            query::docs(app).writer().seen(pass).editor().lines.len(),
        );
        return (gut, col, true);
    }
    (
        Rect::default(),
        column(area, info::column_width(app)),
        false,
    )
}

pub fn write_plan(app: &App, pass: Pass, area: Rect) -> WritePlan {
    write_plan_lit(app, pass, area, Decor::none())
}

/// The write plan with the highlight of code from the cache of the view `decor` (DOC-3).
pub(crate) fn write_plan_lit(app: &App, pass: Pass, area: Rect, decor: &Decor) -> WritePlan {
    // The float has a background of its own, and its ink (FLOAT-16).
    let t = if query::docs(app).writer().seen(pass).float().is_some() {
        info::theme(app).on_float()
    } else {
        *info::theme(app)
    };
    let editor = query::docs(app).writer().seen(pass).editor();
    let (gut, col, code) = write_columns(app, pass, area);
    let word_limit = query::docs(app)
        .writer()
        .seen(pass)
        .path()
        .map_or(DEFAULT_WORDS, |p| info::word_limit_for(app, p));
    let shown = write_shown(app, pass, (&t, decor), col, word_limit);
    let at = (editor.row, editor.col);
    let cur = shown.cursor_span(at);
    let (vrow, vx) = shown.spans.get(cur).map_or((0, 0), |s| (s.row, s.x_of(at)));
    let (word_count, over_limit) = (shown.word_count, shown.over_limit);
    WritePlan {
        gut,
        col,
        code,
        cur,
        vrow,
        vx,
        word_limit,
        word_count,
        over_limit,
        shown,
    }
}

/// The key of the rows of the model in write mode of the note pane at the width `width`: the
/// path and the version of the editor (DOC-2).
pub(crate) fn write_key(app: &App, pass: Pass, width: usize) -> u64 {
    let path = query::docs(app)
        .writer()
        .seen(pass)
        .path()
        .cloned()
        .unwrap_or_default();
    stamp((
        &path,
        query::docs(app).writer().seen(pass).editor().version(),
        width,
    ))
}

/// The cursor line of write mode of the pass, and whether it shows as source: not on the title,
/// which the head shows; a code file has no title. The model renders its block live (DOC-7).
pub(crate) fn live_at(app: &App, pass: Pass) -> (usize, bool) {
    let editor = query::docs(app).writer().seen(pass).editor();
    let code = query::docs(app)
        .writer()
        .seen(pass)
        .file()
        .is_some_and(code::is_code);
    let title = if code {
        None
    } else {
        write_shown::title_line(&editor.lines)
    };
    (editor.row, title != Some(editor.row))
}

/// The selected rows: `(row, from, to)` in columns. The cursor row is exact; the others are whole.
fn selected_rows(
    app: &App,
    pass: Pass,
    spans: &[RowSpan],
    cur: usize,
) -> Vec<(usize, usize, usize)> {
    let Some((a, b)) = query::docs(app).writer().seen(pass).editor().selection() else {
        return Vec::new();
    };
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

#[path = "write_shown.rs"]
mod write_shown;

#[path = "write_window.rs"]
mod write_window;
