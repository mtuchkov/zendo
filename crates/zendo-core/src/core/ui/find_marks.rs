//! The marks of the find panel: the hits in a line of a match and in a path, the time of a file,
//! and the columns of the match in a row of the preview.
use super::{Line, Local, Modifier, Span, Style, Theme};

/// A line with a match: its text, with the byte ranges `hits` in the accent color.
pub(super) fn snippet_line(text: &str, hits: &[(usize, usize)], t: &Theme) -> Line<'static> {
    let dim = Style::new().fg(t.dim);
    let mut spans = vec![Span::raw("      ")];
    let mut at = 0;
    for &(a, b) in hits {
        if a < at || b > text.len() {
            continue;
        }
        spans.push(Span::styled(text[at..a].to_string(), dim));
        spans.push(Span::styled(
            text[a..b].to_string(),
            Style::new().fg(t.acc).add_modifier(Modifier::BOLD),
        ));
        at = b;
    }
    spans.push(Span::styled(text[at..].to_string(), dim));
    Line::from(spans)
}

/// The path, dim, with the byte ranges `hits` in the accent color (FIND-68).
pub(super) fn path_spans(path: &str, hits: &[(usize, usize)], t: &Theme) -> Vec<Span<'static>> {
    let (dim, mark) = (
        Style::new().fg(t.dim),
        Style::new().fg(t.acc).add_modifier(Modifier::BOLD),
    );
    let mut spans = Vec::new();
    let mut at = 0;
    for &(a, b) in hits.iter().filter(|(a, b)| {
        a < b && *b <= path.len() && path.is_char_boundary(*a) && path.is_char_boundary(*b)
    }) {
        if a < at {
            continue;
        }
        spans.push(Span::styled(path[at..a].to_string(), dim));
        spans.push(Span::styled(path[a..b].to_string(), mark));
        at = b;
    }
    spans.push(Span::styled(path[at..].to_string(), dim));
    spans
}

/// The time today, the day this week, the date before.
pub(super) fn when_label(at: chrono::DateTime<Local>, today: chrono::NaiveDate) -> String {
    let days = (today - at.date_naive()).num_days();
    let fmt = match days {
        0 => "%H:%M",
        1..=6 => "%a",
        _ => "%-d %b",
    };
    at.format(fmt).to_string()
}

/// The columns of the first match in a row, without regard to letter case.
pub(super) fn match_cols(l: &Line, mark: Option<&regex::Regex>) -> Option<(usize, usize)> {
    let text: String = l.spans.iter().map(|s| s.content.as_ref()).collect();
    let m = mark?.find(&text).filter(|m| !m.is_empty())?;
    let a = text[..m.start()].chars().count();
    Some((a, a + m.as_str().chars().count()))
}
