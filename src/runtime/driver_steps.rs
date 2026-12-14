//! The steps that a test takes without a key: a function of the state, with the commands that it
//! asks for, the times of an input event and of a draw, and the telemetry log of the test.
use super::{App, At, Cmd, Driver, Msg, PathBuf, clock};

impl Driver {
    /// The time of now on the clock of the driver: the clock of the machine and the time that the
    /// test let pass, so that the messages of a test only go forward (S81-60).
    pub fn now(&self) -> At {
        let at = self.frozen.unwrap_or_else(clock::now);
        let instant = (at.instant + self.passed).max(self.last.unwrap_or(at.instant));
        At {
            instant,
            local: at.local + chrono::Duration::from_std(instant - at.instant).unwrap_or_default(),
        }
    }

    /// A message of the test goes at `at`: never before the last one, so the time of the model
    /// only moves forward (S81-84).
    pub(in crate::runtime) fn went_to(&mut self, at: At) {
        debug_assert!(
            self.last.is_none_or(|last| at.instant >= last),
            "a message of the test goes before the last one: {:?} earlier",
            self.last
                .map(|last| last.saturating_duration_since(at.instant))
        );
        self.last = Some(self.last.map_or(at.instant, |last| last.max(at.instant)));
    }

    /// An event of the terminal that the input thread read at `read`: the time of its actions
    /// starts there (RESP-1), and its message has that time (MSG-3).
    pub fn input(&mut self, event: ratatui::crossterm::event::Event, read: std::time::Instant) {
        let msg = crate::runtime::terminal::message(event, &mut self.terminal.mouse);
        self.send_at(msg, clock::at(read));
    }

    /// The clock of the driver stops: from now on only `pass` moves it, so that a test of a time,
    /// as a pause of the pointer, does not depend on how fast the machine runs it.
    pub fn freeze(&mut self) {
        self.frozen = Some(clock::now());
    }

    /// The test lets `time` pass: each later message has a later time, and one timer message
    /// comes now, as the loop sends one when the time of the model comes.
    pub fn pass(&mut self, time: std::time::Duration) {
        self.passed += time;
        self.send(Msg::Tick);
    }

    /// A test opens files with `opener`, not in the program of the system.
    pub fn set_opener(&mut self, opener: fn(&std::path::Path) -> std::io::Result<()>) {
        self.context.opener = opener;
    }

    /// A step that a test takes with no message: `change` changes the state with the commands
    /// of a step, and each command that it asks for is done, as after a message.
    pub fn step<R>(
        &mut self,
        change: impl FnOnce(&mut App, &mut crate::core::app::Commands) -> R,
    ) -> R {
        let mut cmds = crate::core::app::Commands::default();
        let out = change(&mut self.app, &mut cmds);
        self.finish_at(cmds, self.now());
        out
    }

    /// A step of the core alone: its commands wait until the next step of the driver, as while
    /// the executor of the program still works on them.
    pub fn alone<R>(
        &mut self,
        change: impl FnOnce(&mut App, &mut crate::core::app::Commands) -> R,
    ) -> R {
        let (out, commands) = crate::core::app::step::run(&mut self.app, change);
        self.waiting.extend(commands);
        self.touched = true;
        out
    }

    /// The core asks for the move of `old` to `target`, as the title of a closed float does
    /// (FLOAT-20): its commands wait until the next step, as while the runtime works on them.
    pub fn move_asked(&mut self, old: &std::path::Path, target: &std::path::Path) {
        self.alone(|app, cmds| crate::core::app::files_apply::move_file(app, cmds, old, target));
    }

    /// Does the commands `commands`, which a test took from the core with `commands_of`, as
    /// after a message.
    pub fn perform_now(&mut self, commands: Vec<crate::core::app::Cmd>) {
        self.perform(commands, self.now());
    }

    /// The commands of the steps of the core alone that wait for the next step of the driver.
    pub fn waiting(&self) -> &[crate::core::app::Cmd] {
        &self.waiting
    }

    /// The end of a step: the parts that it changed, the overlays and the side panels follow
    /// them, as after a message (OVERLAY-1, SIDE-6), and each command of the step is done.
    pub(super) fn finish_at(&mut self, mut cmds: crate::core::app::Commands, at: At) {
        crate::core::app::fit::fit(&mut self.app, &mut cmds);
        let mut commands = std::mem::take(&mut self.waiting);
        commands.extend(crate::core::app::step::finish(&mut self.app, cmds));
        self.perform(commands, at);
    }

    /// Wait until the walk and the search of the find panel end, at most 30 s, far above their
    /// time; a test that waits longer fails, and says what it waited for.
    pub fn settle_find(&mut self) {
        self.settle();
        let end = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while crate::core::app::find::finding(&self.app) {
            assert!(
                std::time::Instant::now() < end,
                "not within 30 s: the end of the walk and the search of the find panel"
            );
            if let Some(msg) = self.services.wait(std::time::Duration::from_millis(50)) {
                self.send(msg);
            }
        }
    }

    /// The input thread read the next input event at `read`: its message has that time (RESP-1).
    pub fn input_at(&mut self, read: std::time::Instant) {
        self.read = Some(read);
    }

    /// The writer wrote at `at` a frame of the model as it is now: as in the loop, the frame is
    /// built after the messages (MSG-8), and the write names it (FRAME-7).
    pub fn drawn_at(&mut self, at: std::time::Instant) {
        self.send_at(Msg::Frame, clock::at(at));
        let frame = crate::core::app::count::frames(&self.app);
        self.send_at(Msg::Drawn { frame }, clock::at(at));
        self.sent = false;
    }

