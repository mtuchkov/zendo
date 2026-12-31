//! Read mode: the note formatted for the pane, with its recap and the cursor line.
use super::read_head::recap_lines;
use super::read_hints::draw_no_notes;
use super::read_marks::spec_button_on;
use super::{
    App, Cache, Facts, Focus, Frame, Line, Modifier, Paragraph, Rect, Span, Style, Theme,
    UnicodeWidthStr, code, confusing_lines, date_label, draw_over_limit, held_lines, markdown,
    read_area, read_key_of, review_lines, say_arrow, title_rows,
};
use crate::core::app::code_nav::occurrences;
use crate::core::app::query;
use crate::core::app::{info, spec, version};
use crate::core::shared::paint::Styles;
use crate::text::memo;
use crate::text::note_names;
use crate::text::select::Region;
use crate::text::worktree;
use std::path::Path;
use std::rc::Rc;

/// The head of a note in both modes: the title rows, the date and the tags, and the recap.
pub(in crate::core) fn note_head(
    app: &App,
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
    let tags = match held_lines(app, note) {
        Some((lines, version)) => match query::docs(app).held_tags(note.path, version) {
            Some(tags) => Rc::new(tags),
            None => {
                let key = query::docs(app)
                    .held_hash()
                    .unwrap_or_else(|| memo::stamp((info::identity(app), note.path, version)));
                memo::memo("tags", key, 1, || note_names::tags_in(&lines.join("\n")))
            }
        },
        None => memo::memo("tags", memo::stamp(&note.key), 1, || {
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
    let recap_rows = |text: &str| query::docs(app).recap_lines(text, width, t);
    lines.extend(recap_lines(app, (&rel, note.hash), t, recap_rows));
    lines.extend(review_lines(app, note, width, t));
    lines
}

/// The file shows as code with line numbers: it is not markdown.
pub(in crate::core) fn shows_code(path: &Path) -> bool {
    code::is_code(path)
}

pub(in crate::core) fn draw_read(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    let pass = fr.pass;
    let (gut, col, code) = read_area(app, area);
    fr.text_width = col.width as usize;
    if super::read_large::draw(f, app, fr, t, col) {
        return;
    }
    let Some(note) = info::note_facts(app) else {
        return draw_no_version(f, app, t, col);
    };
    fr.regions.push((Region::Note, col));
    let width = usize::from(col.width);
    let head = note_head(app, &note, width, t, title_rows(note.title, width, t));
    let (key, head_text) = read_key_of(app, &note, width, &head);
    let word_limit = info::word_limit_for(app, note.path);
    let (words, over) = query::docs(app).read_words(key, head.len(), word_limit);
    (fr.word_limit, fr.word_count, fr.over_limit) = (word_limit, words, over);
    let scroll = query::docs(app).read_scroll_in(pass);
    // `update` kept the cursor in the text and the view on the cursor (LAYOUT-3).
    if let Some(r) = fr.over_limit {
        let y0 = col.y as i64 + r as i64 - scroll as i64;
        draw_over_limit(f, app, fr, t, area, col, y0.max(col.y as i64) as u16);
    }
    // The cursor and the selection show only where the keys go.
    let active = info::reads(app, pass) && query::focus(app) == Focus::Note;
    let review = confusing_lines(app, &info::rel(app, note.path));
    // The occurrences of the name under the cursor have their backgrounds (NAV-28).
    let occurrences = if active {
        occurrences::read_marks(app, pass)
    } else {
        Vec::new()
    };
    // The editor draws its rows from the window of its model (DOC-10).
    query::docs(app).draw(
        f,
        pass,
        (gut, col, code),
        (key, &head),
        Styles {
            theme: t,
            ink: t,
            decor: fr.decor(),
        },
        (active, &review, &occurrences),
    );
    if let Some(row) = query::docs(app).say_row_in(pass, note.path) {
        say_arrow(f, t, (area, col), (row, scroll));
    }
    // The spec button looks for the date in the rows of the head while the model has the rows.
    let shows = query::docs(app).read_document_key() == Some(key);
    let head_rows: Vec<String> = head_text
        .into_iter()
        .take(if shows { HEAD_ROWS } else { 0 })
        .collect();
    draw_spec_button(f, app, fr, t, col, &note, &head_rows);
}

/// The rows at the top of a note in which the line of the date can be.
pub(in crate::core) const HEAD_ROWS: usize = 12;

/// `[ → spec ]` at the right end of the line of the date of a note, in read mode and write mode,
/// when it fits there (SPEC-1, SPEC-3). `rows`: the text of the first rows of the note.
pub(in crate::core) fn draw_spec_button(
    f: &mut Frame,
    app: &App,
    fr: &mut Cache,
    t: &Theme,
    col: Rect,
    note: &Facts,
    rows: &[String],
) {
    if spec::is_note(app, note.path) {
        let scroll = query::docs(app).read_scroll_in(fr.pass);
        spec_button_on(f, fr, t, col, (&date_label(note), rows), scroll);
    }
}

/// The read pane without a note: the open document has no version here (FILES-40, FILES-48), its
/// file is not there (TABS-26), or there are no notes.
fn draw_no_version(f: &mut Frame, app: &App, t: &Theme, col: Rect) {
    let msg = match query::docs(app).library_view().peek {
        Some(o) => format!("This document does not exist in {}.", o.name()),
        // A file that zendo could not read says why, as long as it shows (S71-24).
        None if let Some(why) = query::docs(app).library_view().refused => why.to_string(),
        None if version::doc_gone(app) => "This file is not there.".to_string(),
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
