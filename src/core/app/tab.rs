//! `tab`: the next pane. The chat input and its transcript are a pair (CLAUDE-36): the first `tab`
//! of a run goes to the other pane of the pair. More `tab`s go around the panes, and come back into
//! the chat at the pane where the run started. Another key, a click, or a pause starts a new run.
use super::{App, Commands, Focus};
use crate::core::agent;
use crate::core::app::{ViewMsg, events, input};
use crate::keys::Pane;

#[path = "tab_model.rs"]
mod model;
pub use model::{Msg, TAB_PAUSE, TabRun};

/// `tab` in `pane`.
pub(in crate::core) fn tab(app: &mut App, cmds: &mut Commands, pane: Pane) {
    app.tab_run.update(Msg::Tab {
        pane,
        now: app.now.instant,
    });
    let from_transcript = app.tab_run.from_transcript();
    let in_chat = matches!(pane, Pane::Chat | Pane::Transcript);
    // The pane of the pair where the run comes into the chat goes on to its sister.
    if in_chat && (pane == Pane::Transcript) == from_transcript {
        return show_transcript(app, cmds, pane == Pane::Chat);
    }
    events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Focus(false)));
    input::next_pane(app);
    if app.focus != Focus::Claude {
        return;
    }
    if in_chat {
        // No other pane on screen.
        app.focus = Focus::Note;
    } else {
        show_transcript(app, cmds, from_transcript);
    }
}

fn show_transcript(app: &mut App, cmds: &mut Commands, on: bool) {
    events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Focus(on)));
}
