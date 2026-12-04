//! The row of tabs over the note pane, in the row under the top line (docs/zendo/panes/tabs.md:
//! TABS-5, TABS-6, TABS-12; ADR 0031).
use super::*;
use crate::setup::doc_tabs::Tabs;

/// The mark at an end of the row that has more tabs, with its space.
const MARK: u16 = 2;

/// The tabs that show, `from..to`: the active tab and as many tabs around it as fit with the marks
/// of the ends that have more (TABS-12).
pub(crate) fn window(widths: &[u16], active: usize, width: u16) -> (usize, usize) {
    let n = widths.len();
    let fits = |(a, b): (usize, usize)| {
        let marks = if a > 0 { MARK } else { 0 } + if b < n { MARK } else { 0 };
        widths[a..b].iter().sum::<u16>() + marks <= width
    };
    let mut w = (active.min(n.saturating_sub(1)), (active + 1).min(n));
    loop {
        let wider = [(w.0, w.1 + 1), (w.0.wrapping_sub(1), w.1)].into_iter().find(|&(a, b)| a < b && b <= n && fits((a, b)));
        match wider {
            Some(next) => w = next,
            None => return w,
        }
    }
}

/// Draw the tabs of the active session over the note pane, and keep their places for a click. One
/// tab shows only when it is outside: the top line names the document (TABS-5).
pub(crate) fn draw_tabs(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, row: Rect) {
    fr.tab_buttons.clear();
    let note = fr.pane_rects.iter().find(|(p, _)| *p == Focus::Note).map(|(_, r)| *r);
    let shows = |t: &&Tabs| t.docs.len() > 1 || t.docs.first().is_some_and(|d| app.tab_outside(&d.path));
    let (Some(note), Some(tabs)) = (note, app.tabs().filter(shows)) else { return };
    let area = Rect { x: note.x, width: note.width, ..row };
    let names: Vec<String> = tabs.docs.iter().map(|d| format!(" {} ", name(&d.path))).collect();
    let widths: Vec<u16> = names.iter().map(|s| s.width() as u16 + 1).collect();
    let active = tabs.active.min(names.len() - 1);
    let (from, to) = window(&widths, active, area.width);
    let mut spans = vec![Span::raw(if from > 0 { "‹ " } else { "" })];
    let mut x = area.x + if from > 0 { MARK } else { 0 };
    for i in from..to {
        let outside = app.tab_outside(&tabs.docs[i].path);
        let color = if outside { t.danger } else { t.acc };
        let style = if i == active { Style::new().bg(color).fg(t.bg).add_modifier(Modifier::BOLD) } else { Style::new().fg(if outside { t.danger } else { t.dim }) };
        spans.extend([Span::styled(names[i].clone(), style), Span::raw(" ")]);
        fr.tab_buttons.push((Rect { x, y: area.y, width: widths[i] - 1, height: 1 }.intersection(area), i));
        x += widths[i];
    }
    if to < names.len() {
        spans.push(Span::styled(" ›", Style::new().fg(t.dim)));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

impl Cache {
    /// The tabs of the note pane on the screen, by index (TABS-8).
    pub fn tab_buttons(&self) -> &[(Rect, usize)] {
        &self.tab_buttons
    }
}

/// The file name of a tab.
fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

#[cfg(test)]
#[path = "tab_row_tests.rs"]
mod tests;
