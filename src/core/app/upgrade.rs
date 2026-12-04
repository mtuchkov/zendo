//! The version component in the app: a newer zendo and the upgrade at the quit (CMD-11).
use super::*;

/// A message of the version: its line goes to the status bar; for the upgrade the text is
/// saved and zendo quits (COMP-3).
pub fn version_msg(app: &mut App, cmds: &mut Commands, msg: crate::core::version::Msg) {
    use crate::core::version::Out;
    for out in app.update.update(msg) {
        match out {
            Out::Flash(text) => crate::core::app::info::flash(app, text),
            Out::Quit => {
                if app.docs.writer().mode() == Mode::Write {
                    crate::core::app::files::save(app, cmds);
                }
                app.quit = true;
            }
        }
    }
}


