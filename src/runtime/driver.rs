//! A core with a runtime on the calling thread: a message goes into `update`, and its commands
//! are done at once, before the call returns. The tests use it: after a key, the state is what
//! the user would see when each command ended.
use std::collections::VecDeque;
use std::ops::{Deref, DerefMut};
use std::path::PathBuf;

use ratatui::crossterm::event::{KeyEvent, MouseEvent};

use super::clock;
use super::perform::{Context, perform};
use crate::agent::Event;
use crate::app::{App, At, Cmd, Config, Msg};

pub struct Driver {
    app: App,
    context: Context,
    services: super::services::Services,
    /// The messages of the services and of the commands that take long: the events of the
    /// agent, the answers of the light model.
    inbox: tokio::sync::mpsc::UnboundedReceiver<Msg>,
    sink: tokio::sync::mpsc::UnboundedSender<Msg>,
    /// The scans of the process tree that the core wants, and the time of the last one: the
    /// driver scans at a tick, at most once a second, so that a test gets no old scan.
    procs: (bool, Vec<u32>),
    scanned: Option<std::time::Instant>,
    /// The time at which the input thread read the next input event, when a test gives it.
    read: Option<std::time::Instant>,
}

impl Driver {
    pub fn new(config: Config) -> anyhow::Result<Self> {
        let context = Context::new(config.root.clone());
        let (sink, inbox) = tokio::sync::mpsc::unbounded_channel();
        let mut driver = Self { app: App::new(config)?, context, services: super::services::Services::new(sink.clone()), inbox, sink, procs: Default::default(), scanned: None, read: None };
        driver.settle();
        Ok(driver)
    }

    /// The scans of the file tree are done: the driver does each command before a call returns.
    pub fn settle_tree(&mut self) {
        self.settle();
    }

    /// The core alone: a step on it leaves its commands waiting until `settle`, as while the
    /// executor of the program still works on them.
    /// A test opens files with `opener`, not in the program of the system.
    pub fn set_opener(&mut self, opener: fn(&std::path::Path) -> std::io::Result<()>) {
        self.context.opener = opener;
    }

    pub fn core(&mut self) -> &mut App {
        &mut self.app
    }

    /// One message with the time of now, and each command that it asks for.
    pub fn send(&mut self, msg: Msg) {
        let input = matches!(msg, Msg::Key(_) | Msg::Paste(_) | Msg::Mouse(_) | Msg::Focus(_));
        let read = self.read.take_if(|_| input);
        self.send_at(msg, read.map_or_else(clock::now, clock::at));
    }

    /// The input thread read the next input event at `read`: its message has that time (RESP-1).
    pub fn input_at(&mut self, read: std::time::Instant) {
        self.read = Some(read);
    }

