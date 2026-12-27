//! The question of the limit of the watches of the tree (FILES-105): its words and its three
//! answers over the screen, each with its key of the keymap (KEYMAP-11). Each answer takes a click.
use super::{
    App, Block, Clear, Frame, Line, Paragraph, Rect, Span, Style, Theme, UnicodeWidthStr, markdown,
};
use crate::core::app::query;
use crate::core::app::watch_limit;
use crate::core::machine::watch_limit::Answer;
use crate::keys::Pane;

/// The widest the question gets: the three answers fit in one row.
const WIDTH: u16 = 68;

/// The answers in their order, with their words and the action of their key.
const ANSWERS: [(Answer, &str, &str); 3] = [
    (Answer::UntilRestart, "until restart", "yes"),
    (Answer::Permanent, "permanent", "permanent"),
    (Answer::NotNow, "not now", "no"),
];

fn labels(app: &App) -> Vec<String> {
    let key = |act: &str| {
        query::key(app, Pane::Question, act)
            .map(|key| format!(" · {key}"))
            .unwrap_or_default()
    };
    ANSWERS
        .iter()
        .map(|(_, text, act)| format!("[ {text}{} ]", key(act)))
        .collect()
}

/// The lines of the question, `width` wide: its words, a free row, the answers.
fn lines(app: &App, t: &Theme, width: u16) -> Vec<Line<'static>> {
    let text = watch_limit::limit_question(app).unwrap_or_default();
    let mut lines = markdown::wrap(
        vec![Span::styled(text, Style::new().fg(t.fg))],
        width.saturating_sub(4) as usize,
        "  ",
        "  ",
    );
    lines.push(Line::raw(""));
    let mut answers = vec![Span::raw("  ")];
    for (i, label) in labels(app).into_iter().enumerate() {
        let style = Style::new().fg(if i == 0 { t.ext.doc } else { t.dim });
        answers.extend([Span::styled(label, style), Span::raw("   ")]);
    }
    lines.push(Line::from(answers));
    lines
}

/// The area of the question in the middle of `area`, as high as its text.
pub(super) fn watch_limit_rect(app: &App, t: &Theme, area: Rect) -> Rect {
    let w = WIDTH.min(area.width);
    super::layers::centered(area, w, lines(app, t, w).len() as u16 + 2)
}

/// The question in the area `r` of its layer; the rects of its answers when the whole question
/// fits, else the answers take keys only.
pub(super) fn draw_watch_limit(
    f: &mut Frame,
    app: &App,
    t: &Theme,
    r: Rect,
) -> Option<Vec<(Rect, Answer)>> {
    let lines = lines(app, t, r.width);
    let rows = lines.len() as u16;
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .title(" file tree ")
        .border_style(Style::new().fg(t.ext.doc))
        .style(Style::new().bg(t.panel));
    f.render_widget(Paragraph::new(lines).block(block), r);
    let labels = labels(app);
    let wide: u16 = labels.iter().map(|l| l.width() as u16 + 3).sum();
    let fits = r.height == rows + 2 && r.width >= wide + 4;
    let y = r.bottom().saturating_sub(2);
    let mut x = r.x + 3;
    let rects = labels.iter().zip(ANSWERS).map(|(label, (answer, _, _))| {
        let rect = Rect {
            x,
            y,
            width: label.width() as u16,
            height: 1,
        };
        x += label.width() as u16 + 3;
        (rect, answer)
    });
    fits.then(|| rects.collect())
}
