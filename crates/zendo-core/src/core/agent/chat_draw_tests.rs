//! The draw of the chat pane through the app (VIEW-1, MODEL-7): the lines of a chat thread
//! (messages, tool uses, proposals) as a reference renders them, and the helpers of the tests that
//! compare them with what the view draws.

use crate::core::agent::Agent;
use crate::core::agent::conversation::transcript::Shown;
use crate::core::agent::conversation::transcript::lay::{
    Blocks, MessageChips, PLAY, after_rows, agent_inked, question_of, user_inked,
};
use crate::core::app;
use crate::core::app::after;
use crate::core::app::{App, Focus, Item, info, query};
use crate::core::shared::agent::AfterFacts;
use crate::core::shared::ink as themed;
use crate::core::shared::paint::ChatLook;
use crate::core::shared::read_place::Pass;
use crate::core::shared::theme::Theme;
use crate::text::decor::Decor;
use ratatui::layout::Rect;
use ratatui::text::Line;

/// The last `n` rows of the thread of the chat in the session view that waits, from the laid rows
/// of its model and the rows after its items, which the fit laid at the width of the view
/// (MODEL-7, HANDOFF-1); the draw fills their places at `now` (VIEW-8, KEYMAP-11), and paints their
/// code from the cache of the view `decor` (DOC-3).
pub(super) fn panel_tail(
    app: &App,
    t: &Theme,
    (now, decor): (app::At, &Decor),
    n: usize,
) -> Vec<Line<'static>> {
    let look = ChatLook {
        theme: t,
        decor,
        now,
    };
    query::agent(app).tail_lines(&info::key(app), n, look)
}

/// The rows after the items of the thread of the chat, for a test: laid by the group from the
/// facts of the root at the width `w`, in the colors of `t`, with their places filled at `now`.
pub(super) fn thread_after(
    app: &App,
    pass: Pass,
    t: &Theme,
    w: usize,
    now: app::At,
) -> Vec<Line<'static>> {
    let facts = after::facts(app, pass);
    laid_after(
        query::agent(app),
        (&info::key(app), w, false),
        &facts,
        (t, now),
    )
}

/// The rows after the items of the thread of the chat pane, for a test.
pub(super) fn transcript_after(
    app: &App,
    pass: Pass,
    t: &Theme,
    w: usize,
    now: app::At,
) -> Vec<Line<'static>> {
    let facts = after::facts(app, pass);
    laid_after(
        query::agent(app),
        (&info::key(app), w, true),
        &facts,
        (t, now),
    )
}

/// The rows after the items of the thread `key` of the group `g`, `w` wide, as the group lays them
/// from the facts of the root, in the colors of `t` with their places filled at `now`: those of the
/// chat pane (`pane`), else those of the session view that waits (MODEL-7, VIEW-8, KEYMAP-11).
fn laid_after(
    g: &Agent,
    (key, w, pane): (&str, usize, bool),
    facts: &AfterFacts,
    (t, now): (&Theme, app::At),
) -> Vec<Line<'static>> {
    let known = g.known(facts.slot);
    let (rows, names) = after_rows(g.threads().get(key), facts, (w, now.instant, pane), known);
    Shown::lines(&rows, Some(now))
        .named(&names)
        .window(0..rows.len(), |row| row.line(t))
        .lines
}

/// A message of the agent with a play button on each shell block, and the rows of the blocks.
fn agent_blocks(s: &str, t: &Theme, w: usize) -> (Vec<Line<'static>>, Blocks) {
    let (rows, blocks) = agent_inked(s, w);
    (themed::lines(&rows, t), blocks)
}

/// The same, and the places of its chips: each `⟦…⟧` shows as a chip with a label from its text
/// (CLAUDE-62, CLAUDE-64).
fn user_lines_chips(s: &str, t: &Theme, w: usize) -> (Vec<Line<'static>>, MessageChips) {
    let (rows, chips) = user_inked(s, w);
    (themed::lines(&rows, t), chips)
}

#[path = "chat_draw_probe_tests.rs"]
mod probe;

#[path = "chat_draw_rows_tests.rs"]
mod tests;

#[path = "chat_draw_count_tests.rs"]
mod count_tests;

#[path = "chat_draw_ink_tests.rs"]
mod ink_tests;

#[path = "chat_draw_model_tests.rs"]
mod model_tests;

#[path = "chat_draw_buttons_tests.rs"]
mod buttons_tests;
