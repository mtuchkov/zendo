//! The window of the quit (WRITE-42 to WRITE-45): the writes that failed, each with its error, and
//! those with no answer for 10 s, what a forced close loses, and three answers, each with its key
//! and a click, as the other popups of zendo show them.
use super::{App, Block, Clear, Frame, Line, Paragraph, Rect, Span, Style, Theme, UnicodeWidthStr};
use crate::core::app::leaving_group::{Answer, Window};
use crate::core::app::{query, quit_wait};
use crate::keys::Pane;

/// The answers, with the action of the keymap of each; back is `esc`, the one key that the core
/// names (KEYMAP-5).
const ANSWERS: [(&str, Option<&str>, Answer); 3] = [
    ("try again", Some("retry"), Answer::Again),
    ("force close", Some("force"), Answer::Force),
    ("back", None, Answer::Back),
];

/// The line of what a forced close loses.
const LOST: &str = "If you force close, these edits are lost.";

/// The line of a forced close while only works that do not stop hold the quit (WRITE-46).
const LEFT: &str = "If you force close, zendo ends without waiting for them.";

/// The label of each answer that `window` offers: `[ try again · r ]`.
fn labels(app: &App, window: &Window) -> Vec<(String, Answer)> {
    let key = |action: Option<&str>| match action {
        Some(action) => query::key(app, Pane::Question, action),
        None => Some("esc".to_string()),
    };
    ANSWERS
        .iter()
        .filter(|(_, _, answer)| window.answers().contains(answer))
        .map(|(text, action, answer)| {
            let key = key(*action).map(|k| format!(" · {k}")).unwrap_or_default();
            (format!("[ {text}{key} ]"), *answer)
        })
        .collect()
}

/// The title: how many files are not saved, or that programs do not stop.
fn title(window: &Window) -> String {
    match window.rows.len() {
        _ if window.stops => " Programs do not stop ".to_string(),
        1 => " Cannot save 1 file ".to_string(),
        n => format!(" Cannot save {n} files "),
    }
}

/// The lines above the answers: a row for each file with its error, then what a forced close
/// loses.
fn text_lines(t: &Theme, window: &Window) -> Vec<Line<'static>> {
    let wide = window
        .rows
        .iter()
        .map(|(name, _)| name.width())
        .max()
        .unwrap_or(0);
    let mut lines: Vec<Line<'static>> = window
        .rows
        .iter()
        .map(|(name, why)| {
            let pad = " ".repeat(wide - name.width() + 3);
            Line::from(vec![
                Span::raw("  "),
                Span::styled(name.clone(), Style::new().fg(t.fg)),
                Span::raw(pad),
                Span::styled(why.clone(), Style::new().fg(t.danger)),
            ])
        })
        .collect();
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![
        Span::raw("  "),
        Span::styled(
            if window.stops { LEFT } else { LOST },
            Style::new().fg(t.dim),
        ),
    ]));
    lines
}

/// The area of the window in the middle of `area`: wide enough for its rows and its answers, as
/// high as its lines.
pub(super) fn rect(app: &App, t: &Theme, area: Rect) -> Rect {
    let Some(window) = quit_wait::window(app) else {
        return Rect::default();
    };
    let lines = text_lines(t, &window);
    let text = lines.iter().map(Line::width).max().unwrap_or(0);
    let answers: usize = labels(app, &window)
        .iter()
        .map(|(l, _)| l.width() + 2)
        .sum();
    let w = (text.max(answers) + 4).max(title(&window).width() + 4) as u16;
    super::layers::centered(area, w.min(area.width), lines.len() as u16 + 4)
}

/// Draw the window in `r`; the areas of its answers, when they fit.
pub(super) fn draw(f: &mut Frame, app: &App, t: &Theme, r: Rect) -> Vec<(Rect, Answer)> {
    let Some(window) = quit_wait::window(app) else {
        return Vec::new();
    };
    let labels = labels(app, &window);
    let mut lines = text_lines(t, &window);
    lines.push(Line::raw(""));
    let style = |answer: &Answer| match answer {
        Answer::Again => t.ext.doc,
        Answer::Force => t.danger,
        Answer::Back => t.dim,
    };
    let spans = labels.iter().flat_map(|(label, answer)| {
        let fg = style(answer);
        [
            Span::raw("  "),
            Span::styled(label.clone(), Style::new().fg(fg)),
        ]
    });
    lines.push(Line::from(spans.collect::<Vec<_>>()));
    let rows = lines.len() as u16;
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .title(title(&window))
        .border_style(Style::new().fg(t.danger))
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
