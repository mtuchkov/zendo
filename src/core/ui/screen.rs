//! The geometry of the screen: a pure function of the model (chapter 6 of the zendo book).
//! `update` corrects the model with it, and the view draws into it, so the two cannot have
//! different sizes (LAYOUT-1, LAYOUT-2).
use super::{
    App, Constraint, Focus, Layout, Pass, Rect, float_text_area, shown_sides, side_widths,
};
use crate::core::app::overlays;
use crate::core::app::query;

/// Where each part of the screen is.
#[derive(Clone, Debug, PartialEq)]
pub struct ScreenLayout {
    pub area: Rect,
    pub base: Base,
    /// The float with a new note, over the screen.
    pub float: Option<Rect>,
    /// The overlays over the panels and the float, from the bottom of the stack up (LAYOUT-5).
    pub layers: Vec<super::layers::Layer>,
}

/// What fills the screen under the overlays.
#[derive(Clone, Debug, PartialEq)]
pub enum Base {
    /// The question of a held action.
    Hold,
    /// The terminal in this slot.
    Terminal(usize),
    /// The top line, the main area, the rule and the status bar.
    Rows(Rows),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rows {
    pub top: Rect,
    /// The row under the top line: the tabs of the note pane stand in it (TABS-5).
    pub tabs: Rect,
    pub main: Rect,
    pub rule: Rect,
    pub status: Rect,
    pub body: Body,
    /// The theme picker, a side panel on the right while it is open (SIDE-1).
    pub themes: Option<Rect>,
}

/// What fills the main area.
#[derive(Clone, Debug, PartialEq)]
pub enum Body {
    /// The panes side by side, left to right.
    Panes(Vec<(Focus, Rect)>),
}

/// The geometry of the screen for the model as it is now.
pub fn layout(app: &App, pass: Pass) -> ScreenLayout {
    let area = Rect::new(0, 0, query::screen(app).width, query::screen(app).height);
    let base = match (
        query::agent(app).hold().is_some(),
        query::agent(app).full_screen(),
    ) {
        (true, _) => Base::Hold,
        (false, Some(n)) => Base::Terminal(n),
        (false, None) => Base::Rows(rows(app, area)),
    };
    let layers = super::layers::layers(
        app,
        pass,
        area,
        match &base {
            Base::Rows(rows) => Some(rows),
            Base::Hold | Base::Terminal(_) => None,
        },
    );
    ScreenLayout {
        area,
        base,
        float: query::docs(app)
            .writer()
            .seen(pass)
            .float()
            .map(|float| float.rect),
        layers,
    }
}

/// The root rows: the top line, the panes, the rule and the one line of the status bar. No
/// pane, mode or message changes the height of the status bar (PANES-49). An overlay does not
/// change it (LAYOUT-6).
fn rows(app: &App, area: Rect) -> Rows {
    let heights = [
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ];
    let [top, tabs, main, rule, status] = Layout::vertical(heights).areas(area);
    let (panes, themes) = pane_rects(app, main);
    Rows {
        top,
        tabs,
        main,
        rule,
        status,
        body: Body::Panes(panes),
        themes,
    }
}

/// The panes side by side, and the theme picker at their right: the note fills what the side
/// panels leave (SIDE-8).
fn pane_rects(app: &App, main: Rect) -> (Vec<(Focus, Rect)>, Option<Rect>) {
    use crate::core::side::Side;
    let sides = shown_sides(app, main.width);
    let note = sides
        .iter()
        .position(|side| !side.left())
        .unwrap_or(sides.len());
    let widths = side_widths(app, &sides, main.width);
    let width = |i: Option<usize>| i.map_or(Constraint::Fill(1), |i| Constraint::Length(widths[i]));
    let order: Vec<Option<usize>> = (0..note)
        .map(Some)
        .chain([None])
        .chain((note..sides.len()).map(Some))
        .collect();
    let items: Vec<Option<&Side>> = order.iter().map(|i| i.map(|i| &sides[i])).collect();
    let areas = Layout::horizontal(order.iter().map(|i| width(*i))).split(main);
    let mut panes = Vec::new();
    let mut themes = None;
    for (item, area) in items.into_iter().zip(areas.iter().copied()) {
        match item {
            // A side panel as wide as the window leaves the note no column: no note pane.
            None if area.width == 0 => {}
            None => panes.push((Focus::Note, area)),
            Some(Side::Tree) => panes.push((Focus::Tree, area)),
            Some(Side::Chat) => panes.push((Focus::Claude, area)),
            Some(Side::Delta) => panes.push((Focus::Delta, area)),
            Some(Side::Theme) => themes = Some(area),
        }
    }
    (panes, themes)
}

impl ScreenLayout {
    /// The rows of the screen, when no terminal and no question fills it.
    pub fn rows(&self) -> Option<&Rows> {
        match &self.base {
            Base::Rows(rows) => Some(rows),
            Base::Hold | Base::Terminal(_) => None,
        }
    }

    /// The panes on the screen with their areas, left to right; none while something else
    /// fills the main area.
    pub fn panes(&self) -> &[(Focus, Rect)] {
        match self.rows().map(|rows| &rows.body) {
            Some(Body::Panes(panes)) => panes,
            _ => &[],
        }
    }

    /// The area of the note pane, while it is on the screen.
    pub fn note_area(&self) -> Option<Rect> {
        match self.rows().map(|rows| &rows.body) {
            Some(Body::Panes(panes)) => panes
                .iter()
                .find(|(pane, _)| *pane == Focus::Note)
                .map(|(_, area)| *area),
            _ => None,
        }
    }

    /// The layer of `overlay`, while it is open.
    pub fn layer(&self, overlay: overlays::Overlay) -> Option<Rect> {
        self.layers
            .iter()
            .find(|layer| layer.overlay == overlay)
            .map(|layer| layer.area)
    }

    /// The area of the pane `pane`, while it is on the screen.
    pub fn pane(&self, pane: Focus) -> Option<Rect> {
        self.panes()
            .iter()
            .find(|(shown, _)| *shown == pane)
            .map(|(_, area)| *area)
    }

    /// The area of the text of the editor: in the float while one is open, else the note pane.
    pub fn editor_area(&self) -> Option<Rect> {
        match self.float {
            Some(float) => float_text_area(float),
            None => self.note_area(),
        }
    }

    /// The main area, or the whole screen while a terminal or a question fills it.
    pub fn main(&self) -> Rect {
        self.rows().map_or(self.area, |rows| rows.main)
    }

    /// The size of a terminal that fills the screen: the rows under its head line.
    pub fn terminal_size(&self) -> (u16, u16) {
        (self.area.height.saturating_sub(1), self.area.width)
    }
}

#[cfg(test)]
#[path = "screen_tests.rs"]
mod tests;