    /// The text on the screen of the terminal in slot `n`, as its program printed it: the model
    /// has a snapshot only of a screen that shows.
    pub fn terminal_text(&self, n: usize) -> String {
        self.services.terminal_text(n)
    }

    /// The text that the program of the terminal in slot `n` printed, with the lines that left its
    /// screen: a line that the program printed once stays in it while later lines scroll the
    /// screen, as the ticks of the mock command line do.
    pub fn terminal_printed(&self, n: usize) -> String {
        self.services.terminal_printed(n)
    }

    /// The quit, as the loop runs it: with a terminal that runs, the first step asks the
    /// service for the facts of this moment, and the step after their answer decides.
    pub fn settle_quit(&mut self) -> bool {
        let mut quits = self.step(crate::core::app::cli::settle_quit);
        if !quits && self.app.quit {
            quits = self.step(crate::core::app::cli::settle_quit);
        }
        quits
    }

    /// Each terminal stops, as at the quit (SESSIONS-6).
    pub fn stop_all(&mut self) {
        self.agent_msg(crate::core::agent::Msg::TermIo(
            crate::core::terms_io::Msg::StopAll,
        ));
    }

    /// The agent process stops, as when it ends by itself: its exit comes through the inbox,
    /// after its other events. A test that fakes the exit while the process runs gets a second
    /// exit later, when the next start of the agent ends the old process.
    pub fn stop_agent(&mut self) {
        self.services.stop_agent();
    }

    /// Bytes for the program of slot `n`.
    pub fn term_write(&mut self, n: usize, bytes: &[u8]) {
        self.agent_msg(crate::core::agent::Msg::TermIo(
            crate::core::terms_io::Msg::Write {
                n,
                bytes: bytes.to_vec(),
            },
        ));
    }

    /// Start the shell of terminal `i` in `root`, if it does not run (TERM-12).
    pub fn open_shell(&mut self, i: usize, root: &std::path::Path) {
        self.agent_msg(crate::core::agent::Msg::TermIo(
            crate::core::terms_io::Msg::OpenShell {
                i,
                root: root.to_path_buf(),
            },
        ));
    }

    /// Put `command` into the shell of terminal `i` when its prompt is ready; `run`: and press
    /// `enter` (TERM-1, TERM-21).
    pub fn term_put(&mut self, i: usize, command: &str, run: bool) {
        self.agent_msg(crate::core::agent::Msg::Terms(
            crate::core::terms_io::choice::Msg::PutInto {
                i,
                command: command.to_string(),
                run,
            },
        ));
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
        self.step(crate::core::app::count::end_actions);
        self.services.telemetry.finish();
    }
}

impl Driver {
    /// After a write of a document, the message of the writer of the program: the writes of its
    /// path ended up to this one (S76-21).
    pub(super) fn ended_of(&mut self, command: &Cmd) -> Option<Msg> {
        let path = crate::runtime::writer::write_path(command)?;
        let done = self.ended.entry(path.clone()).or_default();
        *done += 1;
        Some(Msg::Docs(crate::core::docs::News::Writes(
            crate::core::writes::News::Ended {
                path: path.clone(),
                done: *done,
            },
        )))
    }
}

/// A step that a test takes with no key: the function of the state after `=`, and then each
/// command that it asked for, as after a message.
macro_rules! settled {
    ($(fn $name:ident(&mut self $(, $arg:ident: $kind:ty)*) $(-> $out:ty)? = $step:path;)*) => {
        impl Driver {
            $(pub fn $name(&mut self $(, $arg: $kind)*) $(-> $out)? {
                self.step(|app, cmds| $step(app, cmds $(, $arg)*))
            })*
        }
    };
}

settled! {
    fn save(&mut self) = crate::core::app::files::save;
    fn focus_on(&mut self, pane: crate::core::app::Focus) = crate::core::app::input::focus_on;
    fn quit(&mut self) = crate::core::app::input::quit;
    fn open_file(&mut self, path: PathBuf) = crate::core::app::files::open_file;
    fn open_in_tab(&mut self, path: PathBuf, line: Option<u32>) = crate::core::app::note_tabs::open_in_tab;
    fn toggle_tree(&mut self) = crate::core::app::modes::toggle_tree;
    fn open_find(&mut self) = crate::core::app::find::open_find;
    fn open_panel(&mut self) = crate::core::app::chat::open_panel;
    fn switch_session(&mut self, n: usize) = crate::core::app::chat::switch_session;
    fn sync_visit(&mut self) = crate::core::app::work::sync_visit;
    fn end_visit(&mut self) = crate::core::app::work::end_visit;
    fn reload(&mut self) = crate::core::app::files::reload;
    fn scan_tree(&mut self) = crate::core::app::info::scan_tree;
    fn load_structure(&mut self) = crate::core::app::tree::load_structure;
    fn tips_msg(&mut self, msg: crate::core::tips::Msg) = crate::core::app::tips::tips_msg;
    fn agent_msg(&mut self, msg: crate::core::agent::Msg) = crate::core::app::events::agent_msg;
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
            Cmd::Attention(_) | Cmd::Fonts(crate::core::fonts::Cmd::Escape(_)) => Ok(None),
            Cmd::Copy(text) => {
                self.copied = Some(text);
                Ok(None)
            }
            Cmd::Pointer(ask) => Ok(Some(crate::runtime::pointer::screen_text(
                self.frame.as_ref(),
                &self.mouse,
                ask,
            ))),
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
