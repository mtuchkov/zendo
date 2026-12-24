//! The attention component in the app (docs/zendo/attention.md): the root tells it whether the
//! user sees a slot (COMP-3, COMP-7); its group, the sound, makes its call a chime in the music or
//! the bell (COMP-8).
use super::{App, Commands, SESSIONS};
use crate::core::agent::Agent;
use crate::core::agent::terms_io;
use crate::core::app::side_info::id_of_key;
use crate::core::app::sound::sound_msg;
use crate::core::app::{events, files_apply, side_info, terminal};
use crate::core::media::Msg as SoundMsg;
use crate::core::{agent, docs, ui};
use std::time::Instant;

/// The user sees session slot `n`: the screen shows it, and the terminal has the focus (ATTN-11).
pub(in crate::core) fn sees(app: &App, n: usize) -> bool {
    app.sound.focused() && shown(app, n)
}

/// The screen shows session slot `n`: it is on the screen, or the chat of its agent session is; a
/// fact of the agent and of the screen (ATTN-11).
pub(in crate::core) fn shown(app: &App, n: usize) -> bool {
    let chat = app.agent.view().shown() && !app.look.open();
    match app.agent.full_screen() {
        Some(v) => v == n,
        None => {
            chat && app
                .agent
                .pane_slot()
                .map_or(n == app.state.session, |p| p == n)
        }
    }
}

/// The agent session whose chat is on the screen, with the second row of its tabs: the chat shows,
/// and no session view covers it (ASIDE-5).
fn chat_shown(app: &App) -> Option<usize> {
    let chat = app.agent.view().shown() && app.agent.full_screen().is_none();
    chat.then(|| side_info::side_session(app))
}

/// The zendo session of the terminal of slot `n` past the sessions and the terminals: a fork,
/// if one has the slot (FORK-20).
fn fork_of_slot(app: &App, n: usize) -> Option<usize> {
    (n >= terminal::slots()).then(|| app.agent.zendo_id(n))
}

/// The fork of the thread `key`, if it is the thread of a fork.
fn fork_of_key(key: &str) -> Option<usize> {
    id_of_key(key).filter(|id| *id >= SESSIONS)
}

/// The screen shows the fork `fork`: the chat of its parent is on the screen with the tab of the
/// fork open, or the terminal of the fork is on the screen; a fact of the agent and of the screen
/// (ATTN-11, ATTN-13).
pub(in crate::core) fn shown_fork(app: &App, fork: usize) -> bool {
    let key = Agent::key_of_id(fork);
    let Some(parent) = app.agent.sides().session_of(&key) else {
        return false;
    };
    let terminal = |v: usize| fork_of_slot(app, v) == Some(fork);
    let chat = app.agent.view().shown() && !app.look.open();
    let tab = || chat_shown(app) == Some(parent) && app.agent.sides().shown(parent) == Some(&key);
    match (app.agent.full_screen(), app.agent.pane_slot()) {
        (Some(v), _) => terminal(v),
        (None, Some(p)) => chat && terminal(p),
        (None, None) => chat && tab(),
    }
}

/// Since when the button of slot `n` blinks: for an end of its own, or for a fork of it while
/// the chat of the parent is not on the screen (ATTN-2, ATTN-13).
pub fn button_since(app: &App, n: usize) -> Option<Instant> {
    let hidden = chat_shown(app) != Some(n);
    let fork = || app.sound.forks_since(n).filter(|_| hidden);
    app.sound.since(n).or_else(fork)
}

/// Since when the tab `key` of the second row blinks: the tab of a fork that blinks, while the
/// chat of its parent is on the screen (ATTN-13).
pub fn tab_since(app: &App, key: &str) -> Option<Instant> {
    let (parent, fork) = (app.agent.sides().session_of(key)?, fork_of_key(key)?);
    (chat_shown(app) == Some(parent))
        .then(|| app.sound.fork_since(fork))
        .flatten()
}

/// The slots whose buttons blink, for the top line while the buttons are not on the screen: a
/// fork shows as its parent, never by its id (ATTN-10, ATTN-13).
pub fn blinks(app: &App) -> Vec<usize> {
    let slots = 0..terminal::slots();
    slots.filter(|n| button_since(app, *n).is_some()).collect()
}

/// The pulse of the button of slot `n`, 0 to 1, while it blinks (ATTN-3).
pub fn blink(app: &App, n: usize) -> Option<f32> {
    ui::blink(app, n, app.now)
}

