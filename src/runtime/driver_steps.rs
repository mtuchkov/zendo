//! The steps that a test takes without a key: a function of the state, with the commands that it
//! asks for, the times of an input event and of a draw, and the telemetry log of the test.
use super::{App, At, Cmd, Driver, Msg, PathBuf, clock};
use crate::core::app::{Commands, Focus, ViewMsg, count, find as app_find, fit, query, step};
use crate::core::docs::{EditorPlain, FindPlain, LibraryPlain, PlainMsg, WorkPlain};
use crate::core::shared::FileRequest as Request;
use crate::core::terms_io::choice;
use crate::core::{agent, app, copies, ending, pointer as core_pointer, terms_io, tree, writes};
use crate::runtime::pointer::Mouse;
use crate::runtime::{pointer, terminal, writer};
use crate::telemetry;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event;
use std::path::Path;
use std::time::{Duration, Instant};
use std::{io, mem};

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
    pub fn input(&mut self, event: event::Event, read: Instant) {
        let msg = terminal::message(event, &mut self.terminal.mouse);
        self.send_at(msg, clock::at(read));
    }

    /// The clock of the driver stops: from now on only `pass` moves it, so that a test of a time,
    /// as a pause of the pointer, does not depend on how fast the machine runs it.
    pub fn freeze(&mut self) {
        self.frozen = Some(clock::now());
    }

    /// The test lets `time` pass: each later message has a later time, and one timer message
    /// comes now, as the loop sends one when the time of the model comes.
    pub fn pass(&mut self, time: Duration) {
        self.passed += time;
        self.send(Msg::Tick);
    }

    /// A test opens files with `opener`, not in the program of the system.
    pub fn set_opener(&mut self, opener: fn(&Path) -> io::Result<()>) {
        self.context.opener = opener;
    }

    /// A step that a test takes with no message: `change` changes the state with the commands
    /// of a step, and each command that it asks for is done, as after a message, at the time of
    /// the steps (`step_time`).
    pub fn step<R>(&mut self, change: impl FnOnce(&mut App, &mut Commands) -> R) -> R {
        let mut cmds = Commands::default();
        let out = change(&mut self.app, &mut cmds);
        self.finish_at(cmds, self.step_time());
        out
    }

    /// A step of the core alone: its commands wait until the next step of the driver, as while
    /// the executor of the program still works on them.
    pub fn alone<R>(&mut self, change: impl FnOnce(&mut App, &mut Commands) -> R) -> R {
        let (out, commands) = step::run(&mut self.app, change);
        self.waiting.extend(commands);
        self.touched = true;
        out
    }

    /// The core asks for the move of `old` to `target`, as the title of a closed float does
    /// (FLOAT-20): the library passes the message up to the root, and its commands wait until the
    /// next step, as while the runtime works on them.
    pub fn move_asked(&mut self, old: &Path, target: &Path) {
        let (old, target) = (old.to_path_buf(), target.to_path_buf());
        let request = LibraryPlain::Request(Request::MoveFile { old, target });
        let msg = Msg::docs(PlainMsg::Library(request));
        let at = self.step_time();
        let commands = self.commands_of(msg, at);
        self.waiting.extend(commands);
    }

    /// Does the commands `commands`, which a test took from the core with `commands_of`, as
    /// after a message, at the time of the steps (`step_time`).
    pub fn perform_now(&mut self, commands: Vec<app::Cmd>) {
        self.perform(commands, self.step_time());
    }

    /// A message of a test whose commands the executor still works on, at the time of the steps
    /// (`step_time`): they wait until the next step of the driver, and a test reads them with
    /// `waiting` (TICKET-1).
    pub fn send_waiting(&mut self, msg: Msg) {
        let at = self.step_time();
        self.send_waiting_at(msg, at);
    }

    /// `send_waiting` at the time `at`, as an input event that the test gives a time.
    pub fn send_waiting_at(&mut self, msg: Msg, at: At) {
        let commands = self.commands_of(msg, at);
        self.waiting.extend(commands);
        (self.sent, self.touched) = (true, true);
    }

    /// The open of `path`, whose read waits until the next step of the driver, as while the
    /// runtime reads the file.
    pub fn open_waiting(&mut self, path: PathBuf) {
        let request = LibraryPlain::Request(Request::OpenFile(path));
        self.send_waiting(Msg::docs(PlainMsg::Library(request)));
    }

    /// The commands of the steps of the core alone that wait for the next step of the driver.
    pub fn waiting(&self) -> &[app::Cmd] {
        &self.waiting
    }

    /// The end of a step: the parts that it changed, the overlays and the side panels follow
    /// them, as after a message (OVERLAY-1, SIDE-6), and each command of the step is done.
    pub(super) fn finish_at(&mut self, mut cmds: Commands, at: At) {
        fit::fit(&mut self.app, &mut cmds);
        let mut commands = mem::take(&mut self.waiting);
        commands.extend(step::finish(&mut self.app, cmds));
        self.perform(commands, at);
    }

    /// Wait until the walk and the search of the find panel end, at most 30 s, far above their
    /// time; a test that waits longer fails, and says what it waited for.
    pub fn settle_find(&mut self) {
        self.settle();
        let end = Instant::now() + Duration::from_secs(30);
        while app_find::finding(&self.app) {
            assert!(
                Instant::now() < end,
                "not within 30 s: the end of the walk and the search of the find panel"
            );
            if let Some(msg) = self.services.wait(Duration::from_millis(50)) {
                self.send(msg);
            }
        }
    }

    /// The input thread read the next input event at `read`: its message has that time (RESP-1).
    pub fn input_at(&mut self, read: Instant) {
        self.read = Some(read);
    }

    /// The writer wrote at `at` a frame of the model as it is now: as in the loop, the frame is
    /// built after the messages (MSG-8), and the write names it (FRAME-7).
    pub fn drawn_at(&mut self, at: Instant) {
        self.send_at(Msg::Frame, clock::at(at));
        let frame = count::frames(&self.app);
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
    /// service for the facts of this moment, and the step after their answer decides. The
    /// ending runs the steps of the quit, and the query `quits` gives what they decided (CORE-3).
    pub fn settle_quit(&mut self) -> bool {
        self.send_step(Msg::Ending(ending::Msg::Settle));
        let mut quits = query::quits(self);
        if !quits && self.app.quit {
            self.send_step(Msg::Ending(ending::Msg::Settle));
            quits = query::quits(self);
        }
        quits
    }

    /// Each terminal stops, as at the quit (SESSIONS-6).
    pub fn stop_all(&mut self) {
        self.agent_msg(agent::Msg::TermIo(terms_io::Msg::StopAll));
    }

    /// The agent process stops, as when it ends by itself: its exit comes through the inbox,
    /// after its other events. A test that fakes the exit while the process runs gets a second
    /// exit later, when the next start of the agent ends the old process.
    pub fn stop_agent(&mut self) {
        self.services.stop_agent();
    }

    /// Bytes for the program of slot `n`.
    pub fn term_write(&mut self, n: usize, bytes: &[u8]) {
        self.agent_msg(agent::Msg::TermIo(terms_io::Msg::Write {
            n,
            bytes: bytes.to_vec(),
        }));
    }

    /// Start the shell of terminal `i` in `root`, if it does not run (TERM-12).
    pub fn open_shell(&mut self, i: usize, root: &Path) {
        self.agent_msg(agent::Msg::TermIo(terms_io::Msg::OpenShell {
            i,
            root: root.to_path_buf(),
        }));
    }

    /// Put `command` into the shell of terminal `i` when its prompt is ready; `run`: and press
    /// `enter` (TERM-1, TERM-21).
    pub fn term_put(&mut self, i: usize, command: &str, run: bool) {
        self.agent_msg(agent::Msg::Terms(choice::Msg::PutInto {
            i,
            command: command.to_string(),
            run,
        }));
    }

    /// The log of the actions of a test.
    pub fn set_telemetry(&mut self, telemetry: telemetry::Telemetry) {
        self.services.telemetry = telemetry;
    }

    pub fn telemetry(&self) -> &telemetry::Telemetry {
        &self.services.telemetry
    }

    pub fn telemetry_mut(&mut self) -> &mut telemetry::Telemetry {
        &mut self.services.telemetry
    }

    /// The exit: the actions that wait get their events, and the log is written.
    pub fn end_telemetry(&mut self) {
        self.send_step(Msg::Ending(ending::Msg::EndActions));
        self.services.telemetry.finish();
    }
}

