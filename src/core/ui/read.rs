//! Read mode: the note formatted for the pane, with its recap and the cursor line.
use super::*;

/// The lines of the read view for a note, and the row of each source line.
/// The title of a note, bold, wrapped to the width.
pub(crate) fn title_rows(title: &str, width: usize, t: &Theme) -> Vec<Line<'static>> {
    markdown::wrap(vec![Span::styled(title.to_string(), Style::new().fg(t.fg).add_modifier(Modifier::BOLD))], width, "", "")
}

/// The head of a note in both modes: the title rows, the date and the tags, and the recap.
pub(crate) fn note_head(app: &App, pass: Pass, note: &Note, width: usize, t: &Theme, title: Vec<Line<'static>>) -> Vec<Line<'static>> {
    let mut lines = title;
    // FILES-34: a file of a worktree names its worktree at the right end of the title.
    if let Some((wt, _)) = crate::docs::tree::worktree::split(&crate::core::app::info::rel(app, &note.path)) {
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
        Some(editor) => match app.docs.writer().seen(pass).document().filter(|d| d.version() == Some(editor.version()) && d.path() == note.path) {
            Some(doc) => std::rc::Rc::new(doc.kept().tags().to_vec()),
            None => {
                let key = app.docs.writer().seen(pass).held_hash().unwrap_or_else(|| memo::stamp((crate::core::app::info::identity(app), &note.path, editor.version())));
                memo::memo("tags", key, 1, || crate::docs::notes::tags_in(&editor.text()))
            }
        },
        None => memo::memo("tags", memo::stamp(note.text_hash()), 1, || note.tags()),
    };
    for tag in tags.iter() {
        meta.push(Span::styled(" ", Style::new()));
        meta.push(Span::styled(format!("#{tag}"), Style::new().fg(t.acc2)));
    }
    let meta: Vec<Span> = if tags.is_empty() { meta } else {
        let mut m = vec![meta.remove(0), Span::styled(" ·", Style::new().fg(t.dim))];
        m.extend(meta);
        m
    };
    lines.extend(markdown::wrap(meta, width, "", ""));
    lines.push(Line::raw(""));
    lines.extend(recap_lines(app, note, width, t));
    lines.extend(review_lines(app, note, width, t));
    lines
}

/// The head lines, then the text; the rows of the source lines and the words count the head too.
pub(super) fn with_head(mut lines: Vec<Line<'static>>, head: usize, r: markdown::Rendered) -> (Vec<Line<'static>>, Vec<usize>, Vec<usize>) {
    let rows = r.rows.iter().map(|x| x + head).collect();
    let mut words = vec![0; head];
    words.extend(r.words);
    lines.extend(r.lines);
    (lines, rows, words)
}

/// The file shows as code with line numbers: it is not markdown.
pub(crate) fn shows_code(path: &std::path::Path) -> bool {
    code::is_code(path)
}

/// The recap block under the title, when there is one.
fn recap_lines(app: &App, note: &Note, width: usize, t: &Theme) -> Vec<Line<'static>> {
    if !app.state.show_recap {
        return vec![];
    }
    let rel = crate::core::app::info::rel(app, &note.path);
    let dim = Style::new().fg(t.dim);
    let mut out = Vec::new();
    let writing = app.agent.jobs().job().is_some_and(|j| j.rel == rel);
    let recap = app.state.files.get(&rel).and_then(|f| f.recap.as_ref());
    let bar = Span::styled("▎ ", Style::new().fg(t.acc));
    match recap {
        Some(r) => {
            let mut head = format!("RECAP · {} · {}", r.at.format("%a %-d %b %H:%M"), if r.auto { "while idle" } else { "on request" });
            // The hash of the whole text, once for each text: the head shows after each message.
            // The note keeps the hash of its text: the head shows after each message (BUDGET-1).
            if r.of_hash != note.text_hash() {
                head.push_str(" · the note changed since");
            }
            if writing {
                head.push_str(" · writing a new one…");
            }
            out.push(Line::from(vec![bar.clone(), Span::styled(head, dim.add_modifier(Modifier::BOLD))]));
            // The rows of the recap are laid once for its text and the width, with no theme, in the
            // cache of the view: `update` and each draw only color them (VIEW-4, VIEW-6, BUDGET-1).
            let rows = memo::memo("recap", memo::stamp((&r.text, width)), r.text.len(), || markdown::inked(&markdown::plain(&r.text), width.saturating_sub(2), false).lines);
            for l in super::ink::lines(&rows, t) {
                let mut spans = vec![bar.clone()];
                spans.extend(l.spans);
                out.push(Line::from(spans));
            }
            out.push(Line::raw(""));
        }
        None if writing => {
            out.push(Line::from(vec![bar, Span::styled("RECAP · writing…", dim.add_modifier(Modifier::BOLD))]));
            out.push(Line::raw(""));
        }
        None => {}
    }
    out
}

