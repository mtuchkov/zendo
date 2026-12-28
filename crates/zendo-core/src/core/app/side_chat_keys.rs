//! The actions of the tabs of the second row: choose, close, the new thread and the terminal that
//! a tab does not have, and the side chats that end with their thread (ASIDE-4, ASIDE-11,
//! ASIDE-15, ASIDE-24, HISTORY-12).
use super::{
    App, Commands, Focus, Question, close_side_key, is_side, keep_typed, side_session, sides_msg,
};
use crate::core::agent::Msg as AgentMsg;
use crate::core::app::forks::io;
use crate::core::app::{cli, events, forks, info};
use crate::core::shared::agent::fork_id;

/// `/new` and `/clear` start a new thread: not in a side chat or a fork, and only after a second
/// press while the checkout or a fork has changes; the side chats and the forks of the old thread
/// close (HISTORY-2, HISTORY-8, HISTORY-12, ASIDE-24, FORK-21). False when the question does not go now; what the user sent
/// goes back when it does not go at all.
pub(in crate::core) fn may_start_thread(
    app: &mut App,
    cmds: &mut Commands,
    q: &Question,
    scope: &str,
    is_new: bool,
) -> bool {
    let clear = q.text.split_whitespace().next() == Some("/clear");
    if !is_new && !clear {
        return true;
    }
    let s = side_session(app);
    if side_refuses(app, "new_thread") {
        keep_typed(app, cmds, &q.shown);
        return false;
    }
    let then = io::Then::Ask {
        session: s,
        key: info::key(app),
        q: q.clone(),
        scope: scope.to_string(),
    };
    if !io::confirm_dirty(app, cmds, then) {
        return false;
    }
    // A `/new` that waits for the end of the turn closes them now, after the check (HISTORY-10).
    if clear || is_new {
        close_children_of(app, cmds, s);
    }
    true
}

/// The thread of agent session `s` ends: its side chats and its forks close with it, but a fork
/// that runs in its terminal, which does not close (ASIDE-24, FORK-20, FORK-21).
pub(in crate::core) fn close_children_of(app: &mut App, cmds: &mut Commands, s: usize) {
    let tabs: Vec<(String, Option<usize>)> = app
        .agent
        .side_tabs(s)
        .into_iter()
        .map(|x| (x.key, x.fork))
        .collect();
    for (key, fork) in tabs {
        match fork {
            Some(id) if cli::fork_slot_running(app, id).is_some() => {}
            Some(_) => forks::end_fork(app, cmds, &key),
            None => close_side_key(app, cmds, &key),
        }
    }
}

/// A click on a tab of the second row: show its chat, also in place of a terminal in the chat
/// pane, or close the tab with `×` (ASIDE-4, ASIDE-11).
pub(in crate::core) fn click_side_tab(
    app: &mut App,
    cmds: &mut Commands,
    key: Option<String>,
    close: bool,
) {
    match (key, close) {
        (Some(key), true) => close_tab(app, cmds, &key),
        (key, _) => {
            sides_msg(app, cmds, AgentMsg::side_show(side_session(app), key));
            events::agent_msg(app, cmds, AgentMsg::term_pane(None));
        }
    }
    forks::open_fork_session(app, cmds);
    app.focus = Focus::Claude;
}

/// `chat.side_next` and `chat.side_prev`: the next or the previous tab, also in place of a
/// terminal in the chat pane (ASIDE-11).
pub(in crate::core) fn step_tab(app: &mut App, cmds: &mut Commands, back: bool) {
    sides_msg(app, cmds, AgentMsg::side_step(side_session(app), back));
    events::agent_msg(app, cmds, AgentMsg::term_pane(None));
    forks::open_fork_session(app, cmds);
}

/// A tab shows: an action of the thread that it does not have says so (ASIDE-15). A fork goes on in
/// a terminal of its own (FORK-20).
pub(in crate::core) fn side_refuses(app: &mut App, action: &str) -> bool {
    let Some(shown) = app.agent.side_shown(side_session(app)) else {
        return false;
    };
    let what = match (is_side(&shown), action) {
        (false, "handoff") => return false,
        (true, "handoff") => "a side chat stays in zendo: it has no terminal",
        (true, _) => "a side chat has no new thread: close it",
        (false, _) => "a fork has no new thread: close it and make a new fork",
    };
    info::flash(app, what);
    true
}

/// The chat shows the tab that just opened, with the keys in its input.
pub(in crate::core) fn show_tab(app: &mut App, cmds: &mut Commands) {
    events::agent_msg(app, cmds, AgentMsg::view_show());
    app.focus = Focus::Claude;
}

/// Close the tab that shows; the thread shows again (ASIDE-4, ASIDE-19).
pub(in crate::core) fn close_side(app: &mut App, cmds: &mut Commands) {
    let Some(key) = app.agent.side_shown(side_session(app)) else {
        return;
    };
    close_tab(app, cmds, &key);
}

/// Close the tab `key`: a fork as a fork (FORK-8), a side chat as a side chat (ASIDE-4).
pub(in crate::core) fn close_tab(app: &mut App, cmds: &mut Commands, key: &str) {
    if fork_id(key).is_some() {
        forks::close_fork(app, cmds, key)
    } else {
        close_side_key(app, cmds, key)
    }
}

#[cfg(test)]
#[path = "side_chat_keys_tests.rs"]
mod tests;