impl Driver {
    /// After a write of a document, the message of the writer of the program: the writes of its
    /// path ended up to this one (S76-21).
    pub(super) fn ended_of(&mut self, command: &Cmd) -> Option<Msg> {
        let path = writer::write_path(command)?;
        let done = self.ended.entry(path.clone()).or_default();
        *done += 1;
        Some(Msg::docs(writes::News::Ended {
            path: path.clone(),
            done: *done,
        }))
    }
}

/// The requests that a test makes with no key: each is a message of the child that owns the work,
/// which its parent wraps (COMP-5) and which the child passes up to the root (decision D3 of
/// #188). The driver names no function of the core for them.
impl Driver {
    pub fn save(&mut self) {
        self.docs_msg(PlainMsg::Editor(EditorPlain::Save));
    }

    pub fn focus_on(&mut self, pane: Focus) {
        self.send_step(Msg::Mouse(core_pointer::Msg::Focus(pane)));
    }

    pub fn quit(&mut self) {
        self.send_step(Msg::Ending(ending::Msg::Quit));
    }

    pub fn open_file(&mut self, path: PathBuf) {
        self.docs_msg(PlainMsg::Library(LibraryPlain::Request(Request::OpenFile(
            path,
        ))));
    }

    pub fn open_in_tab(&mut self, path: PathBuf, line: Option<u32>) {
        let request = Request::OpenInTab { path, line };
        self.docs_msg(PlainMsg::Library(LibraryPlain::Request(request)));
    }

