//! The steps that a test takes without a key: a method of the state with the commands that it
//! asks for, the times of an input event and of a draw, and the telemetry log of the test.
use super::*;

impl Driver {
    /// The input thread read the next input event at `read`: its message has that time (RESP-1).
    pub fn input_at(&mut self, read: std::time::Instant) {
        self.read = Some(read);
    }

    /// The draw of the screen ended at `at`.
    pub fn drawn_at(&mut self, at: std::time::Instant) {
        self.send_at(Msg::Drawn, clock::at(at));
    }

    /// The text on the screen of the terminal in slot `n`, as its program printed it: the model
    /// has a snapshot only of a screen that shows.
    pub fn terminal_text(&self, n: usize) -> String {
        self.services.terminal_text(n)
    }

    /// The quit, as the loop runs it: with a terminal that runs, the first step asks the
    /// service for the facts of this moment, and the step after their answer decides.
    pub fn settle_quit(&mut self) -> bool {
        let mut quits = self.app.settle_quit();
        self.settle();
        if !quits && self.app.quit {
            quits = self.app.settle_quit();
            self.settle();
        }
        quits
    }

    /// The log of the actions of a test.
    pub fn set_telemetry(&mut self, telemetry: crate::telemetry::Telemetry) {
        self.services.telemetry = telemetry;
    }

    pub fn telemetry(&self) -> &crate::telemetry::Telemetry {
        &self.services.telemetry
    }

    pub fn telemetry_mut(&mut self) -> &mut crate::telemetry::Telemetry {
        &mut self.services.telemetry
    }

    /// The exit: the actions that wait get their events, and the log is written.
    pub fn end_telemetry(&mut self) {
        self.app.end_actions();
        self.settle();
        self.services.finish();
    }
}

/// A step that a test takes with no key: the method of the state, and then each command that it
/// asked for, as after a message.
macro_rules! settled {
    ($(fn $name:ident(&mut self $(, $arg:ident: $kind:ty)*) $(-> $out:ty)?;)*) => {
        impl Driver {
            $(pub fn $name(&mut self $(, $arg: $kind)*) $(-> $out)? {
                let out = self.app.$name($($arg),*);
                self.settle();
                out
            })*
        }
    };
}

settled! {
    fn save(&mut self);
    fn open_file(&mut self, path: PathBuf);
    fn toggle_tree(&mut self);
    fn open_find(&mut self);
    fn open_panel(&mut self);
    fn switch_session(&mut self, n: usize);
    fn sync_visit(&mut self);
    fn end_visit(&mut self);
    fn toggle_sound(&mut self);
    fn toggle_music(&mut self);
    fn answer_music(&mut self, keep: bool);
    fn reload(&mut self);
    fn reload_after_agent(&mut self);
    fn scan_tree(&mut self);
    fn load_structure(&mut self);
    fn start_tips(&mut self);
    fn board_quit(&mut self);
}
