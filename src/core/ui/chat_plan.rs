//! The places of the chat pane as data: the same for `update`, which gives the terminal of the
//! pane its size, and for the draw (LAYOUT-2).
use super::{App, BUTTON_W, Constraint, Focus, Layout, Rect, agent_row};
use crate::core::app::query;
use crate::core::app::{AT_ROWS, info};

/// Where the parts of the chat pane are in its area.
pub struct ChatPlaces {
    /// The right edge with the buttons of the sessions and the terminals.
    pub side: Rect,
    /// The texts of the buttons of the agent sessions, when they fit in one row at the top.
    pub agents: Option<Vec<String>>,
    /// The second row of the tabs of the side chats and the forks, when it shows (ASIDE-5,
    /// ASIDE-23).
    pub tabs: Option<Rect>,
    /// The area under the row of the agent buttons and the second row, left of the edge.
    pub inner: Rect,
    /// The area of a terminal that shows in the pane, under its head line (TERM-37, TERM-40).
    pub terminal: Rect,
    /// The rows of the chat; none while a terminal shows in the pane.
    pub rows: Option<ChatRows>,
}

/// The rows of the chat, top to bottom.
pub struct ChatRows {
    pub head: Rect,
    /// The transcript.
    pub body: Rect,
    /// The background processes.
    pub bg: Rect,
    pub input: Rect,
    /// The suggestions of `@` and `/`.
    pub picks: Rect,
    /// The chat tools under the input and its suggestions (TOOLS-1).
    pub doc: Rect,
    /// The width and the rows of the text of the input.
    pub in_w: usize,
    pub in_h: u16,
}

pub fn chat_places(app: &App, area: Rect) -> ChatPlaces {
    // The buttons of the agent sessions are in the first row, also above a terminal; on the
    // right edge above the ones of the terminals only when the row does not fit the width of
    // the chat (NAMES-8).
    let width = area.width.saturating_sub(5 + BUTTON_W + 1);
    let side = Rect {
        x: area.right().saturating_sub(BUTTON_W + 1),
        width: BUTTON_W,
        ..area
    };
    let agents = agent_row(app, width as usize);
    let top = u16::from(agents.is_some());
    // The second row stays above the header, also when the buttons are on the right edge (ASIDE-23).
    let tabs = super::side_tabs::shows(app).then_some(Rect {
        x: area.x + 3,
        y: area.y + top,
        width,
        height: 1,
    });
    let top = top + u16::from(tabs.is_some());
    let inner = Rect {
        x: area.x + 3,
        y: area.y + top,
        width,
        height: area.height.saturating_sub(top),
    };
    let terminal = Rect {
        y: inner.y + 2,
        height: inner.height.saturating_sub(2),
        ..inner
    };
    let rows = query::agent(app)
        .cli()
        .pane()
        .is_none()
        .then(|| chat_rows(app, inner));
    ChatPlaces {
        side,
        agents,
        tabs,
        inner,
        terminal,
        rows,
    }
}

fn chat_rows(app: &App, inner: Rect) -> ChatRows {
    // The input grows with its text, up to a quarter of the panel; then it scrolls.
    let in_w = (inner.width as usize).saturating_sub(4).max(10);
    let in_rows = info::composer(app).input().segments(in_w).len().max(1);
    let in_h = in_rows.min((inner.height as usize / 4).max(1)) as u16;
    let slash_h = if info::composer(app).slash().open {
        info::composer(app).slash().hits.len().clamp(1, AT_ROWS)
    } else {
        0
    };
    let at_h = info::composer(app)
        .at()
        .map_or(slash_h, |p| p.hits.len().clamp(1, AT_ROWS)) as u16;
    let heights = [
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(super::background::height(app)),
        Constraint::Length(in_h + 2),
        Constraint::Length(at_h),
        Constraint::Length(1),
    ];
    let [head, _, body, bg, input, picks, doc] = Layout::vertical(heights).areas(inner);
    ChatRows {
        head,
        body,
        bg,
        doc,
        input,
        picks,
        in_w,
        in_h,
    }
}

/// The transcript has the keys: its rows stay, and new output waits below (PANES-51).
pub fn transcript_holds(app: &App) -> bool {
    query::agent(app).view().transcript().on() && query::focus(app) == Focus::Claude
}