    pub fn toggle_tree(&mut self) {
        self.tree(tree::Msg::Toggle);
    }

    pub fn open_find(&mut self) {
        self.docs_msg(PlainMsg::Find(FindPlain::Show));
    }

    pub fn open_panel(&mut self) {
        self.agent_msg(agent::Msg::View(ViewMsg::Open));
    }

    pub fn switch_session(&mut self, n: usize) {
        self.agent_msg(agent::Msg::Terms(choice::Msg::Session(n)));
    }

    pub fn sync_visit(&mut self) {
        self.docs_msg(PlainMsg::Work(WorkPlain::SyncVisit));
    }

    pub fn end_visit(&mut self) {
        self.docs_msg(PlainMsg::Work(WorkPlain::EndVisit));
    }

    pub fn reload(&mut self) {
        self.docs_msg(PlainMsg::Library(LibraryPlain::Reload));
    }

    pub fn scan_tree(&mut self) {
        self.tree(tree::Msg::Fill);
    }

    /// Ask for `project-structure.toml` of the repository again.
    pub fn load_structure(&mut self) {
        let root = self.cfg.root.clone();
        self.tree(tree::Msg::LoadStructure(root));
    }
}

/// The terminal of a test: the cells of its last frame, and the text that zendo copied.
#[derive(Default)]
pub(in crate::runtime) struct Terminal {
    pub(super) frame: Option<Buffer>,
    /// The elements of the last frame, for the mouse.
    pub(in crate::runtime) mouse: Mouse,
    copied: Option<String>,
}

impl Terminal {
    /// The commands that the loop of the program does itself, with its terminal: the answer of
    /// one, if it has an answer. Each other command comes back. The text of a mouse selection
    /// is in the cells of the last frame (MOUSE-2).
    pub(super) fn take(&mut self, command: Cmd) -> Result<Option<Msg>, Box<Cmd>> {
        match command {
            Cmd::Safe(app::SafeCmd::Attention(_) | app::SafeCmd::Fonts(_)) => Ok(None),
            Cmd::Copies(copies::Cmd::Copy(text)) => {
                self.copied = Some(text);
                Ok(None)
            }
            Cmd::Pointer(ask) => Ok(Some(pointer::screen_text(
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
