//! The attention component in the app (docs/zendo/attention.md): the parent tells it whether the
//! user sees a slot, and makes its call a chime in the music or the bell (COMP-3, COMP-7).
use super::{App, Cmd, Commands, Mode, SESSIONS, SafeCmd, Setting};
use crate::core::app::side_info::{id_of_key, key_of_id};
use crate::core::app::{events, files, music as app_music, side_info, terminal};
use crate::core::attention::{Msg as AttentionMsg, Out as AttentionOut};
use crate::core::{agent, music as core_music, terms_io, ui};
use std::time::Instant;

/// The user sees session slot `n`: it is on the screen, or the chat of its agent session is, and
/// the terminal has the focus (ATTN-11).
pub(crate) fn sees(app: &App, n: usize) -> bool {
    let chat = app.agent.view().shown() && !app.picker.open();
    let shown = match app.agent.cli().view() {
        Some(v) => v == n,
        None => {
            chat && app
                .agent
                .cli()
                .pane()
                .map_or(n == app.state.session, |p| p == n)
        }
    };
    app.attention.focused() && shown
}

/// The agent session whose chat is on the screen, with the second row of its tabs: the chat shows,
/// and no session view covers it (ASIDE-5).
fn chat_shown(app: &App) -> Option<usize> {
    let chat = app.agent.view().shown() && app.agent.cli().view().is_none();
    chat.then(|| side_info::side_session(app))
}

/// The zendo session of the terminal of slot `n` past the sessions and the terminals: a fork,
/// if one has the slot (FORK-20).
fn fork_of_slot(app: &App, n: usize) -> Option<usize> {
    (n >= terminal::slots()).then(|| app.agent.cli().zendo_id(n))
}

/// The fork of the thread `key`, if it is the thread of a fork.
fn fork_of_key(key: &str) -> Option<usize> {
    id_of_key(key).filter(|id| *id >= SESSIONS)
}

/// The user sees the fork `fork`: the chat of its parent is on the screen with the tab of the fork
/// open, or the terminal of the fork is on the screen, and the terminal has the focus (ATTN-11,
/// ATTN-13).
pub(crate) fn sees_fork(app: &App, fork: usize) -> bool {
    let key = key_of_id(fork);
    let Some(parent) = app.agent.sides().session_of(&key) else {
        return false;
    };
    let terminal = |v: usize| fork_of_slot(app, v) == Some(fork);
    let chat = app.agent.view().shown() && !app.picker.open();
    let tab = || chat_shown(app) == Some(parent) && app.agent.sides().shown(parent) == Some(&key);
    let shown = match (app.agent.cli().view(), app.agent.cli().pane()) {
        (Some(v), _) => terminal(v),
        (None, Some(p)) => chat && terminal(p),
        (None, None) => chat && tab(),
    };
    app.attention.focused() && shown
}

/// Since when the button of slot `n` blinks: for an end of its own, or for a fork of it while
/// the chat of the parent is not on the screen (ATTN-2, ATTN-13).
pub fn button_since(app: &App, n: usize) -> Option<Instant> {
    let hidden = chat_shown(app) != Some(n);
    let fork = || app.attention.forks_since(n).filter(|_| hidden);
    app.attention.since(n).or_else(fork)
}

/// Since when the tab `key` of the second row blinks: the tab of a fork that blinks, while the
/// chat of its parent is on the screen (ATTN-13).
pub fn tab_since(app: &App, key: &str) -> Option<Instant> {
    let (parent, fork) = (app.agent.sides().session_of(key)?, fork_of_key(key)?);
    (chat_shown(app) == Some(parent))
        .then(|| app.attention.fork_since(fork))
        .flatten()
}

/// The slots whose buttons blink, for the top line while the buttons are not on the screen: a
/// fork shows as its parent, never by its id (ATTN-10, ATTN-13).
pub fn blinks(app: &App) -> Vec<usize> {
    let slots = 0..terminal::slots();
    slots.filter(|n| button_since(app, *n).is_some()).collect()
}

