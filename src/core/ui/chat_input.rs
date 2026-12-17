//! The input of the chat pane: the text with its chips or its hint, and the suggestions of `@`
//! and `/`.
use super::{
    App, Block, Cache, Frame, Line, Modifier, Paragraph, Rect, Span, Style, Theme, UnicodeWidthStr,
    chip_rects, chip_spans_at, chip_styles,
};
use crate::core::app::chip_keys::tools;
use crate::core::app::query;
use crate::core::app::{AT_ROWS, AtPick, Slash, info};

/// The input box: the text with its chips, or the hint `hint` while it is empty. The cursor shows
/// while the input is `focused`.
pub(super) fn draw_input(
    f: &mut Frame,
    app: &App,
    fr: &mut Cache,
    t: &Theme,
    (input, focused, hint): (Rect, bool, Option<String>),
    (in_h, in_w): (u16, usize),
) {
    f.render_widget(Block::new().style(Style::new().bg(t.bg)), input);
    let box_in = Rect {
        x: input.x + 1,
        y: input.y + 1,
        width: input.width.saturating_sub(2),
        height: in_h,
    };
    // The cursor on a chat tool: the input shows no cursor (TOOLS-10).
    let typing = focused && tools::cursor(app).is_none();
    let mark = Span::styled("› ", Style::new().fg(if focused { t.acc } else { t.dim }));
    let text_area = Rect {
        x: box_in.x + 2,
        width: box_in.width.saturating_sub(2),
        ..box_in
    };
    if let Some(hint) = hint {
        let hint = fit_hint(hint, text_area.width as usize);
        f.render_widget(
            Paragraph::new(Line::from(vec![
                mark,
                Span::styled(hint, Style::new().fg(t.dim)),
            ])),
            Rect {
                height: 1,
                ..box_in
            },
        );
        if typing {
            f.set_cursor_position((text_area.x, text_area.y));
        }
        return;
    }
    let text = info::composer(app).input();
    let segs = text.segments(in_w);
    let (vrow, vx) = text.cursor_visual(&segs, in_w);
    let top = vrow.saturating_sub(in_h as usize - 1);
    let shown: Vec<(usize, usize, usize)> = segs
        .iter()
        .skip(top)
        .take(in_h as usize)
        .map(|sg| (sg.line, sg.start, sg.end))
        .collect();
    let rows: Vec<(&str, usize, usize)> = shown
        .iter()
        .map(|&(line, start, end)| (text.lines[line].as_str(), start, end))
        .collect();
    fr.chip_rects = chip_rects(text_area, &rows);
    f.render_widget(
        Paragraph::new(Line::from(mark)),
        Rect {
            height: 1,
            width: 2,
            ..box_in
        },
    );
    f.render_widget(Paragraph::new(input_lines(app, t, &shown)), text_area);
    if typing {
        f.set_cursor_position((
            text_area.x + (vx as u16).min(text_area.width.saturating_sub(1)),
            text_area.y + (vrow - top) as u16,
        ));
    }
}

/// The hint of the empty input, cut with `…` to `room` columns.
fn fit_hint(hint: String, room: usize) -> String {
    if hint.width() <= room {
        hint
    } else {
        hint.chars()
            .take(room.saturating_sub(1))
            .collect::<String>()
            + "…"
    }
}

/// The rows of the text of the input that show, each the part `start..end` of its line `line`,
/// with its chips; the chip in focus is lit.
fn input_lines(app: &App, t: &Theme, shown: &[(usize, usize, usize)]) -> Vec<Line<'static>> {
    let chip = chip_styles(t);
    let hot = info::composer(app).chip_in_focus();
    let gone = info::composer(app).gone(query::docs(app).library_view().absent);
    shown
        .iter()
        .map(|&(line, start, end)| {
            let text: String = info::composer(app).input().lines[line]
                .chars()
                .skip(start)
                .take(end - start)
                .collect();
            let hot = hot.filter(|(row, ..)| *row == line).map(|(_, a, b)| {
                (
                    a,
                    b,
                    Style::new().fg(t.bg).bg(t.acc).add_modifier(Modifier::BOLD),
                )
            });
            Line::from(chip_spans_at(
                &text,
                start,
                Style::new().fg(t.fg),
                chip,
                hot,
                &gone,
            ))
        })
        .collect()
}

/// The suggestions of `@` or of `/`, while one of them is open.
pub(super) fn draw_picks(f: &mut Frame, app: &App, t: &Theme, picks: Rect) {
    if let Some(p) = info::composer(app).at() {
        draw_at(f, t, picks, p);
    } else if info::composer(app).slash().open {
        draw_slash(f, t, picks, info::composer(app).slash());
    }
}

/// The file suggestions of `@`: 4 at a time, a page that follows the selection.
fn draw_at(f: &mut Frame, t: &Theme, area: Rect, p: &AtPick) {
    let dim = Style::new().fg(t.dim);
    if p.hits.is_empty() {
        f.render_widget(
            Paragraph::new(Line::styled(
                format!(
                    "  no {} matches @{}",
                    if p.templates { "template" } else { "file" },
                    p.query
                ),
                dim,
            )),
            area,
        );
        return;
    }
    let rows = AT_ROWS;
    let start = p.sel / rows * rows;
    let w = area.width as usize;
    let lines: Vec<Line> = p
        .hits
        .iter()
        .enumerate()
        .skip(start)
        .take(rows)
        .map(|(i, rel)| {
            let text = rel.display().to_string();
            let room = w.saturating_sub(4);
            let text = if text.width() > room {
                format!(
                    "…{}",
                    text.chars()
                        .rev()
                        .take(room.saturating_sub(1))
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect::<String>()
                )
            } else {
                text
            };
            let page = if i == start && p.hits.len() > rows {
                format!(" {}/{}", start / rows + 1, p.hits.len().div_ceil(rows))
            } else {
                String::new()
            };
            let line = Line::from(vec![
                Span::styled(if i == p.sel { "› " } else { "  " }, Style::new().fg(t.acc)),
                Span::styled(text, Style::new().fg(t.fg)),
                Span::styled(page, dim),
            ]);
            if i == p.sel {
                line.style(Style::new().bg(t.sel))
            } else {
                line
            }
        })
        .collect();
    f.render_widget(Paragraph::new(lines), area);
}

/// The slash commands of the agent that match: 4 at a time, a page that follows the selection.
fn draw_slash(f: &mut Frame, t: &Theme, area: Rect, s: &Slash) {
    let dim = Style::new().fg(t.dim);
    if s.hits.is_empty() {
        f.render_widget(
            Paragraph::new(Line::styled("  no command of the agent matches", dim)),
            area,
        );
        return;
    }
    let rows = AT_ROWS;
    let start = s.sel / rows * rows;
    let w = area.width as usize;
    let lines: Vec<Line> = s
        .hits
        .iter()
        .enumerate()
        .skip(start)
        .take(rows)
        .map(|(i, c)| {
            let name = format!("/{}", c.name);
            let about: String = c
                .description
                .chars()
                .take(w.saturating_sub(name.width() + 6))
                .collect();
            let line = Line::from(vec![
                Span::styled(if i == s.sel { "› " } else { "  " }, Style::new().fg(t.acc)),
                Span::styled(name, Style::new().fg(t.fg)),
                Span::styled(format!("  {about}"), dim),
            ]);
            if i == s.sel {
                line.style(Style::new().bg(t.sel))
            } else {
                line
            }
        })
        .collect();
    f.render_widget(Paragraph::new(lines), area);
}
