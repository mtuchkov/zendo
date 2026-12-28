//! The input of the chat pane: the text with its chips or its hint, and the suggestions of `@`
//! and `/`.
use super::{
    App, Block, Cache, Frame, Line, Modifier, Paragraph, Rect, Span, Style, Theme, UnicodeWidthStr,
    chip_rects, chip_spans_at, chip_styles,
};
use crate::core::app::chip_keys::tools;
use crate::core::app::query;
use crate::core::app::side_info;
use crate::core::shared::input_view::{AT_ROWS, InputView, Picks};
use crate::core::shared::paint::selection_bg;
use std::path::PathBuf;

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
    let absent = query::docs(app).library_view().absent;
    let view =
        query::agent(app).input_view(side_info::input_slot(app), in_w, in_h as usize, absent);
    let rows: Vec<(&str, usize, usize)> = view
        .rows
        .iter()
        .map(|&(line, start, end)| (view.lines[&line].as_str(), start, end))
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
    f.render_widget(Paragraph::new(input_lines(t, &view)), text_area);
    if typing {
        let (row, x) = view.cursor;
        f.set_cursor_position((
            text_area.x + (x as u16).min(text_area.width.saturating_sub(1)),
            text_area.y + row as u16,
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
fn input_lines(t: &Theme, view: &InputView) -> Vec<Line<'static>> {
    let chip = chip_styles(t);
    let (hot, gone) = (view.hot, &view.gone);
    view.rows
        .iter()
        .map(|&(line, start, end)| {
            let text: String = view.lines[&line]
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
            let spans = chip_spans_at(&text, start, Style::new().fg(t.fg), chip, hot, gone);
            // The selection shows in the selection color of the text (CLAUDE-86).
            Line::from(match row_selection(view.selection, (line, start, end)) {
                Some(range) => super::field::lit(spans, range, selection_bg(t, false)),
                None => spans,
            })
        })
        .collect()
}

/// The chars of the row `start..end` of the line `line` that the selection `sel` holds, counted
/// from the start of the row.
fn row_selection(
    sel: Option<((usize, usize), (usize, usize))>,
    (line, start, end): (usize, usize, usize),
) -> Option<(usize, usize)> {
    let ((r1, c1), (r2, c2)) = sel.filter(|((r1, _), (r2, _))| (*r1..=*r2).contains(&line))?;
    let from = if line == r1 { c1 } else { 0 }.max(start);
    let to = if line == r2 { c2 } else { end }.min(end);
    (from < to).then(|| (from - start, to - start))
}

/// The suggestions of `@` or of `/`, while one of them is open.
pub(super) fn draw_picks(f: &mut Frame, app: &App, t: &Theme, picks: Rect) {
    match query::agent(app).picks(side_info::input_slot(app)) {
        Some(Picks::At {
            query,
            templates,
            hits,
            sel,
            first,
            total,
        }) => {
            draw_at(f, t, picks, (&query, templates), (&hits, sel, first, total));
        }
        Some(Picks::Slash {
            hits,
            sel,
            first,
            total,
        }) => draw_slash(f, t, picks, (&hits, sel, first, total)),
        None => {}
    }
}

/// The file suggestions of `@query`, or of the templates: 4 at a time, the page `hits` of the
/// selection `sel`, whose first hit is the hit `start` of `total`.
fn draw_at(
    f: &mut Frame,
    t: &Theme,
    area: Rect,
    (query, templates): (&str, bool),
    (hits, sel, start, total): (&[PathBuf], usize, usize, usize),
) {
    let dim = Style::new().fg(t.dim);
    if total == 0 {
        f.render_widget(
            Paragraph::new(Line::styled(
                format!(
                    "  no {} matches @{}",
                    if templates { "template" } else { "file" },
                    query
                ),
                dim,
            )),
            area,
        );
        return;
    }
    let rows = AT_ROWS;
    let w = area.width as usize;
    let lines: Vec<Line> = hits
        .iter()
        .enumerate()
        .map(|(k, rel)| (start + k, rel))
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
            let page = if i == start && total > rows {
                format!(" {}/{}", start / rows + 1, total.div_ceil(rows))
            } else {
                String::new()
            };
            let line = Line::from(vec![
                Span::styled(if i == sel { "› " } else { "  " }, Style::new().fg(t.acc)),
                Span::styled(text, Style::new().fg(t.fg)),
                Span::styled(page, dim),
            ]);
            if i == sel {
                line.style(Style::new().bg(t.sel))
            } else {
                line
            }
        })
        .collect();
    f.render_widget(Paragraph::new(lines), area);
}

/// The slash commands of the agent that match, each its name and its description: 4 at a time,
/// the page `hits` of the selection `sel`, whose first hit is the hit `start` of `total`.
fn draw_slash(
    f: &mut Frame,
    t: &Theme,
    area: Rect,
    (hits, sel, start, total): (&[(String, String)], usize, usize, usize),
) {
    let dim = Style::new().fg(t.dim);
    if total == 0 {
        f.render_widget(
            Paragraph::new(Line::styled("  no command of the agent matches", dim)),
            area,
        );
        return;
    }
    let w = area.width as usize;
    let lines: Vec<Line> = hits
        .iter()
        .enumerate()
        .map(|(k, hit)| (start + k, hit))
        .map(|(i, (name, description))| {
            let name = format!("/{name}");
            let about: String = description
                .chars()
                .take(w.saturating_sub(name.width() + 6))
                .collect();
            let line = Line::from(vec![
                Span::styled(if i == sel { "› " } else { "  " }, Style::new().fg(t.acc)),
                Span::styled(name, Style::new().fg(t.fg)),
                Span::styled(format!("  {about}"), dim),
            ]);
            if i == sel {
                line.style(Style::new().bg(t.sel))
            } else {
                line
            }
        })
        .collect();
    f.render_widget(Paragraph::new(lines), area);
}
