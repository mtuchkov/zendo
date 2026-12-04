//! The places of the chat pane as data: the same for `update`, which gives the terminal of the
//! pane its size, and for the draw (LAYOUT-2).
use super::*;

/// Where the parts of the chat pane are in its area.
pub struct ChatPlaces {
    /// The right edge with the buttons of the sessions and the terminals.
    pub side: Rect,
    /// The texts of the buttons of the agent sessions, when they fit in one row at the top.
    pub agents: Option<Vec<String>>,
    /// The area under the row of the agent buttons, left of the edge.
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
    /// The line of the open document.
    pub doc: Rect,
    pub input: Rect,
    /// The suggestions of `@` and `/`.
    pub picks: Rect,
    /// The width and the rows of the text of the input.
    pub in_w: usize,
    pub in_h: u16,
}

pub fn chat_places(app: &App, area: Rect) -> ChatPlaces {
    // The buttons of the agent sessions are in the first row, also above a terminal; on the
    // right edge above the ones of the terminals only when the row does not fit the width of
    // the chat (NAMES-8).
    let width = area.width.saturating_sub(5 + BUTTON_W + 1);
    let side = Rect { x: area.right().saturating_sub(BUTTON_W + 1), width: BUTTON_W, ..area };
    let agents = agent_row(app, width as usize);
    let top = u16::from(agents.is_some());
    let inner = Rect { x: area.x + 3, y: area.y + top, width, height: area.height.saturating_sub(top) };
    let terminal = Rect { y: inner.y + 2, height: inner.height.saturating_sub(2), ..inner };
    let rows = app.agent.cli().pane().is_none().then(|| chat_rows(app, inner));
    ChatPlaces { side, agents, inner, terminal, rows }
}

fn chat_rows(app: &App, inner: Rect) -> ChatRows {
    // The input grows with its text, up to a quarter of the panel; then it scrolls.
    let in_w = (inner.width as usize).saturating_sub(4).max(10);
    let in_rows = crate::core::app::info::composer(app).input().segments(in_w).len().max(1);
    let in_h = in_rows.min((inner.height as usize / 4).max(1)) as u16;
    let slash_h = if crate::core::app::info::composer(app).slash().open { crate::core::app::info::composer(app).slash().hits.len().clamp(1, crate::core::app::AT_ROWS) } else { 0 };
    let at_h = crate::core::app::info::composer(app).at().map_or(slash_h, |p| p.hits.len().clamp(1, crate::core::app::AT_ROWS)) as u16;
    let heights = [
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(super::background::height(app)),
        Constraint::Length(1),
        Constraint::Length(in_h + 2),
        Constraint::Length(at_h),
    ];
    let [head, _, body, bg, doc, input, picks] = Layout::vertical(heights).areas(inner);
    ChatRows { head, body, bg, doc, input, picks, in_w, in_h }
}

/// The rows of the transcript that the screen shows, and the first row of the view.
pub struct TranscriptPlan {
    /// The rows of the thread, shared with the cache of the view: the draw copies its window.
    pub rows: crate::core::app::Shown,
    /// The rows that wait below the frozen rows (PANES-53).
    pub new: usize,
    pub start: usize,
}

/// The rows of the thread as they are now, at the width `w`.
pub fn transcript_live(app: &App, pass: Pass, t: &Theme, w: usize, now: crate::core::app::At) -> crate::core::app::Shown {
    live_rows(app, pass, t, w, now, false)
}

/// The same; `quiet`: for a draw while the model holds the sums of these rows (VIEW-1).
fn live_rows(app: &App, pass: Pass, t: &Theme, w: usize, now: crate::core::app::At, quiet: bool) -> crate::core::app::Shown {
    let mut rows = super::thread::panel_rows(app, pass, t, w, now, quiet);
    let dim = Style::new().fg(t.dim);
    if let Some(down) = app.agent.link().down() {
        rows.push_after(markdown::wrap(vec![Span::styled(format!("{down}. Run `zendo doctor` in a terminal to see why, then ask again. Log: .zendo/agent.log"), Style::new().fg(t.del))], w, "", ""));
    } else if !app.agent.link().ready() && app.agent.link().running() {
        rows.push_after([Line::styled(format!("starting {} {}", short_agent(&app.cfg.agent), SPIN[(app.docs.writer().seen(pass).idle(now.instant).as_millis() / 300) as usize % 4]), dim)]);
    }
    rows
}

/// The transcript has the keys: its rows stay, and new output waits below (PANES-51).
pub fn transcript_holds(app: &App) -> bool {
    app.agent.view().transcript().on() && app.focus == Focus::Claude
}

/// The rows and the first row of the transcript in a view of `h` rows, with no change of the
/// state: what `update` set at its last correction, and what the agent sent since.
pub fn transcript_plan(app: &App, pass: Pass, t: &Theme, w: usize, h: usize, now: crate::core::app::At) -> TranscriptPlan {
    let hold = transcript_holds(app);
    // The rows that `update` fitted are the model's: this draw counts and settles none of them
    // (VIEW-1, MSG-4), and a pointer message finds the rows that the frame showed.
    let quiet = app.agent.view().shares_rows();
    let (rows, new) = app.agent.view().peek_rows(&crate::core::app::info::key(app), w, hold, live_rows(app, pass, t, w, now, quiet));
    let mut start = app.agent.view().start_rows(&rows, h, hold);
    // An event of the agent can skip the fit, and the model then holds no rows of the thread: the
    // items of the window get their counts here. Frozen rows get them only in `update`.
    for _ in 0..crate::core::app::shown::settles(h) {
        if hold || quiet || !rows.settle(crate::core::app::shown::around(start, h)) {
            break;
        }
        start = app.agent.view().start_rows(&rows, h, hold);
    }
    TranscriptPlan { rows, new, start }
}
