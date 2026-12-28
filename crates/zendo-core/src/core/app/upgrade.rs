//! The version component in the app: a newer zendo and the upgrade at the quit (CMD-11).
use super::{App, Commands};
use crate::core::app::{info, run_settings};
use crate::core::machine::version;

/// A message of the version: its line goes to the status bar; for the upgrade the text is
/// saved and zendo quits (COMP-3).
pub fn version_msg(app: &mut App, cmds: &mut Commands, msg: version::Msg) {
    use crate::core::machine::version::Out;
    for out in app.update.update(msg) {
        match out {
            Out::Flash(text) => info::flash(app, text),
            // The upgrade quits as the quit key does: first the question about the settings of
            // the run (KEEP-2).
            Out::Quit => run_settings::quit_key(app, cmds),
        }
    }
}