pub(crate) fn draw_read(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    let pass = fr.pass;
    let plan = read_plan_lit(app, pass, area, fr.decor());
    let (gut, col, code) = (plan.gut, plan.col, plan.code);
    fr.text_width = col.width as usize;
    let (Some(shown), Some(note)) = (plan.shown.clone(), crate::core::app::info::note(app).cloned()) else { return draw_no_version(f, app, t, col) };
    fr.regions.push((crate::text::select::Region::Note, col));
    (fr.word_limit, fr.word_count, fr.over_limit) = (plan.word_limit, plan.word_count, plan.over_limit);
    let (h, scroll, row) = (col.height as usize, app.docs.writer().seen(pass).view().scroll(), app.docs.writer().seen(pass).view().row());
    // `update` kept the cursor in the text and the view on the cursor (LAYOUT-3).
    if let Some(r) = fr.over_limit {
        let y0 = col.y as i64 + r as i64 - scroll as i64;
        draw_over_limit(f, app, fr, t, area, col, y0.max(col.y as i64) as u16);
    }
    // The cursor and the selection show only where the keys go.
    let active = crate::core::app::info::reads(app, pass) && app.focus == Focus::Note;
    let marks = confusing_rows(app, &crate::core::app::info::rel(app, &note.path), (shown.line0, &shown.line_rows), shown.end);
    let w = col.width as usize;
    let table = if active { table_of(app, pass, &plan) } else { None };
    // The rows of the screen, from the window (DOC-10).
    let view: Vec<Line> = (scroll..(scroll + h).min(shown.rows().end))
        .filter_map(|i| Some((i, shown.lines.get(i.checked_sub(shown.first)?)?.clone())))
        .map(|(i, l)| (i, if marks.contains(&i) { tint(l, confusing(t), w) } else { l }))
        .map(|(i, l)| if active { mark_row(app.docs.writer().seen(pass).view(), &shown, t, i, l, w, table.as_ref()) } else { l })
        .collect();
    f.render_widget(Paragraph::new(view), col);
    if code {
        draw_gutter(f, t, gut, (shown.line0, &shown.line_rows), scroll, active.then_some(row));
    }
    if let Some(row) = say_row_read(app, pass, &plan, &note) {
        say_arrow(f, app, pass, t, area, col, row);
    }
    let head: Vec<String> = (0..HEAD_ROWS.min(shown.total)).map(|i| shown.text_of(i).to_string()).collect();
    draw_spec_button(f, app, fr, t, col, &note, &head);
    // The block cursor on the current char; the terminal makes it blink.
    if active && row >= scroll && row < scroll + h {
        let x: usize = shown.text_of(row).chars().take(app.docs.writer().seen(pass).view().col()).map(|c| unicode_width::UnicodeWidthChar::width(c).unwrap_or(0)).sum();
        f.set_cursor_position((col.x + (x as u16).min(col.width.saturating_sub(1)), col.y + (row - scroll) as u16));
    }
}

