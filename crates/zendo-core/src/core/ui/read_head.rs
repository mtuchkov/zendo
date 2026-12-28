//! The head of a note: the name of its file and its recap.
use super::{App, Line, Modifier, Span, Style, Theme, markdown};
use crate::core::app::query;
use std::path::Path;

/// The name of the file `path` at the top of the head, as plain text wrapped to the width; no
/// heading of the text shows there (NOTE-52). A note with no file yet, the float before its first
/// save, shows `new note` in dim colors (FLOAT-22).
pub(in crate::core) fn name_rows(path: &Path, width: usize, t: &Theme) -> Vec<Line<'static>> {
    let Some(name) = path.file_name() else {
        return vec![Line::styled("new note", Style::new().fg(t.dim))];
    };
    markdown::wrap(
        vec![Span::styled(
            name.to_string_lossy().into_owned(),
            Style::new().fg(t.fg),
        )],
        width,
        "",
        "",
    )
}

/// The recap block in the head of the file `rel` whose text has the hash `hash`, when there is
/// one; `recap_rows` gives the rows of the text of a recap with the colors of the theme.
pub(super) fn recap_lines(
    app: &App,
    (rel, hash): (&str, Option<&str>),
    t: &Theme,
    recap_rows: impl Fn(&str) -> Vec<Line<'static>>,
) -> Vec<Line<'static>> {
    if !query::state(app).show_recap {
        return vec![];
    }
    let dim = Style::new().fg(t.dim);
    let mut out = Vec::new();
    let writing = query::agent(app).writes_recap_of(rel);
    let recap = query::state(app)
        .files
        .get(rel)
        .and_then(|f| f.recap.as_ref());
    let bar = Span::styled("▎ ", Style::new().fg(t.acc));
    match recap {
        Some(r) => {
            let mut head = format!(
                "RECAP · {} · {}",
                r.at.format("%a %-d %b %H:%M"),
                if r.auto { "while idle" } else { "on request" }
            );
            // The note keeps the hash of its text: the head shows after each message (BUDGET-1).
            // While the runtime makes the hash of a new text, the text counts as changed.
            if hash != Some(r.of_hash.as_str()) {
                head.push_str(" · the note changed since");
            }
            if writing {
                head.push_str(" · writing a new one…");
            }
            out.push(Line::from(vec![
                bar.clone(),
                Span::styled(head, dim.add_modifier(Modifier::BOLD)),
            ]));
            // The model lays the rows of the recap for its text and the width, with no theme, before
            // the fit: `update` and each draw only color them; before that, the head has none
            // (VIEW-4, VIEW-7, S81-121).
            for l in recap_rows(&r.text) {
                let mut spans = vec![bar.clone()];
                spans.extend(l.spans);
                out.push(Line::from(spans));
            }
            out.push(Line::raw(""));
        }
        None if writing => {
            out.push(Line::from(vec![
                bar,
                Span::styled("RECAP · writing…", dim.add_modifier(Modifier::BOLD)),
            ]));
            out.push(Line::raw(""));
        }
        None => {}
    }
    out
}
