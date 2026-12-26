//! The tip menu over the screen (docs/zendo/tips.md, TIPS-1 to TIPS-5).
use super::{
    App, Block, Cache, Clear, Frame, Line, Paragraph, Rect, Span, Style, Theme, UnicodeWidthStr,
    markdown,
};
use crate::core::app::query;
use crate::core::app::tips::TIPS;

const OK: &str = "[ OK ]";

/// The area of the tip menu in the middle of `area`: 74 chars wide, as high as its lines.
pub(super) fn tips_rect(app: &App, t: &Theme, area: Rect) -> Rect {
    let w = 74.min(area.width);
    super::layers::centered(area, w, tips_lines(app, t, w).0.len() as u16 + 2)
}

/// The lines of the tip menu, `width` wide, and the text of its option.
fn tips_lines(app: &App, t: &Theme, width: u16) -> (Vec<Line<'static>>, String) {
    let mut lines: Vec<Line> = TIPS
        .iter()
        .flat_map(|tip| {
            markdown::wrap(
                vec![Span::styled(format!("• {tip}"), Style::new().fg(t.fg))],
                width.saturating_sub(4) as usize,
                "  ",
                "    ",
            )
        })
        .collect();
    let option = format!(
        "{} Do not show tips at start",
        if query::tips(app).view().off {
            "[x]"
        } else {
            "[ ]"
        }
    );
    lines.extend([
        Line::raw(""),
        Line::from(vec![
            Span::raw("  "),
            Span::styled(option.clone(), Style::new().fg(t.dim)),
        ]),
        Line::raw(""),
    ]);
    lines.push(Line::from(vec![
        Span::raw("  "),
        Span::styled(OK, Style::new().fg(t.bg).bg(t.ext.doc)),
    ]));
    (lines, option)
}

/// The tip menu in the area `r` of its layer: the tips, the option `Do not show tips at start`
/// and `[ OK ]`; both take a click.
pub(in crate::core) fn draw_tips(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, r: Rect) {
    let (lines, option) = tips_lines(app, t, r.width);
    let (rows, h) = (lines.len() as u16, r.height);
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .title(" tips ")
        .border_style(Style::new().fg(t.ext.doc))
        .style(Style::new().bg(t.panel));
    f.render_widget(Paragraph::new(lines).block(block), r);
    // On a screen too small for the whole menu, only `enter` closes it.
    let button = |y: u16, s: &str| Rect {
        x: r.x + 3,
        y,
        width: s.width() as u16,
        height: 1,
    };
    fr.tip_buttons =
        (h == rows + 2).then(|| (button(r.bottom() - 4, &option), button(r.bottom() - 2, OK)));
}