/// The selection in a table (PANES-34), with the first row of the rows that it is of and those
/// rows: the rows around its ends, within the reach of a table (PANES-35).
type InTable = (crate::text::boxtable::Range, usize, Vec<String>);

fn table_of(app: &App, pass: Pass, plan: &ReadPlan) -> Option<InTable> {
    use crate::text::boxtable::{REACH, in_table};
    let view = app.docs.writer().seen(pass).view();
    let (anchor, cursor) = (view.anchor()?, view.cursor());
    let rows = anchor.0.min(cursor.0).saturating_sub(REACH)..anchor.0.max(cursor.0) + REACH + 1;
    let text = match &plan.whole {
        Some(all) => all.text.get(rows.start.min(all.text.len())..rows.end.min(all.text.len())).unwrap_or_default().to_vec(),
        None => app.docs.writer().seen(pass).document().map(|d| model_text(d.head(), d.kept(), rows.clone())).unwrap_or_default(),
    };
    let first = rows.start;
    let range = in_table(&text, (anchor.0 - first, anchor.1), (cursor.0 - first, cursor.1))?;
    Some((range, first, text))
}

/// The rows at the top of a note in which the line of the date can be.
pub(crate) const HEAD_ROWS: usize = 12;

/// `[ → spec ]` at the right end of the line of the date of a note, in read mode and write mode,
/// when it fits there (SPEC-1, SPEC-3). `rows`: the text of the first rows of the note.
pub(crate) fn draw_spec_button(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, col: Rect, note: &Note, rows: &[String]) {
    if crate::core::app::spec::is_note(app, &note.path) {
        spec_button_on(f, app, fr, t, col, &date_label(note), rows);
    }
}

/// `[ → spec ]` at the right end of the row of `rows` that starts with `date`, when it fits there.
pub(crate) fn spec_button_on(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, col: Rect, date: &str, rows: &[String]) {
    let pass = fr.pass;
    let Some(row) = rows.iter().position(|r| r.starts_with(date)) else { return };
    let Some(y) = row.checked_sub(app.docs.writer().seen(pass).view().scroll()).filter(|y| *y < col.height as usize) else { return };
    let used = rows[row].trim_end().width();
    let w = crate::core::app::SPEC_BUTTON.width();
    if used + 2 + w > col.width as usize {
        return;
    }
    let r = Rect { x: col.right() - w as u16, y: col.y + y as u16, width: w as u16, height: 1 };
    let button = Line::from(vec![
        Span::styled("[ ", Style::new().fg(t.dim)),
        Span::styled("→ spec", Style::new().fg(t.acc)),
        Span::styled(" ]", Style::new().fg(t.dim)),
    ]);
    f.render_widget(Paragraph::new(button), r);
    fr.spec_button = Some(r);
}

/// The first hint without notes: the key of a new note, and where notes go (PANES-28).
fn no_notes_new(app: &App) -> String {
    let dir = crate::core::app::info::rel(app, &app.cfg.notes_dir);
    app.keys.key(crate::keys::Pane::Read, "new").map_or(format!("A new note goes to {dir}."), |k| format!("Press {k} to write the first one. It goes to {dir}."))
}

/// The second hint without notes: the keys of the chat and of the help (PANES-28, PANES-29).
fn no_notes_keys(app: &App) -> String {
    use crate::keys::Pane;
    let chat = app.keys.key(Pane::Read, "chat").map(|k| format!("{k} to talk to {}", crate::core::app::info::names(app).agent));
    let help = app.keys.key(Pane::Global, "help").map(|k| format!("{k} for keys"));
    let parts: Vec<String> = chat.into_iter().chain(help).collect();
    if parts.is_empty() { String::new() } else { format!("Press {}.", parts.join(", ")) }
}

