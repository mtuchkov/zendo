//! The head of write mode: the head of the note as in read mode, the title as source while the
//! cursor is on it, the head of a code file with its name, and the head of the float. The editor
//! draws the rows of the text under it (`Docs::draw_write`).
use super::super::{
    App, Line, Pass, Style, Theme, code, float_date, markdown, note_head, title_rows,
};
use crate::core::app::info;
use crate::core::app::query;

/// The head of write mode, and the source line of the title, which is in the head: as source
/// while the cursor is on it. A code file has the head with its name.
pub(super) fn write_head(
    app: &App,
    pass: Pass,
    t: &Theme,
    w: usize,
) -> (Vec<Line<'static>>, Option<usize>) {
    let lines = query::docs(app).lines_in(pass);
    if let Some(p) = query::docs(app).path_in(pass).filter(|p| code::is_code(p)) {
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let head = match info::note_facts(app).filter(|n| n.path == p) {
            Some(n) => note_head(app, &n, w, t, title_rows(n.title, w, t)),
            None => title_rows(&name, w, t),
        };
        return (head, None);
    }
    let title = query::docs(app).title_line_in(pass);
    let on_title = title.is_some_and(|i| i == query::docs(app).cursor_in(pass).0);
    let title_rows = match title {
        Some(i) if on_title => markdown::raw_rows(&lines[i], w, t),
        // The float with an empty title: `new note` in its place (FLOAT-22).
        Some(i)
            if query::docs(app).float_in(pass)
                && lines[i].trim_start_matches('#').trim().is_empty() =>
        {
            vec![Line::styled("new note", Style::new().fg(t.dim))]
        }
        Some(i) => title_rows(lines[i].trim_start_matches('#').trim(), w, t),
        None if query::docs(app).float_in(pass) => {
            vec![Line::styled("new note", Style::new().fg(t.dim))]
        }
        None => Vec::new(),
    };
    // The float has its own head: the title, and the time when it opened (FLOAT-7).
    let note = info::note_facts(app).filter(|n| {
        !query::docs(app).float_in(pass)
            && query::docs(app).path_in(pass) == Some(&n.path.to_path_buf())
    });
    let mut out = match note {
        Some(n) => note_head(app, &n, w, t, title_rows),
        None => title_rows,
    };
    out.extend(float_date(app, pass, t));
    (out, title)
}
