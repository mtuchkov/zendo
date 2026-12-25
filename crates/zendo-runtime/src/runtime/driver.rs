//! A core with a runtime on the calling thread: a message goes into `update`, and its commands
//! are done at once, before the call returns. The tests use it: after a key, the state is what
//! the user would see when each command ended.
use crate::core::app::query;
use crate::core::shared::agent::api::Light;
use crate::core::shared::backup_io;
use crate::core::shared::find_io;
use std::collections::{HashMap, VecDeque};
use std::ops::Deref;
use std::path::PathBuf;

use crate::keys::{KeyEvent, MouseEvent};

use super::platform::clock;
use super::platform::perform::{Context, perform};
use crate::core::app::{App, At, Cmd, Config, Msg, SafeCmd, fit, lsp, new, step, sub};
use crate::core::screen::{pointer, rekey};
use crate::core::shared::agent::Event;
use crate::core::{agent, app, docs};
use crate::runtime::agent::perform_board;
use crate::runtime::platform::syntax_load;
use crate::setup::config::{self, layers};
use std::time::{Duration, Instant};
use std::{mem, thread};
use tokio::sync::mpsc;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use zendo_core::core::shared::session::TermCmd;

pub struct Driver {
    app: App,
    pub(in crate::runtime) context: Context,
    services: super::platform::services::Services,
    /// The messages of the services and of the commands that take long: the events of the
    /// agent, the answers of the light model.
    inbox: UnboundedReceiver<Msg>,
    sink: UnboundedSender<Msg>,
    /// When the driver scanned the process tree last, and since when the core wants the scans:
    /// the driver has no source threads. It scans at a tick, at most once a second and first a
    /// second after the subscription came, as the source of the program does.
    scanned: Option<Instant>,
    /// The time at which the input thread read the next input event, when a test gives it.
    read: Option<Instant>,
    /// The source of the board, which the driver steps at a tick.
    board: super::platform::sources::BoardEye,
    /// The place in the journal of the board: the driver does each ask at once, as a batch.
    journal: perform_board::Cursor,
    /// The sources of the screens of the terminals that show.
    ptys: super::platform::sources::PtySubs,
    /// What the terminal of the test has: its last frame, and its clipboard.
    pub(in crate::runtime) terminal: steps::Terminal,
    /// The commands of the messages of a test that the executor still works on (`send_waiting`).
    waiting: Vec<Cmd>,
    /// Messages came since the last draw: the next draw sends the message of the frame first,
    /// as the loop does (MSG-8).
    sent: bool,
    /// Commands wait: the next draw does them first.
    touched: bool,
    /// A test arranged the model with no message: the next draw or settle corrects it with a
    /// message that changes nothing, as `update` corrects a model after a message. That message
    /// is a message for MSG-8: the next draw sends `Frame` after it. Each other message of a
    /// test, also the one of `commands_of`, corrects the model as well; that one marks no `Frame`.
    arranged: bool,
    /// The writes of each path that the driver did, as the writer of the program counts them.
    ended: HashMap<PathBuf, u64>,
    /// The files whose title the find panel asked the runtime for, in the order of the asks.
    pub(in crate::runtime) titles: Vec<PathBuf>,
    /// The time that a test let pass: the clock of the driver only moves forward (S81-60).
    pub(in crate::runtime) passed: Duration,
    /// The time of the last message: a test sends no message before it (S81-84).
    pub(in crate::runtime) last: Option<Instant>,
    /// The clock of the machine when a test stopped the clock of the driver: then only `pass`
    /// moves it.
    pub(in crate::runtime) frozen: Option<At>,
}

impl Driver {
    /// The app of `config`, started as the program starts it: the runtime reads the config file,
    /// `init` gives the first model, and each first command is done before this returns. No
    /// agent starts: a test starts it with its first question.
    pub fn new(config: Config) -> anyhow::Result<Self> {
        Self::on_machine(config, super::platform::machine())
    }

