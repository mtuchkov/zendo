//! The delta pane.
use super::{
    App, Cache, Constraint, Focus, Frame, Layout, Line, Modifier, Paragraph, Rect, Region, Style,
    Theme, UnicodeWidthStr,
};
use crate::core::app::query;
use crate::core::app::work;
use crate::keys::Pane;
use std::path::Path;

/// Where the parts of the delta pane are in its area, and the diff that it shows: the same for
/// `update`, which keeps the scroll in the rows, and for the draw (LAYOUT-2). The diff is the last
/// one of the document that came into the cache of the view (VIEW-7): the model has its key and the
/// number of its rows, and the draw takes its rows from the cache (VIEW-4).
pub struct DeltaPlan {
    pub inner: Rect,
    pub head: Rect,
    pub sub: Rect,
    pub body: Rect,
    /// The key of the diff that the pane shows; none: no diff came yet.
    pub key: Option<u64>,
    /// The rows of the diff; none: no diff, or no change.
    pub rows: Option<usize>,
}

impl DeltaPlan {
    /// The last first row of the view.
    pub fn max(&self) -> usize {
        self.rows
            .map_or(0, |rows| rows.saturating_sub(self.body.height as usize))
    }
}

pub fn delta_plan(app: &App, area: Rect) -> DeltaPlan {
    let width = area.width.saturating_sub(4).min(110);
    let inner = Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y,
        width,
        height: area.height,
    };
    let [head, sub, _, body] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
    ])
    .areas(inner);
    let path = query::docs(app)
        .library_view()
        .current
        .map_or(Path::new(""), |p| p.as_path());
    let diffed = query::docs(app).delta_diff(path);
    DeltaPlan {
        inner,
        head,
        sub,
        body,
        key: diffed.map(|(key, _)| key),
        rows: diffed.and_then(|(_, rows)| rows),
    }
}

pub(in crate::core) fn draw_delta(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    // A thin rule separates the delta from the pane on its left.
    if area.x > 0 {
        let rule: Vec<Line> = (0..area.height)
            .map(|_| Line::styled("│", Style::new().fg(t.line)))
            .collect();
        f.render_widget(Paragraph::new(rule), Rect { width: 1, ..area });
    }
    let plan = delta_plan(app, area);
    let (head, sub, body) = (plan.head, plan.sub, plan.body);
    let w = plan.inner.width as usize;
    let dim = Style::new().fg(t.dim);
    draw_delta_head(f, app, t, head);

    // The diff of the cache: until the first one comes, the label of the model and no rows.
    let diff = plan.key.and_then(|key| fr.decor().diff(key));
    let label = diff.map_or_else(|| work::delta_label(app).0, |d| d.label.clone());
    let stats = diff
        .map(|d| format!(" · +{} −{}", d.added, d.removed))
        .unwrap_or_default();
    draw_delta_base(f, app, t, sub, (format!("{label}{stats}"), w));

    fr.regions.push((Region::Delta, body));
    let Some(diff) = diff else { return };
    let Some(rows) = &diff.rows else {
        let msg = vec![
            Line::styled(format!("No changes {label}."), Style::new().fg(t.fg)),
            Line::raw(""),
            Line::styled("b compares with the other base.", dim),
        ];
        return f.render_widget(Paragraph::new(msg), body);
    };
    // `update` kept the scroll in the rows (LAYOUT-3); only the rows that show get the colors of
    // the theme.
    let start = query::docs(app)
        .work_view()
        .scroll
        .min(rows.len().saturating_sub(body.height as usize));
    let view: Vec<Line> = rows
        .iter()
        .skip(start)
        .take(body.height as usize)
        .map(|row| row.line(t))
        .collect();
    f.render_widget(Paragraph::new(view), body);
}

/// The head of the delta: the name of the file, and the key that asks about the delta, lit while
/// the delta has the focus.
fn draw_delta_head(f: &mut Frame, app: &App, t: &Theme, head: Rect) {
    let focused = query::focus(app) == Focus::Delta;
    let name = query::docs(app)
        .library_view()
        .current
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    f.render_widget(
        Paragraph::new(Line::styled(
            name,
            Style::new().fg(t.fg).add_modifier(Modifier::BOLD),
        )),
        head,
    );
    let ask = format!("{} ask", query::key_text(app, Pane::Delta, "ask"));
    f.render_widget(
        Paragraph::new(Line::styled(
            ask.clone(),
            Style::new().fg(if focused { t.acc } else { t.dim }),
        )),
        Rect {
            x: head.right().saturating_sub(ask.width() as u16),
            width: ask.width() as u16,
            ..head
        },
    );
}

/// The row under the head: the base of the diff with its counts, cut to the `w` columns that the
/// button of the next base leaves, and that button.
fn draw_delta_base(
    f: &mut Frame,
    app: &App,
    t: &Theme,
    sub: Rect,
    (mut sub_text, w): (String, usize),
) {
    let dim = Style::new().fg(t.dim);
    // WORK-15: the label names the base of now; the button names the next one.
    let base_btn = format!(
        "{} vs {}",
        query::key_text(app, Pane::Delta, "base"),
        query::docs(app).work_view().next.name()
    );
    let room = w.saturating_sub(base_btn.width() + 1);
    if sub_text.width() > room {
        sub_text = sub_text
            .chars()
            .take(room.saturating_sub(1))
            .collect::<String>()
            + "…";
    }
    f.render_widget(Paragraph::new(Line::styled(sub_text, dim)), sub);
    f.render_widget(
        Paragraph::new(Line::styled(base_btn.clone(), dim)),
        Rect {
            x: sub.right().saturating_sub(base_btn.width() as u16),
            width: base_btn.width() as u16,
            ..sub
        },
    );
}
