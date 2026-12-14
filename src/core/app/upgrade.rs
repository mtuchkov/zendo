//! The version component in the app: a newer zendo and the upgrade at the quit (CMD-11).
use super::{App, Commands};

/// A message of the version: its line goes to the status bar; for the upgrade the text is
/// saved and zendo quits (COMP-3).
pub fn version_msg(app: &mut App, cmds: &mut Commands, msg: crate::core::version::Msg) {
    use crate::core::version::Out;
    for out in app.update.update(msg) {
        match out {
            Out::Flash(text) => crate::core::app::info::flash(app, text),
            Out::Quit => crate::core::app::conflict::quit(app, cmds),
        }
    }
}