    /// `new` on the machine `machine` of the test: its fonts and its message board, as a start
    /// gets them from the system. The settings are read under the locks of the context (A3R-82).
    pub fn on_machine(config: Config, machine: app::Machine) -> anyhow::Result<Self> {
        // No rule of the global gitignore of the machine changes a test (TABS-22).
        let context = Context {
            global_ignore: false,
            ..Context::new(config.root.clone())
        };
        let user = layers::load_in(
            &context.locks,
            &config.user_config,
            &config.agent_env.sources(),
        )
        .cfg;
        syntax_load::init(
            user.highlight.as_ref(),
            &config.user_config.with_file_name("syntaxes"),
        );
        let at = clock::now();
        let (app, first) = new::init(
            config,
            &config::settings_of(&user, &context.locks),
            machine,
            at,
            super::platform::app_identity(),
            false,
        );
        let (sink, inbox) = mpsc::unbounded_channel();
        let mut driver = Self {
            services: super::platform::services::Services::new(sink.clone(), context.locks.clone()),
            app,
            context,
            inbox,
            sink,
            scanned: None,
            read: None,
            board: Default::default(),
            journal: Default::default(),
            ptys: Default::default(),
            terminal: Default::default(),
            waiting: Vec::new(),
            sent: false,
            touched: false,
            arranged: false,
            ended: Default::default(),
            titles: Vec::new(),
            passed: Duration::ZERO,
            last: None,
            frozen: None,
        };
        driver.perform(first, at);
        driver.settle();
        Ok(driver)
    }