/// The turn or the command of slot `n` ended: the sound group rings and blinks, if the user does
/// not see it (ATTN-1, ATTN-2); the turn of a fork in its terminal blinks the fork too (ATTN-13).
pub(in crate::core) fn turn_ended(app: &mut App, cmds: &mut Commands, n: usize) {
    let seen = shown(app, n);
    sound_msg(app, cmds, SoundMsg::ended(n, seen, app.now.instant));
    if let Some(fork) = fork_of_slot(app, n) {
        fork_turn_ended(app, cmds, fork);
    }
}

/// The turn of the fork `fork` ended, or a question of it waits: the sound group blinks it through
/// the slot of its parent while the user does not see the fork (ATTN-13, ACT-11).
fn fork_turn_ended(app: &mut App, cmds: &mut Commands, fork: usize) {
    if let Some((parent, seen)) = fork_place(app, fork) {
        let at = app.now.instant;
        sound_msg(app, cmds, SoundMsg::fork(fork, parent, seen, at));
    }
}

/// The agent session of the parent of the fork `fork`, and whether the screen shows the fork: facts
/// of the agent and of the screen (ATTN-11, ATTN-13).
fn fork_place(app: &App, fork: usize) -> Option<(usize, bool)> {
    let parent = app.agent.sides().session_of(&Agent::key_of_id(fork))?;
    Some((parent, shown_fork(app, fork)))
}

/// The end of an answer in the chat of an agent session or of a fork. An answer that the user
/// stopped, or one with a question in the queue after it, does not count (ATTN-5, ATTN-13).
pub(in crate::core) fn chat_turn_ended(
    app: &mut App,
    cmds: &mut Commands,
    key: &str,
    stop: &str,
    queued: bool,
) {
    if stop == "cancelled" || queued {
        return;
    }
    calls(app, cmds, key);
}

/// The thread `key` calls the user, at the end of its answer or with a question that waits: an
/// agent session rings and blinks, and a fork blinks as at the end of its turn, with no bell
/// (ATTN-1, ATTN-2, ATTN-13, ACT-11).
pub(in crate::core) fn calls(app: &mut App, cmds: &mut Commands, key: &str) {
    match id_of_key(key) {
        Some(n) if n < SESSIONS => turn_ended(app, cmds, n),
        Some(fork) => fork_turn_ended(app, cmds, fork),
        None => {}
    }
}

/// Each tick: the turns that ended; when what the screen shows changed, or the sound group asked to
/// look again (a blink started, the focus came back), the sound group gets it, and ends the blink of each session and each fork that the
/// user sees, and of each fork that closed (ATTN-4, ATTN-13).
pub(in crate::core) fn attention_tick(app: &mut App, cmds: &mut Commands) {
    events::agent_msg(app, cmds, agent::Msg::Terms(terms_io::Msg::Finished));
    let now = looked(app);
    if app.looked.as_ref() == Some(&now) {
        return;
    }
    let (slots, forks, open) = now.clone();
    app.looked = Some(now);
    sound_msg(app, cmds, SoundMsg::seen(slots));
    sound_msg(app, cmds, SoundMsg::forks(forks, open));
}

/// What the screen shows now, facts of the agent and of the screen: the slots, the open forks on
/// it, and the open forks (ATTN-4, ATTN-11, ATTN-13).
fn looked(app: &App) -> Looked {
    let slots = (0..terminal::slots()).filter(|n| shown(app, *n)).collect();
    let open = app.agent.sides().fork_tabs();
    let forks = open
        .iter()
        .copied()
        .filter(|f| shown_fork(app, *f))
        .collect();
    (slots, forks, open)
}

/// What the screen shows: the slots, the open forks on it, and the open forks.
pub(in crate::core) type Looked = (Vec<usize>, Vec<usize>, Vec<usize>);

/// The terminal got or lost the focus: the sound group gives it to the attention (ATTN-11) and to
/// the music, which pauses without it (LOFI-15); the docs group looks at the file of write mode
/// (UNDO-15).
pub(in crate::core) fn on_focus(app: &mut App, cmds: &mut Commands, focused: bool) {
    for msg in SoundMsg::focus(focused) {
        sound_msg(app, cmds, msg);
    }
    files_apply::docs_msg(app, cmds, docs::Msg::Focused(focused));
}

#[cfg(test)]
#[path = "attention_tests.rs"]
mod tests;
