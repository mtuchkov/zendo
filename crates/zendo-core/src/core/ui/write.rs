//! Write mode: the note looks as in read mode; the line with the cursor shows its source. The root
//! makes the head and lends the facts; the editor draws the rows of the text (`Docs::draw_write`).
use super::{
    App, Cache, Focus, Frame, HEAD_ROWS, Pass, Rect, Theme, code, code_column, column,
    confusing_lines, draw_over_limit, draw_spec_button, float_date_label, spec_button_on, stamp,
};
use crate::core::app::code_nav::occurrences;
use crate::core::app::query;
use crate::core::app::{DEFAULT_WORDS, info, spec};
use crate::core::shared::paint::Styles;
use crate::core::shared::row_span::{WrittenRows, cursor_span};
use crate::text::select::Region;
use write_shown::write_head;

pub(in crate::core) fn draw_write(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    let pass = fr.pass;
    let (gut, col, code) = write_columns(app, pass, area);
    let w = usize::from(col.width);
    fr.text_width = w;
    fr.regions.push((Region::Note, col));
    let ink = rows_theme(app, pass);
    let (head, title) = write_head(app, pass, &ink, w);
    let key = (write_key(app, pass, w), live_at(app, pass));
    let word_limit = word_limit_of(app, pass);
    let (words, over) = query::docs(app).written_words_in(pass, key, (head.len(), word_limit));
    (fr.word_limit, fr.word_count, fr.over_limit) = (word_limit, words, over);
    let scroll = query::docs(app).read_scroll_in(pass);
    // `update` moved the view to the cursor (LAYOUT-3).
    if let Some(row) = fr.over_limit {
        let y0 = col.y as i64 + row as i64 - scroll as i64;
        draw_over_limit(f, app, fr, t, area, col, y0.max(col.y as i64) as u16);
    }
    let rel = query::docs(app)
        .path_in(pass)
        .map(|p| info::rel(app, p))
        .unwrap_or_default();
    let review = confusing_lines(app, &rel);
    // The occurrences of the name under the cursor have their backgrounds, by the cells of their
    // rows (NAV-28).
    let occurrences = occurrences::write_list(app);
    // The float has the keys, also while the focus of the screen behind is on the chat.
    let cursor_shows = query::docs(app).float_in(pass)
        || !(query::agent(app).view().shown() && query::focus(app) == Focus::Claude);
    query::docs(app).draw_write(
        f,
        pass,
        (area, gut, col, code),
        (key, &head, title),
        Styles {
            theme: t,
            ink: &ink,
            decor: fr.decor(),
        },
        (cursor_shows, &review, &occurrences),
    );
    let head_rows: Vec<String> = head
        .iter()
        .take(HEAD_ROWS)
        .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
        .collect();
    draw_spec_buttons(f, app, fr, t, col, &head_rows);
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
        !query::docs(app).float_in(pass)
            && query::docs(app).path_in(pass) == Some(&n.path.to_path_buf())
    }) {
        draw_spec_button(f, app, fr, t, col, &n, head_rows);
    }
    if let Some(date) = query::docs(app)
        .float_opened_in(pass)
        .filter(|_| {
            query::docs(app)
                .path_in(pass)
                .is_some_and(|p| spec::is_note(app, p))
        })
        .map(float_date_label)
    {
        let scroll = query::docs(app).read_scroll_in(pass);
        spec_button_on(f, fr, t, col, (&date, head_rows), scroll);
    }
}

/// Where write mode is in `area`, and what its rows are: the same for `update`, which moves the
/// view to the cursor, and for the draw (LAYOUT-2). The rows of the text are in the editor: the plan
/// has their spans.
pub struct WritePlan {
    pub gut: Rect,
    pub col: Rect,
    pub code: bool,
    /// The rows of the head.
    pub head: usize,
    pub rows: WrittenRows,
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
        .path_in(pass)
        .is_some_and(|p| code::is_code(p))
    {
        let (gut, col) = code_column(
            area,
            info::code_width(app),
            query::docs(app).lines_in(pass).len(),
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
    let (gut, col, code) = write_columns(app, pass, area);
    let w = usize::from(col.width);
    let (head, title) = write_head(app, pass, &rows_theme(app, pass), w);
    let key = (write_key(app, pass, w), live_at(app, pass));
    let word_limit = word_limit_of(app, pass);
    let docs = query::docs(app);
    let rows = docs.written_rows_in(pass, key, (head.len(), title), (usize::from(col.height), w));
    let (word_count, over_limit) = docs.written_words_in(pass, key, (head.len(), word_limit));
    let at = docs.cursor_in(pass);
    let cur = cursor_span(&rows.spans, at).unwrap_or(0);
    let (vrow, vx) = rows.spans.get(cur).map_or((0, 0), |s| (s.row, s.x_of(at)));
    WritePlan {
        gut,
        col,
        code,
        head: head.len(),
        rows,
        cur,
        vrow,
        vx,
        word_limit,
        word_count,
        over_limit,
    }
}

/// The theme of the rows of write mode of the pass: the float has a background of its own, and its
/// ink (FLOAT-16).
fn rows_theme(app: &App, pass: Pass) -> Theme {
    if query::docs(app).float_in(pass) {
        info::theme(app).on_float()
    } else {
        *info::theme(app)
    }
}

/// The word limit of the text of the pass.
fn word_limit_of(app: &App, pass: Pass) -> usize {
    query::docs(app)
        .path_in(pass)
        .map_or(DEFAULT_WORDS, |p| info::word_limit_for(app, p))
}

/// The key of the rows of the model in write mode of the note pane at the width `width`: the
/// path and the version of the editor (DOC-2).
pub(in crate::core) fn write_key(app: &App, pass: Pass, width: usize) -> u64 {
    let path = query::docs(app).path_in(pass).cloned().unwrap_or_default();
    stamp((&path, query::docs(app).version_in(pass), width))
}

/// The cursor line of write mode of the pass, and whether it shows as source: not on the title,
/// which the head shows; a code file has no title. The model renders its block live (DOC-7).
pub(in crate::core) fn live_at(app: &App, pass: Pass) -> (usize, bool) {
    let docs = query::docs(app);
    let code = docs.path_in(pass).is_some_and(|p| code::is_code(p));
    let title = if code { None } else { docs.title_line_in(pass) };
    let row = docs.cursor_in(pass).0;
    (row, title != Some(row))
}

#[path = "write_shown.rs"]
mod write_shown;

#[cfg(test)]
#[path = "write_tests.rs"]
mod tests;