    /// One message with the time of now, and each command that it asks for.
    pub fn send(&mut self, msg: Msg) {
        let input = matches!(
            msg,
            Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_) | Msg::Focus(_)
        );
        let read = self.read.take_if(|_| input);
        let at = read.map_or_else(|| self.now(), clock::at);
        self.send_at(msg, at);
    }

    /// One message with a time that the caller gives: a test of what the time changes.
    pub fn send_at(&mut self, msg: Msg, at: At) {
        self.went_to(at);
        (self.sent, self.arranged) = (true, false);
        let mut commands = mem::take(&mut self.waiting);
        commands.extend(step::update(&mut self.app, msg, at));
        self.perform(commands, at);
    }

    /// Does the commands of the messages whose commands wait (`send_waiting`), as `send` does for
    /// a message, at the time of the steps (`step_time`).
    pub fn settle(&mut self) {
        self.settle_at(self.step_time());
    }

    fn settle_at(&mut self, at: At) {
        let mut commands = mem::take(&mut self.waiting);
        if mem::take(&mut self.arranged) {
            commands.extend(step::update(&mut self.app, Msg::Highlighted, at));
            self.sent = true;
        }
        self.perform(commands, at);
    }

    /// Each command at once, and the messages of its result, until none is left. The results
    /// come at the time `at` of the message that asked for them: the driver takes no time.
    fn perform(&mut self, commands: Vec<Cmd>, at: At) {
        let mut waiting: VecDeque<Cmd> = commands.into();
        while let Some(command) = waiting.pop_front() {
            // Each command is done at once, so no task waits when a cancel comes (TICKET-8).
            if matches!(command, Cmd::Safe(SafeCmd::Cancel(..))) {
                continue;
            }
            // A test rings no bell and does not change the clipboard of the machine: the
            // terminal of the test takes what goes to the terminal.
            let command = match self.terminal.take(command) {
                Err(command) => *command,
                Ok(answer) => {
                    let commands: Vec<Cmd> = answer
                        .into_iter()
                        .flat_map(|news| step::update(&mut self.app, Msg::Mouse(news), at))
                        .collect();
                    waiting.extend(commands);
                    continue;
                }
            };
            // The facts of the terminals for the quit come at once, not through the inbox.
            if let Cmd::Agent(agent::Cmd::Term(TermCmd::Tell { ticket })) = command {
                let told = Msg::agent(self.services.tell_terms(ticket));
                waiting.extend(step::update(&mut self.app, told, at));
                continue;
            }
            // An ask of the board is done at once, in place of the journal worker (ADR 0021).
            if let Cmd::Agent(agent::Cmd::Board(ask)) = command {
                let answers = self.journal.batch(vec![ask]).into_iter().map(Msg::agent);
                waiting.extend(answers.flat_map(|msg| step::update(&mut self.app, msg, at)));
                continue;
            }
            let Some(command) = self.services.take(command) else {
                continue;
            };
            // A question to the light model takes its time: its answer comes later, as in the
            // program, and the step that asked does not wait (REKEY-4).
            let light =
                matches!(&command, Cmd::Agent(ask) if ask.light().is_some_and(Light::takes_time));
            if light
                || matches!(
                    command,
                    Cmd::Rekey {
                        ask: rekey::Cmd::Ask { .. },
                        ..
                    } | Cmd::Docs(docs::Cmd::Conflicts(backup_io::Cmd::Explain { .. }))
                )
            {
                let (sink, context) = (self.sink.clone(), self.context.clone());
                thread::spawn(move || {
                    perform(command, &context)
                        .into_iter()
                        .for_each(|msg| drop(sink.send(msg)))
                });
                continue;
            }
            if let Cmd::Docs(docs::Cmd::Find(find_io::Cmd::Titles { paths })) = &command {
                self.titles.extend(paths.iter().cloned());
            }
            let ended = self.ended_of(&command);
            for msg in perform(command, &self.context)
                .into_iter()
                .chain(ended.map(Msg::docs))
            {
                waiting.extend(step::update(&mut self.app, msg, at));
            }
        }
        // The language servers follow the model after its commands, as after a step of the loop
        // (SUB-2); their events come through the inbox.
        self.services
            .servers(&lsp::subs(&self.app).collect::<Vec<_>>());
    }

    /// One frame, at the time of now.
    pub fn draw(&mut self, frame: &mut ratatui::Frame) {
        self.draw_at(frame, self.now());
    }

    /// One frame at `at`, as the loop draws it: the size of the terminal of the test, then, after
    /// messages, `Frame` (MSG-8), then the draw. The commands that wait are done first.
    pub fn draw_at(&mut self, frame: &mut ratatui::Frame, at: At) {
        if mem::take(&mut self.touched) || self.arranged {
            self.settle_at(at);
        }
        // A terminal that printed wakes the loop, and its screen comes before the frame.
        self.ptys
            .sync(&sub::subscriptions(&self.app), &mut self.services);
        if let Some(news) = self.services.screens() {
            self.send_at(Msg::agent(news), at);
        }
        let area = frame.area();
        if query::screen(&self.app) != area.as_size() {
            self.send_at(
                Msg::Resize {
                    width: area.width,
                    height: area.height,
                },
                at,
            );
        }
        if mem::take(&mut self.sent) {
            self.send_at(Msg::Frame, at);
            self.sent = false;
        }
        let decor = self.context.decor.lock().unwrap();
        let hits = fit::draw(&self.app, frame, at, &decor);
        drop(decor);
        self.terminal.mouse.show(hits);
        self.terminal.frame = Some(frame.buffer_mut().clone());
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        self.send(Msg::Key(key));
    }

    pub fn on_paste(&mut self, text: String) {
        self.send(Msg::Paste(text));
    }

    pub fn on_mouse(&mut self, event: MouseEvent) {
        let msg = self.terminal.mouse.message(event);
        self.send(msg);
    }

    pub fn on_focus(&mut self, focused: bool) {
        self.send(Msg::Focus(focused));
    }

    pub fn on_agent(&mut self, event: Event) {
        self.send(Msg::agent(event));
    }

    pub fn edge_scroll(&mut self) {
        self.send(Msg::Mouse(pointer::Msg::Pulse));
    }
}

/// A test reads the state as the user sees it, and sets up a state that no key reaches.
impl Deref for Driver {
    type Target = App;

    fn deref(&self) -> &App {
        &self.app
    }
}

#[path = "driver_sources.rs"]
mod sources;
#[path = "driver_steps.rs"]
pub(in crate::runtime) mod steps;
#[cfg(test)]
#[path = "driver_tests.rs"]
mod tests;
