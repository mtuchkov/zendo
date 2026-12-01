//! The version component in the app: a newer zendo and the upgrade at the quit (CMD-11).
use super::*;

impl App {
    /// A message of the version: its line goes to the status bar; for the upgrade the text is
    /// saved and zendo quits (COMP-3).
    pub fn version_msg(&mut self, msg: crate::core::version::Msg) {
        use crate::core::version::Out;
        for out in self.update.update(msg) {
            match out {
                Out::Flash(text) => self.flash(text),
                Out::Quit => {
                    if self.docs.writer.mode() == Mode::Write {
                        self.save();
                    }
                    self.quit = true;
                }
            }
        }
    }
}