    /// The draw of the screen ended at `at`.
    pub fn drawn_at(&mut self, at: std::time::Instant) {
        self.send_at(Msg::Drawn, clock::at(at));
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

    /// One message with a time that the caller gives: a test of what the time changes.
    pub fn send_at(&mut self, msg: Msg, at: At) {
        let commands = self.app.update(msg, at);
        self.perform(commands, at);
    }

    /// Does the commands that a direct call of a test left in the core, as `send` does for a
    /// message.
    pub fn settle(&mut self) {
        self.settle_at(clock::now());
    }

    fn settle_at(&mut self, at: At) {
        let commands = self.app.take_out();
        self.perform(commands, at);
    }

    /// Each command at once, and the messages of its result, until none is left. The results
    /// come at the time `at` of the message that asked for them: the driver takes no time.
    fn perform(&mut self, commands: Vec<Cmd>, at: At) {
        let mut waiting: VecDeque<Cmd> = commands.into();
        while let Some(command) = waiting.pop_front() {
            // A test rings no bell and does not change the clipboard of the machine.
            if matches!(command, Cmd::Ring | Cmd::Copy(_)) {
                continue;
            }
            if let Cmd::WatchProcs { wanted, groups } = command {
                // As the scanner of the program: the first scan comes a second after the core
                // wanted it.
                if wanted && !self.procs.0 {
                    self.scanned = Some(std::time::Instant::now());
                }
                self.procs = (wanted, groups);
                continue;
            }
            let Some(command) = self.services.take(command) else { continue };
            // A question to the light model takes its time: its answer comes later, as in the
            // program, and the step that asked does not wait (REKEY-4).
            if matches!(command, Cmd::AskApi { .. } | Cmd::CheckApi(_)) {
                let (sink, context) = (self.sink.clone(), self.context.clone());
                std::thread::spawn(move || perform(command, &context).into_iter().for_each(|msg| drop(sink.send(msg))));
                continue;
            }
            for msg in perform(command, &self.context) {
                waiting.extend(self.app.update(msg, at));
            }
        }
    }

    /// An event of the terminal that the input thread read at `read`: the time of its actions
    /// starts there (RESP-1), and its message has that time (MSG-3).
    pub fn input(&mut self, event: ratatui::crossterm::event::Event, read: std::time::Instant) {
        if let Some(msg) = crate::tui::message(event) {
            self.send_at(msg, clock::at(read));
        }
    }

    /// One frame, at the time of now.
    pub fn draw(&mut self, frame: &mut ratatui::Frame) {
        self.draw_at(frame, clock::now());
    }

    pub fn draw_at(&mut self, frame: &mut ratatui::Frame, at: At) {
        self.settle_at(at);
        // A terminal that printed wakes the loop, and its screen comes before the frame.
        if let Some(msg) = self.services.screens() {
            self.send_at(msg, at);
        }
        self.app.draw(frame, at);
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        self.send(Msg::Key(key));
    }

    pub fn on_paste(&mut self, text: String) {
        self.send(Msg::Paste(text));
    }

    pub fn on_mouse(&mut self, event: MouseEvent) {
        self.send(Msg::Mouse(event));
    }

    pub fn on_focus(&mut self, focused: bool) {
        self.send(Msg::Focus(focused));
    }

    pub fn on_agent(&mut self, event: Event) {
        self.send(Msg::Agent(event));
    }

    /// A tick; what the find service has comes first, as the loop takes it. The events of the
    /// agent do not come with a tick: a test decides when the core gets them.
    pub fn tick(&mut self) {
        self.poll_find();
        self.poll_terminals();
        let due = self.scanned.is_none_or(|at| at.elapsed() >= std::time::Duration::from_secs(1));
        if self.procs.0 && due {
            self.scanned = Some(std::time::Instant::now());
            self.send(super::services::scan(&self.procs.1.clone()));
        }
        self.send(Msg::Tick);
    }

    /// Scan the process tree now, with the terminals as they are now.
    pub fn scan_background_now(&mut self) {
        self.settle();
        self.poll_terminals();
        let groups: Vec<u32> = self.app.bg.list.iter().map(|b| b.pgid).collect();
        self.send(super::services::scan(&groups));
    }

    /// Take what is new in the terminals, and the screens that changed, as the loop does.
    pub fn poll_terminals(&mut self) {
        let news = [self.services.term_news(), self.services.screens()];
        news.into_iter().flatten().for_each(|msg| self.send(msg));
    }

    /// Give the core the messages that came from the agent and the light model, without a wait.
    pub fn take_messages(&mut self) {
        while let Ok(msg) = self.inbox.try_recv() {
            self.send(msg);
        }
    }

    /// Wait at most `wait` for the next message of a service, an event of the agent, and give
    /// it to the core. False when none came.
    pub async fn next_message(&mut self, wait: std::time::Duration) -> bool {
        match tokio::time::timeout(wait, self.inbox.recv()).await {
            Ok(Some(msg)) => {
                self.send(msg);
                true
            }
            _ => false,
        }
    }

    /// Take what the find service has now.
    pub fn poll_find(&mut self) {
        self.services.poll().into_iter().for_each(|msg| self.send(msg));
    }

    /// Wait until the walk and the search of the find panel end, at most ten seconds.
    pub fn settle_find(&mut self) {
        self.settle();
        for _ in 0..200 {
            if !self.app.finding() {
                break;
            }
            if let Some(msg) = self.services.wait(std::time::Duration::from_millis(50)) {
                self.send(msg);
            }
        }
    }

    pub fn edge_scroll(&mut self) {
        self.send(Msg::Pulse);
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
    fn settle_quit(&mut self) -> bool;
    fn toggle_sound(&mut self);
    fn toggle_music(&mut self);
    fn answer_music(&mut self, keep: bool);
    fn reload(&mut self);
    fn reload_after_agent(&mut self);
    fn scan_tree(&mut self);
    fn load_structure(&mut self);
    fn start_tips(&mut self);
}

/// A test reads the state as the user sees it, and sets up a state that no key reaches.
impl Deref for Driver {
    type Target = App;

    fn deref(&self) -> &App {
        &self.app
    }
}

impl DerefMut for Driver {
    fn deref_mut(&mut self) -> &mut App {
        &mut self.app
    }
}
