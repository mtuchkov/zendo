//! The delta pane.
use super::*;

/// The changes of the open document against its base, as rows at a width.
pub struct DeltaRows {
    pub added: usize,
    pub removed: usize,
    /// None: no change.
    pub lines: Option<Vec<Line<'static>>>,
}

/// Where the parts of the delta pane are in its area, and its rows: the same for `update`, which
/// keeps the scroll in the rows, and for the draw (LAYOUT-2).
pub struct DeltaPlan {
    pub inner: Rect,
    pub head: Rect,
    pub sub: Rect,
    pub body: Rect,
    /// What the delta compares with.
    pub label: String,
    pub shown: std::rc::Rc<DeltaRows>,
}

impl DeltaPlan {
    /// The last first row of the view.
    pub fn max(&self) -> usize {
        self.shown.lines.as_ref().map_or(0, |lines| lines.len().saturating_sub(self.body.height as usize))
    }
}

pub fn delta_plan(app: &App, pass: Pass, area: Rect) -> DeltaPlan {
    let width = area.width.saturating_sub(4).min(110);
    let inner = Rect { x: area.x + (area.width - width) / 2, y: area.y, width, height: area.height };
    let [head, sub, _, body] = Layout::vertical([Constraint::Length(1), Constraint::Length(1), Constraint::Length(1), Constraint::Min(1)]).areas(inner);
    let (label, old) = crate::core::work::delta_base(app, pass);
    let new = crate::core::work::note_text(app, pass).unwrap_or_default();
    let (w, t) = (inner.width as usize, crate::core::app::info::theme(app));
    // The diff and its rows are in the cache of the view under the hash of the two texts (VIEW-6).
    let shown = memo::memo("delta-rows", memo::stamp((&old, &new, w, t)), old.len() + new.len(), || {
        let d = delta::compute(&old, &new, 2);
        DeltaRows { added: d.added, removed: d.removed, lines: (!d.is_empty()).then(|| delta::render(&d, w, t)) }
    });
    DeltaPlan { inner, head, sub, body, label, shown }
}

pub(crate) fn draw_delta(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    let pass = fr.pass;
    // A thin rule separates the delta from the pane on its left.
    if area.x > 0 {
        let rule: Vec<Line> = (0..area.height).map(|_| Line::styled("│", Style::new().fg(t.line))).collect();
        f.render_widget(Paragraph::new(rule), Rect { width: 1, ..area });
    }
    let plan = delta_plan(app, pass, area);
    let (head, sub, body, label) = (plan.head, plan.sub, plan.body, plan.label.as_str());
    let w = plan.inner.width as usize;
    let dim = Style::new().fg(t.dim);
    let focused = app.focus == Focus::Delta;

    let name = app.docs.files().current().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    f.render_widget(Paragraph::new(Line::styled(name, Style::new().fg(t.fg).add_modifier(Modifier::BOLD))), head);
    let ask = format!("{} ask", app.keys.first(crate::keys::Pane::Delta, "ask"));
    f.render_widget(Paragraph::new(Line::styled(ask.clone(), Style::new().fg(if focused { t.acc } else { t.dim }))), Rect { x: head.right().saturating_sub(ask.width() as u16), width: ask.width() as u16, ..head });

    let stats = format!(" · +{} −{}", plan.shown.added, plan.shown.removed);
    let base_btn = format!("{} {}", app.keys.first(crate::keys::Pane::Delta, "base"), if app.docs.work().base() == crate::core::app::Base::LastVisit { "vs HEAD" } else { "vs last visit" });
    let room = w.saturating_sub(base_btn.width() + 1);
    let mut sub_text = format!("{label}{stats}");
    if sub_text.width() > room {
        sub_text = sub_text.chars().take(room.saturating_sub(1)).collect::<String>() + "…";
    }
    f.render_widget(Paragraph::new(Line::styled(sub_text, dim)), sub);
    f.render_widget(Paragraph::new(Line::styled(base_btn.clone(), dim)), Rect { x: sub.right().saturating_sub(base_btn.width() as u16), width: base_btn.width() as u16, ..sub });

    fr.regions.push((Region::Delta, body));
    let Some(lines) = &plan.shown.lines else {
        let msg = vec![
            Line::styled(format!("No changes {label}."), Style::new().fg(t.fg)),
            Line::raw(""),
            Line::styled("b compares with the other base.", dim),
        ];
        return f.render_widget(Paragraph::new(msg), body);
    };
    // `update` kept the scroll in the rows (LAYOUT-3).
    let start = app.docs.work().delta_scroll().min(plan.max());
    let view: Vec<Line> = lines.iter().skip(start).take(body.height as usize).cloned().collect();
    f.render_widget(Paragraph::new(view), body);
}
