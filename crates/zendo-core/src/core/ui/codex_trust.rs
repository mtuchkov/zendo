//! The popup that asks whether Codex may trust the hooks of zendo (CODEXCLI-6, CODEXCLI-8): three
//! answers, each with its key of the keymap (KEYMAP-11) and a click.
use super::{
    App, Block, Clear, Frame, Line, Paragraph, Rect, Span, Style, Theme, UnicodeWidthStr, markdown,
};
use crate::core::app::query;
use crate::core::machine::codex_trust::Answer;
use crate::keys::Pane;

/// The text of the popup.
const TEXT: &str = "Codex runs the hooks of zendo only when its config trusts them. With them, zendo sees the state of Codex and closes the forks when Codex starts a new conversation. Trust them?";

/// The answers, with the action of the keymap of each.
const ANSWERS: [(&str, &str, Answer); 3] = [
    ("trust", "yes", Answer::Trust),
    ("trust in Codex", "other", Answer::InCodex),
    ("no", "no", Answer::No),
];

/// The label of each answer: `[ trust · y ]`.
fn labels(app: &App) -> Vec<(String, Answer)> {
    let key = |action| {
        query::key(app, Pane::Question, action)
            .map(|k| format!(" · {k}"))
            .unwrap_or_default()
    };
    ANSWERS
        .iter()
        .map(|(text, action, answer)| (format!("[ {text}{} ]", key(action)), *answer))
        .collect()
}

/// The lines of the text, `width` wide.
fn text_lines(t: &Theme, width: u16) -> Vec<Line<'static>> {
    markdown::wrap(
        vec![Span::styled(TEXT.to_string(), Style::new().fg(t.fg))],
        width.saturating_sub(4) as usize,
        "  ",
        "  ",
    )
}

/// The area of the popup in the middle of `area`: 64 chars wide, as high as its text.
pub(super) fn rect(t: &Theme, area: Rect) -> Rect {
    let w = 64.min(area.width);
    let rows = text_lines(t, w).len() as u16 + 2;
    super::layers::centered(area, w, rows + 2)
}

/// Draw the popup in `r`; the areas of its answers, when they fit.
pub(super) fn draw(f: &mut Frame, app: &App, t: &Theme, r: Rect) -> Vec<(Rect, Answer)> {
    let labels = labels(app);
    let mut lines = text_lines(t, r.width);
    lines.push(Line::raw(""));
    let styles = [t.ext.doc, t.fg, t.dim];
    let spans = labels.iter().zip(styles).flat_map(|((label, _), fg)| {
        [
            Span::raw("  "),
            Span::styled(label.clone(), Style::new().fg(fg)),
        ]
    });
    lines.push(Line::from(spans.collect::<Vec<_>>()));
    let rows = lines.len() as u16;
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .title(" Codex hooks ")
        .border_style(Style::new().fg(t.ext.doc))
        .style(Style::new().bg(t.panel));
    f.render_widget(Paragraph::new(lines).block(block), r);
    let width: usize = labels.iter().map(|(l, _)| l.width() + 2).sum();
    if r.height != rows + 2 || (r.width as usize) < width + 2 {
        return Vec::new();
    }
    let y = r.bottom().saturating_sub(2);
    let mut x = r.x + 1;
    labels
        .into_iter()
        .map(|(label, answer)| {
            x += 2;
            let area = Rect {
                x,
                y,
                width: label.width() as u16,
                height: 1,
            };
            x += area.width;
            (area, answer)
        })
        .collect()
}
