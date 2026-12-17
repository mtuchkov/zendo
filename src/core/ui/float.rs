//! The new note in a float: the screen behind in dim colors, without key hints, and the float over
//! the note pane (FLOAT-2, FLOAT-6 to FLOAT-9).
use super::{
    App, Block, Cache, Clear, Focus, Frame, Line, Paragraph, Pass, Rect, ScreenLayout, Span, Style,
    Theme, UnicodeWidthStr, draw_selection, draw_write,
};
use crate::core::app::query;
use crate::core::app::{branch, info};
use crate::keys::Pane;
use crate::text::editor;
use ratatui::layout::Margin;
use ratatui::widgets;
use std::iter;

/// The margin of the float on each side of the text column (FLOAT-8).
const MARGIN: u16 = 4;

/// The float over the screen behind it, which is drawn already with the state of that screen.
pub(crate) fn draw_float(f: &mut Frame, app: &App, fr: &mut Cache) {
    let pass = fr.pass;
    let Some(r) = query::docs(app)
        .writer()
        .seen(pass)
        .float()
        .map(|float| float.rect)
    else {
        return;
    };
    let t = *info::theme(app);
    let area = f.area();
    dim(f, &t, area);
    fr.cover();
    fr.float = Some(r);
    f.render_widget(Clear, r);
    // The float has a background of its own (FLOAT-16).
    let t = t.on_float();
    f.render_widget(
        Block::bordered()
            .border_style(Style::new().fg(t.line))
            .style(Style::new().bg(t.bg).fg(t.fg)),
        r,
    );
    let inner = r.inner(Margin::new(1, 1));
    let Some(text) = float_text_area(r) else {
        return;
    };
    draw_float_top(f, app, pass, &t, Rect { height: 1, ..inner });
    f.render_widget(
        Paragraph::new("─".repeat(inner.width as usize)).style(Style::new().fg(t.line)),
        Rect {
            y: inner.y + 1,
            height: 1,
            ..inner
        },
    );
    // PROFILE-16: with the notes off, the error in red in place of the note.
    if let Some(error) = query::docs(app)
        .writer()
        .seen(pass)
        .float()
        .and_then(|fl| fl.error.clone())
    {
        let shown = Paragraph::new(error)
            .wrap(widgets::Wrap { trim: false })
            .style(Style::new().fg(t.del));
        f.render_widget(shown, text);
        return;
    }
    draw_write(f, app, fr, &t, text);
    draw_selection(f, app, fr, &t);
}

/// The screen behind the float: one dim color, and no key hints in the status bar (FLOAT-2).
fn dim(f: &mut Frame, t: &Theme, area: Rect) {
    let buf = f.buffer_mut();
    for (x, y) in
        (area.top()..area.bottom()).flat_map(|y| (area.left()..area.right()).map(move |x| (x, y)))
    {
        let c = &mut buf[(x, y)];
        c.set_fg(t.line).set_bg(t.bg);
        if y + 1 == area.bottom() {
            c.set_symbol(" ");
        }
    }
}

/// The float: the text column and its margins wide, the screen less one row at the top and at the
/// bottom high, over the note pane; at the center of the screen when the note pane is narrower
/// (FLOAT-8, FLOAT-9).
/// `behind` is the layout of the screen behind the float.
pub fn float_rect(app: &App, behind: &ScreenLayout) -> Rect {
    let area = behind.area;
    let w = (info::column_width(app) + 2 * MARGIN + 2).min(area.width.saturating_sub(2));
    let over = behind
        .panes()
        .iter()
        .find(|(p, r)| *p == Focus::Note && r.width >= w)
        .map_or(area, |(_, r)| *r);
    Rect {
        x: over.x + (over.width - w) / 2,
        y: area.y + 1,
        width: w,
        height: area.height.saturating_sub(2),
    }
}

/// The area of the text in a float: under its top line and its rule. None for a float that is
/// too low for text.
pub(crate) fn float_text_area(float: Rect) -> Option<Rect> {
    let inner = float.inner(Margin::new(1, 1));
    (inner.height >= 3).then(|| Rect {
        y: inner.y + 2,
        height: inner.height - 2,
        ..inner
    })
}

/// The top line of the float: the path of the note, or the notes folder and `new note` before the
/// first save; the branch of the note (FILES-62) and the key that closes the float (FLOAT-6).
fn draw_float_top(f: &mut Frame, app: &App, pass: Pass, t: &Theme, area: Rect) {
    let path = match query::docs(app).writer().seen(pass).path() {
        Some(p) => info::rel(app, p),
        None => format!("{}/new note", info::rel(app, &query::cfg(app).notes_dir)),
    };
    let esc = app.keys.first(Pane::Write, "done");
    let mut right = vec![
        Span::styled("[ ", Style::new().fg(t.dim)),
        Span::styled(esc, Style::new().fg(t.bg).bg(t.fg)),
        Span::styled(" close ]", Style::new().fg(t.dim)),
    ];
    if let Some(b) = branch::doc_branch(app, pass) {
        right.insert(0, Span::styled(format!("{b}  "), Style::new().fg(t.dim)));
    }
    let rw: u16 = right.iter().map(|s| s.content.width() as u16).sum();
    let x = area.right().saturating_sub(rw + 2).max(area.x);
    // Two spaces before the path and between the path and the branch (FLOAT-24).
    let room = usize::from(x - area.x).saturating_sub(4);
    f.render_widget(
        Paragraph::new(Line::styled(
            format!("  {}", fit_head(&path, room)),
            Style::new().fg(t.dim),
        )),
        Rect {
            width: x - area.x,
            ..area
        },
    );
    f.render_widget(
        Paragraph::new(Line::from(right)),
        Rect {
            x,
            width: area.right() - x,
            ..area
        },
    );
}

/// The text in `width` columns: when it is longer, its first chars go, and `…` stands in their
/// place (FLOAT-24).
fn fit_head(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    let mut w = 1;
    let tail: Vec<char> = text
        .chars()
        .rev()
        .take_while(|c| {
            w += editor::char_width(*c);
            w <= width
        })
        .collect();
    iter::once('…')
        .chain(tail.into_iter().rev())
        .filter(|_| width > 0)
        .collect()
}

/// The date and the time when the user opened the float, under the title (FLOAT-7).
pub(crate) fn float_date(app: &App, pass: Pass, t: &Theme) -> Vec<Line<'static>> {
    let Some(fl) = query::docs(app).writer().seen(pass).float() else {
        return Vec::new();
    };
    vec![
        Line::styled(float_date_label(fl.opened), Style::new().fg(t.dim)),
        Line::raw(""),
    ]
}

/// The text of the line of the date of the float (FLOAT-7), where `[ → spec ]` stands (SPEC-6).
pub(crate) fn float_date_label(opened: chrono::DateTime<chrono::Local>) -> String {
    opened.format("%a %-d %b · %H:%M").to_string()
}
