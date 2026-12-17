//! Read mode: the note formatted for the pane, with its recap and the cursor line.
use super::read_head::recap_lines;
use super::read_hints::draw_no_notes;
use super::read_marks::{InTable, say_arrow, screen_rows, spec_button_on};
use super::{
    App, Cache, Facts, Focus, Frame, Line, Modifier, Paragraph, Pass, ReadShown, Rect, Span, Style,
    Theme, UnicodeWidthStr, code, confusing_rows, date_label, draw_gutter, draw_over_limit,
    held_editor, markdown, memo, model_text, read_plan_lit, review_lines, say_row,
};
use crate::core::app::code_nav::occurrences;
use crate::core::app::query;
use crate::core::app::{info, spec, version};
use crate::text::note_names;
use crate::text::select::Region;
use crate::text::worktree;
use std::path::Path;
use std::rc::Rc;

/// The head of a note in both modes: the title rows, the date and the tags, and the recap.
pub(crate) fn note_head(
    app: &App,
    pass: Pass,
    note: &Facts,
    width: usize,
    t: &Theme,
    title: Vec<Line<'static>>,
) -> Vec<Line<'static>> {
    let mut lines = title;
    // FILES-34: a file of a worktree names its worktree at the right end of the title.
    if let Some((wt, _)) = worktree::split(&info::rel(app, note.path)) {
        let name = format!("worktree {}", &wt[".worktrees/".len()..]);
        if let Some(first) = lines.first_mut() {
            let room = width.saturating_sub(first.width());
            if room > name.width() {
                first.spans.push(Span::raw(" ".repeat(room - name.width())));
                first.spans.push(Span::styled(name, Style::new().fg(t.dim)));
            }
        }
    }
    let mut meta = vec![Span::styled(date_label(note), Style::new().fg(t.dim))];
    // The tags of the text of the note pane come from the blocks of the model while they are of its
    // version: a key scans only the lines that it changed (BUDGET-1). Else a scan of the whole text,
    // named by its hash while it is held, else by the app and its version, as the rows of write
    // mode, so a found result reads no line.
    let tags = match held_editor(app, pass, note) {
        Some(editor) => match query::docs(app)
            .writer()
            .seen(pass)
            .document()
            .filter(|d| d.version() == Some(editor.version()) && d.path() == note.path)
        {
            Some(doc) => Rc::new(doc.kept().tags().to_vec()),
            None => {
                let key = query::docs(app)
                    .writer()
                    .seen(pass)
                    .held_hash()
                    .unwrap_or_else(|| {
                        memo::stamp((info::identity(app), note.path, editor.version()))
                    });
                memo::memo("tags", key, 1, || note_names::tags_in(&editor.text()))
            }
        },
        None => memo::memo("tags", memo::text_stamp(note), 1, || {
            note_names::tags_in(note.body)
        }),
    };
    for tag in tags.iter() {
        meta.push(Span::styled(" ", Style::new()));
        meta.push(Span::styled(format!("#{tag}"), Style::new().fg(t.acc2)));
    }
    let meta: Vec<Span> = if tags.is_empty() {
        meta
    } else {
        let mut m = vec![meta.remove(0), Span::styled(" ·", Style::new().fg(t.dim))];
        m.extend(meta);
        m
    };
    lines.extend(markdown::wrap(meta, width, "", ""));
    lines.push(Line::raw(""));
    let rel = info::rel(app, note.path);
    let recap_rows = |text: &str| {
        super::ink::lines(
            query::docs(app)
                .work()
                .recap_rows(text, width)
                .unwrap_or_default(),
            t,
        )
    };
    lines.extend(recap_lines(app, (&rel, note.hash), t, recap_rows));
    lines.extend(review_lines(app, note, width, t));
    lines
}

/// The file shows as code with line numbers: it is not markdown.
pub(crate) fn shows_code(path: &Path) -> bool {
    code::is_code(path)
}

