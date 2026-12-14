//! The change of a key in place (docs/zendo/panes/key-change.md) in the root: the clicks and the
//! keys go to the component `core::rekey` as its messages, and the root does what it tells: the
//! commands for the runtime, the keymap that a write left, and the float in the stack of the
//! overlays (COMP-3, COMP-7).
use super::{App, Cmd, Commands, Focus, KeyEvent, Mode, Overlay, Pointed, Target, overlays};
use crate::core::rekey::Msg as RekeyMsg;
use crate::core::rekey::Out as RekeyOut;

/// The active panel: the pane in focus, the mode of the screen in front, and the top overlay. The
/// key button goes back to text when it changes (REKEY-30).
pub type Active = (Focus, Mode, Option<super::overlays::Overlay>);

/// A message of the change of a key, at the time of the step, with the keymap in effect. A key
/// and a click in the float get the names of the agent in the help of an action, with which a
/// clash asks the light model (REKEY-3).
pub(crate) fn rekey_msg(app: &mut App, cmds: &mut Commands, msg: RekeyMsg<Active>) {
    let asks = matches!(msg, RekeyMsg::Key(_) | RekeyMsg::Press(_));
    let names = asks.then(|| crate::core::app::info::names(app));
    for out in app
        .rekey
        .update(msg, app.now.instant, &app.keys, names.as_ref())
    {
        match out {
            // A write reads the keymap over the layers of the run (REPO-1); a question needs none.
            RekeyOut::Do(ask) => {
                let writes = matches!(ask, crate::core::rekey::Cmd::Write { .. });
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
                app.key_help
                    .update(crate::core::help::Msg::Keymap { problems, file });
            }
            RekeyOut::Flash(text) => crate::core::app::info::flash(app, text),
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
