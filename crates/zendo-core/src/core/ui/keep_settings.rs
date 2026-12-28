//! The question at the quit whether to keep the settings that the run changed (KEEP-2, KEEP-11):
//! a row with a checkbox for each setting, the answers with the keys of the keymap (KEYMAP-5), and
//! below a rule the checkbox "do not suggest settings updates again". It takes keys only.
use super::{App, Block, Clear, Frame, Line, Paragraph, Rect, Span, Style, Theme};
use crate::core::app::{query, run_settings};
use crate::keys::Pane;

/// The width of the question.
const WIDTH: u16 = 56;

/// The width of the first answer of a row of answers.
const COLUMN: usize = 22;

/// `[x]` or `[ ]`.
fn mark(on: bool) -> &'static str {
    if on { "[x]" } else { "[ ]" }
}

/// The answer `words` with the key of the action `act` of the pane `question` before it.
fn answer(app: &App, act: &str, words: &str) -> String {
    let key = query::key(app, Pane::Question, act).unwrap_or_default();
    format!("{key} {words}")
}

/// The lines of the question: the rows of the settings, the answers, the rule and the checkbox.
fn lines(app: &App, t: &Theme, width: u16) -> Vec<Line<'static>> {
    let Some(q) = run_settings::shown(app) else {
        return Vec::new();
    };
    let row = |at: usize, text: String| {
        let cursor = if at == q.cursor { "▸ " } else { "  " };
        let style = Style::new().fg(if at == q.cursor { t.ext.doc } else { t.fg });
        Line::from(vec![
            Span::raw(" "),
            Span::styled(format!("{cursor}{text}"), style),
        ])
    };
    let mut lines: Vec<Line<'static>> = q
        .rows
        .iter()
        .enumerate()
        .map(|(at, r)| {
            let text = format!(
                "{} {}: {} → {}",
                mark(r.marked),
                r.name.words(),
                r.old,
                r.new
            );
            row(at, text)
        })
        .collect();
    let profile = format!("profile ({})", run_settings::profile_file(app));
    let mut first = vec![answer(app, "profile", &profile)];
    if q.project {
        first.insert(0, answer(app, "permanent", "this project"));
    }
    let second = [
        answer(app, "no", "nowhere"),
        "esc back to zendo".to_string(),
    ];
    let dim = Style::new().fg(t.dim);
    lines.push(Line::raw(""));
    for pair in [first.as_slice(), second.as_slice()] {
        let text = match pair {
            [a, b] => format!("{a:<COLUMN$}{b}"),
            [a] => a.clone(),
            _ => String::new(),
        };
        lines.push(Line::from(vec![Span::raw("   "), Span::styled(text, dim)]));
    }
    let rule = "─".repeat(width.saturating_sub(4) as usize);
    lines.push(Line::from(vec![Span::raw(" "), Span::styled(rule, dim)]));
    let never = format!("{} do not suggest settings updates again", mark(q.never));
    lines.push(row(q.rows.len(), never));
    lines
}

/// The area of the question in the middle of `area`, as high as its lines.
pub(super) fn keep_settings_rect(app: &App, t: &Theme, area: Rect) -> Rect {
    let w = WIDTH.min(area.width);
    super::layers::centered(area, w, lines(app, t, w).len() as u16 + 2)
}

/// The question in the area `r` of its layer.
pub(super) fn draw_keep_settings(f: &mut Frame, app: &App, t: &Theme, r: Rect) {
    let lines = lines(app, t, r.width);
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .title(" keep these settings? ")
        .border_style(Style::new().fg(t.ext.doc))
        .style(Style::new().bg(t.panel));
    f.render_widget(Paragraph::new(lines).block(block), r);
}
