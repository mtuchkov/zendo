//! The review on screen: its summary in the head of the file, and the confusing lines marked.
use super::{App, Facts, Line, Modifier, Span, Style, Theme, markdown};
use crate::core::app::info;
use crate::core::app::query;
use crate::core::app::work::review;
use crate::core::shared::paint::confusing_in;
use std::iter;

/// The review block under the recap: the summary, and each confusing line with why.
pub(crate) fn review_lines(app: &App, note: &Facts, width: usize, t: &Theme) -> Vec<Line<'static>> {
    let rel = info::rel(app, note.path);
    let dim = Style::new().fg(t.dim);
    let bar = Span::styled("▎ ", Style::new().fg(t.del));
    let reading = query::agent(app)
        .jobs()
        .job()
        .is_some_and(|j| j.review && j.rel == rel)
        || query::agent(app).jobs().reviews().waits(&rel);
    let Some(r) = review::review_of(app, &rel) else {
        return if reading {
            vec![
                Line::from(vec![
                    bar,
                    Span::styled(
                        "REVIEW · reading the file…",
                        dim.add_modifier(Modifier::BOLD),
                    ),
                ]),
                Line::raw(""),
            ]
        } else {
            Vec::new()
        };
    };
    let n = r.lines.len();
    let mut head = format!(
        "REVIEW · {} · {n} confusing line{}",
        r.at.format("%a %-d %b %H:%M"),
        if n == 1 { "" } else { "s" }
    );
    if reading {
        head.push_str(" · reading again…");
    }
    let mut out = vec![Line::from(vec![
        bar.clone(),
        Span::styled(head, dim.add_modifier(Modifier::BOLD)),
    ])];
    let rows = markdown::wrap(
        vec![Span::styled(r.summary.clone(), Style::new().fg(t.fg))],
        width.saturating_sub(2),
        "",
        "",
    );
    let marked = r.lines.iter().map(|(l, why)| {
        markdown::wrap(
            vec![
                Span::styled(format!("line {}", l + 1), Style::new().fg(t.del)),
                Span::styled(format!(": {why}"), dim),
            ],
            width.saturating_sub(2),
            "",
            "",
        )
    });
    for l in rows.into_iter().chain(marked.flatten()) {
        out.push(Line::from(
            iter::once(bar.clone()).chain(l.spans).collect::<Vec<_>>(),
        ));
    }
    out.push(Line::raw(""));
    out
}

/// The screen rows of the confusing lines of the open file. `rows` has the first row of each source
/// line from the line `line0`; `end` is the row after the last of them.
pub(crate) fn confusing_rows(
    app: &App,
    rel: &str,
    rows: (usize, &[usize]),
    end: usize,
) -> Vec<usize> {
    confusing_in(confusing_lines(app, rel).into_iter(), rows, end)
}

/// The confusing source lines of the review of the file `rel`; none without a review.
pub(crate) fn confusing_lines(app: &App, rel: &str) -> Vec<usize> {
    review::review_of(app, rel).map_or_else(Vec::new, |r| r.lines.iter().map(|(l, _)| *l).collect())
}
