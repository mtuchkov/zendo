//! The actions of the tabs of the second row: choose, close, the new thread and the terminal that
//! a tab does not have, and the side chats that end with their thread (ASIDE-4, ASIDE-11,
//! ASIDE-15, ASIDE-24, HISTORY-12).
use super::*;

/// `/new` and `/clear` start a new thread: not in a side chat or a fork, and only after a second
/// press while the checkout has changes; the side chats of the old thread close (HISTORY-2,
/// HISTORY-8, HISTORY-12, ASIDE-24). False when the question does not go now; what the user sent
/// goes back when it does not go at all.
pub(crate) fn may_start_thread(app: &mut App, cmds: &mut Commands, q: &Question, scope: &str, is_new: bool) -> bool {
    let clear = q.text.split_whitespace().next() == Some("/clear");
    if !is_new && !clear {
        return true;
    }
    let s = side_session(app);
    if side_refuses(app, "new_thread") {
        keep_typed(app, cmds, &q.shown);
        return false;
    }
    let then = crate::core::app::forks::io::Then::Ask { session: s, key: crate::core::app::info::key(app), q: q.clone(), scope: scope.to_string() };
    if !crate::core::app::forks::io::confirm_dirty(app, cmds, crate::core::app::forks::io::checkout_of(app, s), then) {
        return false;
    }
    if clear {
        close_sides_of(app, cmds, s);
    }
    true
}

/// The thread of agent session `s` ends: its side chats close with it; its forks stay (ASIDE-24,
/// FORK-14).
pub(crate) fn close_sides_of(app: &mut App, cmds: &mut Commands, s: usize) {
    let keys: Vec<String> = app.agent.sides().of(s).iter().filter(|x| x.fork().is_none()).map(|x| x.key().to_string()).collect();
    keys.iter().for_each(|k| close_side_key(app, cmds, k));
}

/// A click on a tab of the second row: show its chat, or close the tab with `×` (ASIDE-4,
/// ASIDE-11).
pub(crate) fn click_side_tab(app: &mut App, cmds: &mut Commands, key: Option<String>, close: bool) {
    match (key, close) {
        (Some(key), true) => close_tab(app, cmds, &key),
        (key, _) => drop(sides_msg(app, cmds, SidesMsg::Show { session: side_session(app), key })),
    }
    crate::core::app::forks::open_fork_session(app, cmds);
    app.focus = Focus::Claude;
}

/// `chat.side_next` and `chat.side_prev`: the next or the previous tab (ASIDE-11).
pub(crate) fn step_tab(app: &mut App, cmds: &mut Commands, back: bool) {
    sides_msg(app, cmds, SidesMsg::Step { session: side_session(app), back });
    crate::core::app::forks::open_fork_session(app, cmds);
}

/// The actions of `[chat]` for the tabs of the second row, from the chat input or the transcript
/// (ASIDE-4, ASIDE-11, ASIDE-19). False for another action.
pub(crate) fn tab_key(app: &mut App, cmds: &mut Commands, act: Option<crate::keys::ChatAct>) -> bool {
    use crate::keys::ChatAct;
    match act {
        Some(ChatAct::SideOpen) => open_side(app, cmds, Question::default(), crate::core::app::info::scope(app, Pass::Front)),
        Some(ChatAct::SideClose) => close_side(app, cmds),
        Some(a @ (ChatAct::SideNext | ChatAct::SidePrev)) => step_tab(app, cmds, a == ChatAct::SidePrev),
        _ => return false,
    }
    true
}

/// A tab shows: an action of the thread that it does not have says so (ASIDE-15). A fork goes on in
/// a terminal of its own (FORK-20).
pub(crate) fn side_refuses(app: &mut App, action: &str) -> bool {
    let Some(shown) = app.agent.sides().shown(side_session(app)) else { return false };
    let what = match (is_side(shown), action) {
        (false, "handoff") => return false,
        (true, "handoff") => "a side chat stays in zendo: it has no terminal",
        (true, _) => "a side chat has no new thread: close it",
        (false, _) => "a fork has no new thread: close it and make a new fork",
    };
    crate::core::app::info::flash(app, what);
    true
}
