//! The question of a backup that waits (WRITE-18 to WRITE-20): its words, the list of each change
//! of the backup that the file loses, which scrolls, what the agent says about them, the button
//! that asks the agent to explain them, and the two answers. It fits the screen: the answers
//! always show, the words get their rows first, the list its first row and the row that counts the
//! rest, the explanation and the button a row each, the list its first change, and the explanation
//! and the rest of the list the rows that are left (S74-9). The button shows only where a click
//! leaves the explanation its row (A7R-30).
use super::{
    App, Block, Clear, Color, Frame, Line, Paragraph, Rect, Span, Style, Theme, UnicodeWidthStr,
    markdown,
};
use crate::core::app::query;
use crate::core::app::{conflict, info};
use crate::core::shared::backup;
use crate::core::shared::backup::LostRow as Row;

/// The widest the question gets.
const WIDTH: u16 = 72;
/// The button that asks the agent to explain the lost changes (WRITE-20).
const EXPLAIN: &str = "[ explain the lost changes ]";
/// The rows of the list that show first: the line of a change, its lost line, its line of the
/// file, and the row that counts the rest (S77-2).
const LIST_FIRST: usize = 4;

/// The rows of `text`, `width` wide, in `color`; with `fill`, a token wider than a row starts on
/// the row that it comes to (A7R-41).
fn wrapped(width: u16, text: &str, color: Color, fill: bool) -> Vec<Line<'static>> {
    let wrap = if fill {
        markdown::wrap_filled
    } else {
        markdown::wrap_with
    };
    let rows = wrap(
        vec![(text.to_string(), Style::new().fg(color))],
        width.saturating_sub(4) as usize,
        "  ",
        "  ",
    );
    rows.into_iter()
        .map(|row| {
            Line::from(
                row.into_iter()
                    .map(|(text, style)| Span::styled(text, style))
                    .collect::<Vec<_>>(),
            )
        })
        .collect()
}

/// The rows of the words of the question and of the explanation, `width` wide.
fn texts(app: &App, t: &Theme, width: u16) -> (Vec<Line<'static>>, Vec<Line<'static>>) {
    let words = wrapped(width, &conflict::question(app).1, t.fg, false);
    // One cell stays free for the "…" of a cut. The explanation can get one row: a long token of
    // the answer, as Chinese text is, starts on the row of the name.
    let explanation = conflict::explanation(app)
        .map(|text| wrapped(width.saturating_sub(1), &text, t.ext.doc, true));
    (words, explanation.unwrap_or_default())
}

/// The rows that the question wants: its words, its list, `explanation` rows of explanation,
/// `button` rows of the button, its answers and its borders.
fn want(words: usize, n: usize, explanation: usize, button: bool) -> usize {
    let list = if n == 0 { 0 } else { n + 1 };
    let explanation = if explanation == 0 { 0 } else { explanation + 1 };
    words + list + explanation + usize::from(button) + 4
}

/// The question in `area` offers the button: after a click, the first row of the explanation is
/// free, so that its words always show, and after a failure also the button that asks again
/// (A7R-30, FAIL-1).
fn offers(app: &App, t: &Theme, area: Rect) -> bool {
    let view = query::docs(app).conflicts_view();
    if !view.can_explain {
        return false;
    }
    let n = view.rows.len();
    let words = texts(app, t, WIDTH.min(area.width)).0.len();
    let inside = want(words, n, 1, true)
        .min(area.height as usize)
        .saturating_sub(2);
    let failed = split(words, inside, n, 1, true);
    failed.explanation > 0 && failed.button
}

/// The area of the question in the middle of `area`: as high as its words, its list, its
/// explanation, its button and its answers, at most the screen.
pub(super) fn conflict_rect(app: &App, t: &Theme, area: Rect) -> Rect {
    let w = WIDTH.min(area.width);
    let (words, explanation) = texts(app, t, w);
    let n = query::docs(app).conflicts_view().rows.len();
    let want = want(words.len(), n, explanation.len(), offers(app, t, area));
    super::layers::centered(area, w, (want as u16).min(area.height))
}

/// The rows of a question whose inside is `height` rows high.
#[derive(Debug, PartialEq, Eq)]
struct Split {
    /// The rows of the words that show.
    words: usize,
    /// The rows of the list that show, after a blank row.
    list: usize,
    /// The rows of the explanation that show, after a blank row.
    explanation: usize,
    /// The button that asks to explain the lost changes shows, over the answers.
    button: bool,
}

/// The rows of a question whose inside is `height` rows high, with `words` rows of words, `n`
/// rows of the list and `told` rows of the explanation (S77-5): the answers and a blank row
/// before them stay; the words get their rows first, the list, after a blank row, the rows that
/// are left, at least one. Over two rows of the list, the explanation gets its first row after a
/// blank row, before the button that `explain` wants; the explanation takes more rows over the
/// first change of the list (WRITE-20, A7R-30).
fn split(words: usize, height: usize, n: usize, told: usize, explain: bool) -> Split {
    let room = height.saturating_sub(2);
    if n == 0 {
        return Split {
            words: words.min(room),
            list: 0,
            explanation: 0,
            button: false,
        };
    }
    let kept = words.min(room.saturating_sub(2));
    let left = room.saturating_sub(kept + 1);
    // The list keeps two rows: a row of the list and the row that counts the rest (S77-2).
    let two = n.min(2);
    // The first row of the explanation, after a blank row, comes before the button.
    let button = explain && left > two + if told > 0 { 2 } else { 0 };
    let left = left - usize::from(button);
    let first = usize::from(told > 0 && left >= two + 2);
    let more = left.saturating_sub(n.min(LIST_FIRST) + 1);
    let explanation = told.min(more.max(first));
    let list = (left - explanation - usize::from(explanation > 0)).min(n);
    Split {
        words: kept,
        list,
        explanation,
        button,
    }
}