pub(crate) fn draw_read(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    let pass = fr.pass;
    let plan = read_plan_lit(app, pass, area, fr.decor());
    let (gut, col, code) = (plan.gut, plan.col, plan.code);
    fr.text_width = col.width as usize;
    if super::read_large::draw(f, app, fr, t, col) {
        return;
    }
    let (Some(shown), Some(note)) = (plan.shown.clone(), info::note_facts(app)) else {
        return draw_no_version(f, app, t, col);
    };
    fr.regions.push((Region::Note, col));
    (fr.word_limit, fr.word_count, fr.over_limit) =
        (plan.word_limit, plan.word_count, plan.over_limit);
    let (h, scroll, row) = (
        col.height as usize,
        query::docs(app).writer().seen(pass).view().scroll(),
        query::docs(app).writer().seen(pass).view().row(),
    );
    // `update` kept the cursor in the text and the view on the cursor (LAYOUT-3).
    if let Some(r) = fr.over_limit {
        let y0 = col.y as i64 + r as i64 - scroll as i64;
        draw_over_limit(f, app, fr, t, area, col, y0.max(col.y as i64) as u16);
    }
    // The cursor and the selection show only where the keys go.
    let active = info::reads(app, pass) && query::focus(app) == Focus::Note;
    let marks = confusing_rows(
        app,
        &info::rel(app, note.path),
        (shown.line0, &shown.line_rows),
        shown.end,
    );
    let w = col.width as usize;
    let table = if active { table_of(app, pass) } else { None };
    // The occurrences of the name under the cursor have their backgrounds (NAV-28).
    let occurrences = if active {
        occurrences::read_marks(app, pass)
    } else {
        Vec::new()
    };
    // The rows of the screen, from the window (DOC-10).
    let reader = active.then(|| query::docs(app).writer().seen(pass).view());
    let view = screen_rows(
        reader,
        &shown,
        t,
        (scroll, h, w),
        (&marks, table.as_ref(), &occurrences),
    );
    f.render_widget(Paragraph::new(view), col);
    if code {
        draw_gutter(
            f,
            t,
            gut,
            (shown.line0, &shown.line_rows),
            scroll,
            active.then_some(row),
        );
    }
    if let Some(row) = say_row_read(app, pass, &note) {
        say_arrow(f, t, (area, col), (row, scroll));
    }
    let head: Vec<String> = (0..HEAD_ROWS.min(shown.total))
        .map(|i| shown.text_of(i).to_string())
        .collect();
    draw_spec_button(f, app, fr, t, col, &note, &head);
    if active {
        place_cursor(f, app, pass, &shown, col);
    }
}

/// The block cursor on the current char of the window `shown` in the column `col`, when its row is
/// on the screen; the terminal makes it blink.
fn place_cursor(f: &mut Frame, app: &App, pass: Pass, shown: &ReadShown, col: Rect) {
    let view = query::docs(app).writer().seen(pass).view();
    let (h, scroll, row) = (col.height as usize, view.scroll(), view.row());
    if row >= scroll && row < scroll + h {
        let x: usize = shown
            .text_of(row)
            .chars()
            .take(view.col())
            .map(|c| unicode_width::UnicodeWidthChar::width(c).unwrap_or(0))
            .sum();
        f.set_cursor_position((
            col.x + (x as u16).min(col.width.saturating_sub(1)),
            col.y + (row - scroll) as u16,
        ));
    }
}

fn table_of(app: &App, pass: Pass) -> Option<InTable> {
    use crate::text::boxtable::{REACH, in_table};
    let view = query::docs(app).writer().seen(pass).view();
    let (anchor, cursor) = (view.anchor()?, view.cursor());
    let rows = anchor.0.min(cursor.0).saturating_sub(REACH)..anchor.0.max(cursor.0) + REACH + 1;
    let text = query::docs(app)
        .writer()
        .seen(pass)
        .document()
        .map(|d| model_text(d.head(), d.kept(), rows.clone()))
        .unwrap_or_default();
    let first = rows.start;
    let range = in_table(
        &text,
        (anchor.0 - first, anchor.1),
        (cursor.0 - first, cursor.1),
    )?;
    Some((range, first, text))
}

/// The rows at the top of a note in which the line of the date can be.
pub(crate) const HEAD_ROWS: usize = 12;

/// `[ → spec ]` at the right end of the line of the date of a note, in read mode and write mode,
/// when it fits there (SPEC-1, SPEC-3). `rows`: the text of the first rows of the note.
pub(crate) fn draw_spec_button(
    f: &mut Frame,
    app: &App,
    fr: &mut Cache,
    t: &Theme,
    col: Rect,
    note: &Facts,
    rows: &[String],
) {
    if spec::is_note(app, note.path) {
        let scroll = query::docs(app).writer().seen(fr.pass).view().scroll();
        spec_button_on(f, fr, t, col, (&date_label(note), rows), scroll);
    }
}

/// The read pane without a note: the open document has no version here (FILES-40, FILES-48), or
/// there are no notes.
fn draw_no_version(f: &mut Frame, app: &App, t: &Theme, col: Rect) {
    let msg = match query::docs(app).library_view().peek {
        Some(o) => format!("This document does not exist in {}.", o.name()),
        // A file that zendo could not read says why, as long as it shows (S71-24).
        None if let Some(why) = query::docs(app).library_view().refused => why.to_string(),
        None if version::doc_missing(app) => {
            "This document does not exist in this session.".to_string()
        }
        None => return draw_no_notes(f, app, t, col),
    };
    let y = col.y + col.height / 3;
    f.render_widget(
        Paragraph::new(Line::styled(
            msg,
            Style::new().fg(t.fg).add_modifier(Modifier::BOLD),
        )),
        Rect {
            y,
            height: 1,
            ..col
        },
    );
}

/// The row of the read view where the mark of "say it here" is, in this note: through the block of
/// its line.
fn say_row_read(app: &App, pass: Pass, note: &Facts) -> Option<usize> {
    let say = query::docs(app)
        .writer()
        .seen(pass)
        .say()
        .filter(|s| s.path == note.path)?;
    let d = query::docs(app).writer().seen(pass).document()?;
    Some(say_row(d.kept(), d.head_rows(), (say.line, say.col)))
}