/// The read pane without a note: the open document has no version here (FILES-40, FILES-48), or
/// there are no notes.
fn draw_no_version(f: &mut Frame, app: &App, t: &Theme, col: Rect) {
    let msg = match app.docs.files().peek().on() {
        Some(o) => format!("This document does not exist in {}.", o.name()),
        None if crate::core::app::version::doc_missing(app) => "This document does not exist in this session.".to_string(),
        None => return draw_no_notes(f, app, t, col),
    };
    let y = col.y + col.height / 3;
    f.render_widget(Paragraph::new(Line::styled(msg, Style::new().fg(t.fg).add_modifier(Modifier::BOLD))), Rect { y, height: 1, ..col });
}

/// The read pane when there is no note, or while the first documents have not come (CORE-7).
fn draw_no_notes(f: &mut Frame, app: &App, t: &Theme, col: Rect) {
    let y = col.y + col.height / 3;
    if crate::core::app::info::waits_for_notes(app) {
        let msg = Line::styled("Reading the notes…", Style::new().fg(t.dim));
        return f.render_widget(Paragraph::new(msg), Rect { y, height: 1.min(col.height), ..col });
    }
    let msg = vec![
        Line::styled("No notes yet.", Style::new().fg(t.fg).add_modifier(Modifier::BOLD)),
        Line::raw(""),
        Line::styled(no_notes_new(app), Style::new().fg(t.dim)),
        Line::styled(no_notes_keys(app), Style::new().fg(t.dim)),
    ];
    f.render_widget(Paragraph::new(msg), Rect { y, height: col.height.saturating_sub(y - col.y), ..col });
}

/// The cursor line and the selection on one row; `table` is the selection in a table (PANES-34).
fn mark_row(view: &crate::core::editor::Reader, shown: &ReadShown, t: &Theme, i: usize, l: Line<'static>, width: usize, table: Option<&InTable>) -> Line<'static> {
    let l = if i == view.row() { tint(l, cursor_line(t), width) } else { l };
    if let Some((r, first, text)) = table {
        return match i.checked_sub(*first).and_then(|k| r.chars(text, k)) {
            Some((a, b)) => paint(l, a, b, delta::mix(t.bg, t.acc2, 0.42)),
            None => l,
        };
    }
    match view.selection() {
        Some(((r1, c1), (r2, c2))) if i >= r1 && i <= r2 => {
            let n = shown.text_of(i).trim_end().chars().count();
            let from = if i == r1 { c1 } else { 0 };
            let to = if i == r2 { c2 + 1 } else { n.max(1) };
            paint(l, from, to, delta::mix(t.bg, t.acc2, 0.42))
        }
        _ => l,
    }
}

/// The row of the read view where the mark of "say it here" is, in this note: through the block of
/// its line, or on the rows of the whole note when the window is cut from them.
fn say_row_read(app: &App, pass: Pass, plan: &ReadPlan, note: &Note) -> Option<usize> {
    let say = app.docs.writer().seen(pass).say().filter(|s| s.path == note.path)?;
    let Some(all) = &plan.whole else {
        let d = app.docs.writer().seen(pass).document()?;
        return Some(say_row(d.kept(), d.head_rows(), (say.line, say.col)));
    };
    let lines = doc_lines(app, pass, note);
    let src: Vec<&str> = lines.iter().map(String::as_str).collect();
    Some(crate::core::app::cursor_map::source_to_shown_in(&all.text, &all.rows, &all.code, &src, (say.line, say.col)).0)
}

/// The arrow of "say it here": in the empty space left of the marked row.
pub(crate) fn say_arrow(f: &mut Frame, app: &App, pass: Pass, t: &Theme, area: Rect, col: Rect, row: usize) {
    let h = col.height as usize;
    if row < app.docs.writer().seen(pass).view().scroll() || row >= app.docs.writer().seen(pass).view().scroll() + h || col.x < area.x + 2 {
        return;
    }
    let y = col.y + (row - app.docs.writer().seen(pass).view().scroll()) as u16;
    let arrow = Span::styled("→", Style::new().fg(t.acc).add_modifier(Modifier::BOLD));
    f.render_widget(Paragraph::new(Line::from(arrow)), Rect { x: col.x - 2, y, width: 1, height: 1 });
}