/// The rows of the question on the screen as it is now.
fn split_now(app: &App, t: &Theme, r: Rect) -> Split {
    let n = query::docs(app).conflicts_view().rows.len();
    let (words, explanation) = texts(app, t, r.width);
    let screen = Rect::new(0, 0, query::screen(app).width, query::screen(app).height);
    split(
        words.len(),
        r.height.saturating_sub(2) as usize,
        n,
        explanation.len(),
        offers(app, t, screen),
    )
}

/// The rows of the list of the question on the screen as it is now, for the keys that move it
/// (S77-1, S77-3).
pub(in crate::core) fn conflict_list_room(app: &App) -> usize {
    let t = *info::theme(app);
    split_now(
        app,
        &t,
        conflict_rect(
            app,
            &t,
            Rect::new(0, 0, query::screen(app).width, query::screen(app).height),
        ),
    )
    .list
}

/// The question in the area `r`; the rects of the two answers, and of the button that asks the
/// agent to explain the lost changes when it shows (WRITE-20).
pub(super) fn draw_conflict(
    f: &mut Frame,
    app: &App,
    t: &Theme,
    r: Rect,
) -> (Option<(Rect, Rect)>, Option<Rect>) {
    let keep = conflict::question(app).0;
    let (yes, no) = super::overlay_keys::answers(app, &keep, "keep the file");
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .title(" two versions ")
        .border_style(Style::new().fg(t.ext.doc))
        .style(Style::new().bg(t.panel));
    let inner = block.inner(r);
    f.render_widget(block, r);
    let view = query::docs(app).conflicts_view();
    let (mut lines, explanation) = texts(app, t, r.width);
    let split = split_now(app, t, r);
    lines.truncate(split.words);
    if split.list > 0 {
        lines.push(Line::raw(""));
        lines.extend(list(
            t,
            &view.rows,
            split.list,
            view.scroll,
            inner.width.saturating_sub(4) as usize,
        ));
    }
    if split.explanation > 0 {
        lines.push(Line::raw(""));
        lines.extend(fitted(explanation, split.explanation, t.ext.doc));
    }
    f.render_widget(Paragraph::new(lines), inner);
    let y = inner.bottom().saturating_sub(1);
    let x = inner.x + 2;
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(yes.clone(), Style::new().fg(t.ext.doc)),
            Span::raw("   "),
            Span::styled(no.clone(), Style::new().fg(t.dim)),
        ])),
        Rect {
            x,
            y,
            width: inner.width.saturating_sub(2),
            height: 1,
        },
    );
    let button = |x: u16, y: u16, s: &str| Rect {
        x,
        y,
        width: (s.width() as u16).min(inner.right().saturating_sub(x)),
        height: 1,
    };
    let explain = split
        .button
        .then(|| button(x, y.saturating_sub(1), EXPLAIN));
    if let Some(b) = explain {
        f.render_widget(
            Paragraph::new(Span::styled(EXPLAIN, Style::new().fg(t.ext.doc))),
            b,
        );
    }
    (
        Some((
            button(x, y, &yes),
            button(x + yes.width() as u16 + 3, y, &no),
        )),
        explain,
    )
}

/// The first `room` rows of `lines`; a cut ends the last row with "…" (S77-4).
fn fitted(mut lines: Vec<Line<'static>>, room: usize, color: Color) -> Vec<Line<'static>> {
    if lines.len() > room {
        lines.truncate(room);
        lines
            .last_mut()
            .into_iter()
            .for_each(|line| line.spans.push(Span::styled("…", Style::new().fg(color))));
    }
    lines
}

/// The rows of the list that show in `room` rows from `scroll`, each cut to `width` cells, with
/// the rows of more that count the rows that do not show (S77-2).
fn list(
    t: &Theme,
    rows: &[(Row, String)],
    room: usize,
    scroll: usize,
    width: usize,
) -> Vec<Line<'static>> {
    let w = backup::window(rows.len(), room, scroll);
    let style = |row: Row| {
        Style::new().fg(match row {
            Row::At => t.dim,
            Row::Lost => t.del,
            Row::File => t.add,
        })
    };
    let line =
        |text: String, style: Style| Line::from(vec![Span::raw("  "), Span::styled(text, style)]);
    let more = |n: usize, before: &str, after: &str| {
        line(
            format!(
                "{before} {n} {} {after}",
                if n == 1 { "row" } else { "rows" }
            )
            .trim_end()
            .to_string(),
            Style::new().fg(t.dim),
        )
    };
    let above = w.above.then(|| more(w.start, "↑", "above"));
    let below = w
        .below
        .then(|| more(rows.len() - w.start - w.len, "↓", "more"));
    let shown = rows[w.start..w.start + w.len]
        .iter()
        .map(|(row, text)| line(cut(text, width), style(*row)));
    above.into_iter().chain(shown).chain(below).collect()
}

/// `text` cut to `width` cells, with "…" at the cut (S77-4).
fn cut(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    let mut used = 0;
    let kept: String = text
        .chars()
        .take_while(|c| {
            used += unicode_width::UnicodeWidthChar::width(*c).unwrap_or(0);
            used < width
        })
        .collect();
    format!("{kept}…")
}