/// A message of the attention: a call is a chime in the music while it plays, else the bell
/// (LOFI-13); the setting goes into the config.
pub fn attention_msg(app: &mut App, cmds: &mut Commands, msg: AttentionMsg) {
    for out in app.attention.update(msg) {
        match out {
            // The music chimes, or gives the call back as the bell (LOFI-13).
            AttentionOut::Call => app_music::music_msg(app, cmds, core_music::Msg::Call),
            AttentionOut::Save { config, on } => cmds.push(Cmd::SetConfig {
                config,
                layers: app.cfg.agent_env.sources(),
                setting: Setting::Sound(on),
            }),
            // The loop of the program rings the bell (ATTN-12).
            AttentionOut::Safe(ask) => cmds.push(Cmd::Safe(SafeCmd::Attention(ask))),
        }
    }
}

/// The pulse of the button of slot `n`, 0 to 1, while it blinks (ATTN-3).
pub fn blink(app: &App, n: usize) -> Option<f32> {
    ui::blink(app, n, app.now)
}

/// The turn or the command of slot `n` ended: the bell and the blink, if the user does not see
/// it (ATTN-1, ATTN-2); the turn of a fork in its terminal blinks the fork too (ATTN-13).
pub(crate) fn turn_ended(app: &mut App, cmds: &mut Commands, n: usize) {
    attention_msg(
        app,
        cmds,
        AttentionMsg::Ended {
            slot: n,
            seen: sees(app, n),
            at: app.now.instant,
        },
    );
    if let Some(fork) = fork_of_slot(app, n) {
        fork_turn_ended(app, cmds, fork);
    }
}

/// The turn of the fork `fork` ended, or a question of it waits: while the user does not see the
/// fork, it blinks through the slot of its parent (ATTN-13, ACT-11).
fn fork_turn_ended(app: &mut App, cmds: &mut Commands, fork: usize) {
    let Some(parent) = app.agent.sides().session_of(&key_of_id(fork)) else {
        return;
    };
    if !sees_fork(app, fork) {
        let at = app.now.instant;
        attention_msg(app, cmds, AttentionMsg::Fork { fork, parent, at });
    }
}

/// The end of an answer in the chat of an agent session or of a fork. An answer that the user
/// stopped, or one with a question in the queue after it, does not count (ATTN-5, ATTN-13).
pub(crate) fn chat_turn_ended(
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
pub(crate) fn calls(app: &mut App, cmds: &mut Commands, key: &str) {
    match id_of_key(key) {
        Some(n) if n < SESSIONS => turn_ended(app, cmds, n),
        Some(fork) => fork_turn_ended(app, cmds, fork),
        None => {}
    }
}

/// Each tick: the turns that ended, and the end of the blink of each session and each fork that
/// the user sees, and of each fork that closed (ATTN-4, ATTN-13).
pub(crate) fn attention_tick(app: &mut App, cmds: &mut Commands) {
    events::agent_msg(app, cmds, agent::Msg::Terms(terms_io::Msg::Finished));
    let seen: Vec<usize> = app.attention.blinks().filter(|n| sees(app, *n)).collect();
    if !seen.is_empty() {
        attention_msg(app, cmds, AttentionMsg::Seen(seen));
    }
    let gone = |f: usize| app.agent.sides().get(&key_of_id(f)).is_none();
    let forks: Vec<usize> = app
        .attention
        .forks()
        .filter(|f| gone(*f) || sees_fork(app, *f))
        .collect();
    if !forks.is_empty() {
        attention_msg(app, cmds, AttentionMsg::ForksSeen(forks));
    }
}

/// The terminal got or lost the focus (ATTN-11); the music pauses without it (LOFI-15). Back
/// in write mode, zendo looks at the file at once: a change outside zendo goes into the
/// loglet (UNDO-15).
pub(crate) fn on_focus(app: &mut App, cmds: &mut Commands, focused: bool) {
    attention_msg(app, cmds, AttentionMsg::Focus(focused));
    app_music::music_msg(app, cmds, core_music::Msg::Focus(focused));
    if focused && app.docs.writer().mode() == Mode::Write {
        files::reload(app, cmds);
    }
}

#[cfg(test)]
#[path = "attention_tests.rs"]
mod tests;
