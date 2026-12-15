//! The chips of the chat input on the screen, the chat tools under the input, and the chip window
//! (CLAUDE-48 to CLAUDE-53, TOOLS-1, TOOLS-10).
use super::{
    App, Block, Cache, Clear, Frame, Line, Modifier, Paragraph, Pass, Rect, Span, Style, Theme,
    UnicodeWidthStr, chip_styles, delta,
};
use crate::core::app::chip_keys::tools;
use crate::core::app::chips::{CLOSE, OPEN, chip_ranges};
use crate::core::app::{ChipView, info, overlays};
use crate::text::editor;
use ratatui::widgets::Padding;

/// How much of the color of the chip the background of the chip window takes (CLAUDE-49).
pub const CHIP_DIM: f32 = 0.3;

/// The place of each chip in the rows of the chat input that show in `area`; a row is a line of
/// the input and the chars `start..end` of it that show. A chip that the wrap cuts has a place in
/// each of its rows.
pub(crate) fn chip_rects(area: Rect, rows: &[(&str, usize, usize)]) -> Vec<(Rect, String)> {
    let width = |cs: &[char]| {
        cs.iter()
            .map(|c| {
                if *c == OPEN || *c == CLOSE {
                    1
                } else {
                    editor::char_width(*c)
                }
            })
            .sum::<usize>() as u16
    };
    let at = |(i, (line, start, end)): (usize, &(&str, usize, usize))| {
        let chars: Vec<char> = line.chars().collect();
        let piece = move |(a, b): (usize, usize)| {
            let (from, to) = (a.max(*start), b.min(*end));
            (from < to).then(|| {
                (
                    Rect {
                        x: area.x + width(&chars[*start..from]),
                        y: area.y + i as u16,
                        width: width(&chars[from..to]),
                        height: 1,
                    },
                    chars[a..b].iter().collect(),
                )
            })
        };
        chip_ranges(line)
            .into_iter()
            .filter_map(piece)
            .collect::<Vec<_>>()
    };
    rows.iter()
        .enumerate()
        .flat_map(at)
        .filter(|(r, _)| r.x < area.right())
        .collect()
}

/// The places of the chips of the transcript on the screen: the rows from `start` show in `body`.
pub(crate) fn transcript_chip_rects(
    chips: &[(usize, u16, u16, String)],
    body: Rect,
    start: usize,
) -> Vec<(Rect, String)> {
    let shown = |(row, ..): &&(usize, u16, u16, String)| {
        *row >= start && *row < start + body.height as usize
    };
    chips
        .iter()
        .filter(shown)
        .map(|(row, x, w, c)| {
            (
                Rect {
                    x: body.x + x,
                    y: body.y + (row - start) as u16,
                    width: *w,
                    height: 1,
                },
                c.clone(),
            )
        })
        .collect()
}

/// The tool `[x] open document` or `[ ] open document` under the chat input, in the color of the
/// cursor while the cursor is on it; its place for the mouse (TOOLS-1, TOOLS-10).
pub(crate) fn draw_doc_line(f: &mut Frame, app: &App, t: &Theme, area: Rect) -> Option<Rect> {
    let on = tools::doc_line(app)?;
    let (mark, color) = if on { ("[x]", t.acc) } else { ("[ ]", t.dim) };
    let text = if tools::cursor(app) == Some(0) {
        vec![Span::styled(
            format!("{mark} open document"),
            Style::new().fg(t.bg).bg(t.acc).add_modifier(Modifier::BOLD),
        )]
    } else {
        vec![
            Span::styled(mark, Style::new().fg(color)),
            Span::styled(
                " open document",
                Style::new().fg(if on { t.fg } else { t.dim }),
            ),
        ]
    };
    let r = Rect {
        x: area.x + 1,
        width: 17.min(area.width.saturating_sub(1)),
        height: 1,
        ..area
    };
    f.render_widget(Paragraph::new(Line::from(text)), r);
    Some(r)
}

const CLOSE_BUTTON: &str = " [ esc close ] ";
/// The cells of the top line that the label does not take: the corners, the close button, the
/// spaces around the label, and one cell between the label and the button.
const LABEL_GAP: usize = 2 + CLOSE_BUTTON.len() + 2 + 1;

