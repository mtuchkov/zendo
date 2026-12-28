//! The change of a key in place (docs/zendo/panes/key-change.md) in the root: the clicks and the
//! keys go to the component `core::screen::rekey` as its messages, and the root does what it tells: the
//! commands for the runtime, the keymap that a write left, and the float in the stack of the
//! overlays (COMP-3, COMP-7).
use super::{App, Cmd, Commands, Focus, KeyEvent, Overlay, Pointed, Target, overlays};
use crate::core::app::leaving_group::Again;
use crate::core::app::{info, quit_wait};
use crate::core::screen::rekey::Msg as RekeyMsg;
use crate::core::screen::rekey::Out as RekeyOut;
use crate::core::screen::{help, rekey};

/// The active panel: the pane in focus, write mode in front, and the top overlay. The
/// key button goes back to text when it changes (REKEY-30).
pub type Active = (Focus, bool, Option<super::overlays::Overlay>);

/// A message of the change of a key, at the time of the step, with the keymap in effect. A key
/// and a click in the float get the names of the agent in the help of an action, with which a
/// clash asks the light model (REKEY-3).
pub(in crate::core) fn rekey_msg(app: &mut App, cmds: &mut Commands, msg: RekeyMsg<Active>) {
    // A write of the keymap that fails while the quit waits shows in the window of the quit; the
    // core cannot send it again (WRITE-43).
    if let RekeyMsg::Written {
        word,
        result: Err(error),
    } = &msg
    {
        let file = format!("keymap ({word})");
        quit_wait::failed(app, cmds, file.into(), || error.clone(), Again::Cannot);
    }
    let asks = matches!(msg, RekeyMsg::Key(_) | RekeyMsg::Press(_));
    let names = asks.then(|| info::names(app));
    for out in app
        .rekey
        .update(msg, app.now.instant, &app.keys, names.as_ref())
    {
        match out {
            // A write reads the keymap over the layers of the run (REPO-1); a question needs none.
            RekeyOut::Do(ask) => {
                let writes = matches!(ask, rekey::Cmd::Write { .. });
                let layers = writes.then(|| app.cfg.agent_env.sources());
                cmds.push(Cmd::Rekey { ask, layers });
            }
            RekeyOut::Opened => app.overlays.update(overlays::Msg::Open(Overlay::KeyFloat)),
            RekeyOut::Closed => app.overlays.update(overlays::Msg::Close(Overlay::KeyFloat)),
            RekeyOut::Keymap {
                keys,
                problems,
                file,
            } => {
                app.keys = *keys;
                app.key_help.update(help::Msg::Keymap { problems, file });
            }
            RekeyOut::Flash(text) => info::flash(app, text),
        }
    }
}

/// A click on a key of the screen: the first makes it a button, the second opens the float
/// (REKEY-1). True when the click was on a key.
pub(super) fn click_key(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    let Some(target) = p.find(|t| {
        if let Target::Key(target) = t {
            Some(*target)
        } else {
            None
        }
    }) else {
        rekey_msg(app, cmds, RekeyMsg::NoButton);
        return false;
    };
    let active = super::fit::active(app);
    rekey_msg(app, cmds, RekeyMsg::Click { target, active });
    true
}

/// A click while the float is open: on a choice, on `[remove]` or on a suggested key.
pub(super) fn click_key_float(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    let Some(b) = p.find(|t| {
        if let Target::KeyFloat(button) = t {
            Some(*button)
        } else {
            None
        }
    }) else {
        return;
    };
    rekey_msg(app, cmds, RekeyMsg::Press(b));
}

/// A key while the float is open (REKEY-2, REKEY-14).
pub(super) fn key_key_float(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    rekey_msg(app, cmds, RekeyMsg::Key(k));
}

#[cfg(test)]
#[path = "rekey_tests.rs"]
mod tests;
