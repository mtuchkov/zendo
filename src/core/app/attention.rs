//! The attention component in the app (docs/zendo/attention.md): the parent tells it whether the
//! user sees a slot, and makes its call a chime in the music or the bell (COMP-3, COMP-7).
use super::*;
use crate::core::attention::{Msg as AttentionMsg, Out as AttentionOut};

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

/// A message of the attention: a call is a chime in the music while it plays, else the bell
/// (LOFI-13); the setting goes into the config.
pub fn attention_msg(app: &mut App, cmds: &mut Commands, msg: AttentionMsg) {
    for out in app.attention.update(msg) {
        match out {
            // The music chimes, or gives the call back as the bell (LOFI-13).
            AttentionOut::Call => {
                crate::core::app::music::music_msg(app, cmds, crate::core::music::Msg::Call)
            }
            AttentionOut::Save { config, on } => cmds.push(Cmd::SetConfig {
                config,
                layers: app.cfg.agent_env.sources(),
                setting: Setting::Sound(on),
            }),
            // The loop of the program rings the bell (ATTN-12).
            AttentionOut::Do(ask) => cmds.push(Cmd::Attention(ask)),
        }
    }
}

/// The pulse of the button of slot `n`, 0 to 1, while it blinks (ATTN-3).
pub fn blink(app: &App, n: usize) -> Option<f32> {
    crate::core::ui::blink(app, n, app.now)
}

/// The turn or the command of slot `n` ended: the bell and the blink, if the user does not see
/// it (ATTN-1, ATTN-2).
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
}

/// The end of an answer in the chat of an agent session. An answer that the user stopped, or
/// one with a question in the queue after it, does not count (ATTN-5).
pub(crate) fn chat_turn_ended(
    app: &mut App,
    cmds: &mut Commands,
    key: &str,
    stop: &str,
    queued: bool,
) {
    let n = (0..SESSIONS).find(|n| session_key(*n) == key);
    if let Some(n) = n.filter(|_| stop != "cancelled" && !queued) {
        turn_ended(app, cmds, n);
    }
}

/// Each tick: the turns that ended, and the end of the blink of each session that the user
/// sees (ATTN-4).
pub(crate) fn attention_tick(app: &mut App, cmds: &mut Commands) {
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Finished),
    );
    let seen: Vec<usize> = app.attention.blinks().filter(|n| sees(app, *n)).collect();
    if !seen.is_empty() {
        attention_msg(app, cmds, AttentionMsg::Seen(seen));
    }
}

/// The terminal got or lost the focus (ATTN-11); the music pauses without it (LOFI-15). Back
/// in write mode, zendo looks at the file at once: a change outside zendo goes into the
/// loglet (UNDO-15).
pub(crate) fn on_focus(app: &mut App, cmds: &mut Commands, focused: bool) {
    attention_msg(app, cmds, AttentionMsg::Focus(focused));
    crate::core::app::music::music_msg(app, cmds, crate::core::music::Msg::Focus(focused));
    if focused && app.docs.writer().mode() == Mode::Write {
        crate::core::app::files::reload(app, cmds);
    }
}

#[cfg(test)]
#[path = "attention_tests.rs"]
mod tests;