/// The area of the chip window in the chat pane `chat`: its bottom right corner at the top right
/// corner of the chat input, as wide as its longest line up to the text column, as high as its
/// text up to the top of the transcript. None when the chat has no input or too few rows.
pub(super) fn chip_view_rect(app: &App, chat: Rect) -> Option<Rect> {
    let v = info::composer(app).view()?;
    let rows = super::chat_places(app, chat).rows?;
    let (input, top) = (rows.input, rows.body.y);
    let longest = v
        .widest
        .max(fit_label(&v.label, usize::MAX).width() + CLOSE_BUTTON.width() + 3);
    let inner = longest
        .min(usize::from(info::column_width(app)))
        .min(usize::from(input.right().saturating_sub(4)))
        .max(1) as u16;
    let room = input.y.saturating_sub(top);
    let h =
        (wrapped_rows(v, usize::from(inner), usize::from(room)) + 2).min(usize::from(room)) as u16;
    let w = inner + 4;
    (h >= 3).then(|| Rect {
        x: input.right() - w,
        y: input.y - h,
        width: w,
        height: h,
    })
}

/// The chip window in the area `r` of its layer.
pub(crate) fn draw_chip_view(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, r: Rect) {
    let Some(v) = info::composer(app).view().filter(|_| !r.is_empty()) else {
        return;
    };
    let close = CLOSE_BUTTON;
    let color = chip_styles(t)[v.style].bg.unwrap_or(t.acc2);
    let bg = delta::mix(t.panel, color, CHIP_DIM);
    let block = Block::bordered()
        .border_style(Style::new().fg(color))
        .style(Style::new().bg(bg).fg(t.fg))
        .padding(Padding::horizontal(1))
        .title_top(Line::from(Span::styled(
            format!(
                " {} ",
                fit_label(&v.label, usize::from(r.width).saturating_sub(LABEL_GAP))
            ),
            Style::new().fg(t.bg).bg(color),
        )))
        .title_top(Line::from(Span::styled(close, Style::new().fg(t.dim))).right_aligned());
    let (width, height) = (
        usize::from(r.width.saturating_sub(4)),
        usize::from(r.height.saturating_sub(2)),
    );
    // The rows of the window come wrapped from the scroll: a frame works in the size of the window,
    // not of its text (BUDGET-1, CLAUDE-50, W2R-1).
    let lines: Vec<Line> = v
        .shown(width, height)
        .map(|(l, dim)| {
            Line::styled(
                l.to_string(),
                Style::new().fg(if dim { t.dim } else { t.fg }),
            )
        })
        .collect();
    f.render_widget(Clear, r);
    f.render_widget(Paragraph::new(lines).block(block), r);
    fr.chip_view_rect = Some(r);
}

/// The label of the chip window in `cells` cells: its white space and its control chars show as
/// one space, and a label that is too long is cut with `…` in front of its count of lines, so that
/// the count shows (INTER-15, W2R-10).
fn fit_label(label: &str, cells: usize) -> String {
    let label = label
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if label.width() <= cells {
        return label;
    }
    let (head, tail) = match label.rfind(" · ") {
        Some(i) if label[i..].width() < cells => label.split_at(i),
        _ => (label.as_str(), ""),
    };
    let (room, mut used) = (cells.saturating_sub(tail.width() + 1), 0);
    let cut: String = head
        .chars()
        .take_while(|c| {
            used += unicode_width::UnicodeWidthChar::width(*c).unwrap_or(0);
            used <= room
        })
        .collect();
    format!("{cut}…{tail}")
}

/// The rows of the text of the window `v` at `width` cells, counted up to `most` (BUDGET-1).
fn wrapped_rows(v: &ChipView, width: usize, most: usize) -> usize {
    v.rows_at(0, 0, width).take(most).count()
}

/// The cells of the text of the chip window on the screen: its width and its height; None when
/// it has no place (CLAUDE-50).
pub(crate) fn chip_view_cells(app: &App) -> Option<(usize, usize)> {
    let lay = super::layout(app, Pass::Front);
    let r = lay
        .layers
        .iter()
        .find(|l| l.overlay == overlays::Overlay::ChipView)?
        .area;
    (!r.is_empty()).then(|| {
        (
            usize::from(r.width.saturating_sub(4)),
            usize::from(r.height.saturating_sub(2)),
        )
    })
}

#[cfg(test)]
#[path = "chip_view_tests.rs"]
mod tests;
