//! The steps that a test takes without a key: a function of the state, with the commands that it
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
        let mut quits = crate::app::cli::settle_quit(&mut self.app);
        self.settle();
        if !quits && self.app.quit {
            quits = crate::app::cli::settle_quit(&mut self.app);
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
        crate::app::count::end_actions(&mut self.app);
        self.settle();
        self.services.finish();
    }
}

/// A step that a test takes with no key: the function of the state after `=`, and then each
/// command that it asked for, as after a message.
macro_rules! settled {
    ($(fn $name:ident(&mut self $(, $arg:ident: $kind:ty)*) $(-> $out:ty)? = $step:path;)*) => {
        impl Driver {
            $(pub fn $name(&mut self $(, $arg: $kind)*) $(-> $out)? {
                let out = $step(&mut self.app $(, $arg)*);
                self.settle();
                out
            })*
        }
    };
}

settled! {
    fn save(&mut self) = crate::app::files::save;
    fn open_file(&mut self, path: PathBuf) = crate::app::files::open_file;
    fn toggle_tree(&mut self) = crate::app::tree::toggle_tree;
    fn open_find(&mut self) = crate::app::find::open_find;
    fn open_panel(&mut self) = crate::app::chat::open_panel;
    fn switch_session(&mut self, n: usize) = crate::app::chat::switch_session;
    fn sync_visit(&mut self) = crate::agent::work::sync_visit;
    fn end_visit(&mut self) = crate::agent::work::end_visit;
    fn attention_msg(&mut self, msg: crate::core::attention::Msg) = crate::app::attention::attention_msg;
    fn music_msg(&mut self, msg: crate::core::music::Msg) = crate::app::music::music_msg;
    fn reload(&mut self) = crate::app::files::reload;
    fn scan_tree(&mut self) = crate::app::info::scan_tree;
    fn load_structure(&mut self) = crate::app::tree::load_structure;
    fn tips_msg(&mut self, msg: crate::core::tips::Msg) = crate::app::tips::tips_msg;
    fn agent_msg(&mut self, msg: crate::core::agent::Msg) = crate::app::events::agent_msg;
}

/// The terminal of a test: the cells of its last frame, and the text that zendo copied.
#[derive(Default)]
pub(in crate::runtime) struct Terminal {
    pub(super) frame: Option<ratatui::buffer::Buffer>,
    /// The elements of the last frame, for the mouse.
    pub(in crate::runtime) mouse: crate::runtime::pointer::Mouse,
    copied: Option<String>,
}

impl Terminal {
    /// The commands that the loop of the program does itself, with its terminal: the answer of
    /// one, if it has an answer. Each other command comes back. The text of a mouse selection
    /// is in the cells of the last frame (MOUSE-2).
    pub(super) fn take(&mut self, command: Cmd) -> Result<Option<Msg>, Box<Cmd>> {
        match command {
            Cmd::Ring | Cmd::Escape(_) => Ok(None),
            Cmd::Copy(text) => {
                self.copied = Some(text);
                Ok(None)
            }
            Cmd::ReadScreen(selection) => Ok(Some(crate::runtime::pointer::screen_text(self.frame.as_ref(), &self.mouse, &selection))),
            other => Err(Box::new(other)),
        }
    }
}

impl Driver {
    /// The text that zendo put on the clipboard last, until a test takes it.
    pub fn clip(&self) -> Option<&str> {
        self.terminal.copied.as_deref()
    }

    pub fn take_clip(&mut self) -> Option<String> {
        self.terminal.copied.take()
    }
}
