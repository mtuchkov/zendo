//! The area past the word limit. The backgrounds of the rows, the cursor line and the selection,
//! are drawing functions of `core::shared::paint`.
use super::{
    App, Block, Cache, Frame, Line, Modifier, Paragraph, Rect, Span, Style, Theme, blend, markdown,
};
use crate::core::app::info;
use crate::core::app::query;
use crate::keys::Pane;

/// From the row of the word after the limit down, the whole pane is slightly red; the left margin
/// says why, and how to split the document.
pub(in crate::core) fn draw_over_limit(
    f: &mut Frame,
    app: &App,
    fr: &Cache,
    t: &Theme,
    area: Rect,
    col: Rect,
    y0: u16,
) {
    let y0 = y0.max(area.y);
    if y0 >= area.bottom() {
        return;
    }
    let red = blend(t.bg, t.del, 0.10);
    f.render_widget(
        Block::new().style(Style::new().bg(red)),
        Rect {
            y: y0,
            height: area.bottom() - y0,
            ..area
        },
    );
    let margin = col.x.saturating_sub(area.x);
    if margin < 14 {
        return;
    }
    let w = (margin - 3) as usize;
    let key = query::key_text(app, Pane::Read, "split");
    let text = vec![
        Line::styled(
            format!("{} words", fr.word_count),
            Style::new().fg(t.del).add_modifier(Modifier::BOLD),
        ),
        Line::styled(format!("over {}", fr.word_limit), Style::new().fg(t.del)),
        Line::raw(""),
    ];
    let mut text = text;
    text.extend(markdown::wrap(
        vec![Span::styled(
            format!(
                "{key} split it with {}, keep the altitude",
                info::names(app).agent
            ),
            Style::new().fg(t.dim),
        )],
        w,
        "",
        "",
    ));
    let h = (text.len() as u16).min(area.bottom() - y0);
    f.render_widget(
        Paragraph::new(text),
        Rect {
            x: area.x + 1,
            y: y0,
            width: margin - 2,
            height: h,
        },
    );
}
