//! A program of the tests of the exit and the loop of the platform, over the test program of the
//! executor (`test_route`): it counts the writes that wait and keeps what the exit told it, so
//! that a test of the exit names no model of the core (PILLAR-18, ADR 0049).
use super::Executor;
use super::event_loop::Effect;
use super::program::{Cursor, Program, Told};
use super::test_route::{Cmd, Msg, TestRoute};
use crate::core::shared::At;
use ratatui::layout::Size;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The program of a test: it quits while `quit`, and its writes are done when none waits. An
/// answer `stay` takes the quit back, as a write that fails at the exit (WRITE-3).
#[derive(Debug, Default)]
pub(crate) struct TestProgram {
    pub(crate) quit: bool,
    /// The steps of the quit ended the program.
    pub(crate) ends: bool,
    /// A change in order waits, as the exit told it.
    pub(crate) in_order: Option<bool>,
    /// The next facts of the changes in order that a step of the program makes old at once, as a
    /// step that returns a change in order of its own does.
    pub(crate) forgets: usize,
    /// The programs that still stop, as the exit told it; none before the notice.
    pub(crate) stopping: Option<usize>,
    /// The writes whose answers did not come yet.
    pub(crate) waiting: usize,
    /// The answers that came, in their order.
    pub(crate) took: Vec<String>,
    /// What the exit told the program to say.
    pub(crate) said: Vec<String>,
    /// What the loop told the program, in its order.
    pub(crate) told: Vec<String>,
    /// The frame messages so far.
    pub(crate) frames: u64,
    /// The draws so far.
    pub(crate) draws: usize,
}

/// The cache of the view of the test program, which has none.
static CACHE: Mutex<()> = Mutex::new(());

impl Program for TestProgram {
    type Route = TestRoute;
    type Hits = ();
    type Cache = ();

    fn update(&mut self, msg: Msg, _: At) -> Vec<Cmd> {
        match msg {
            Msg::Did(text) if text.starts_with("said:") => self.said.push(text),
            Msg::Did(text) if text.starts_with("told:Stopping") => {
                self.stopping = text
                    .trim_start_matches("told:Stopping(")
                    .trim_end_matches(')')
                    .parse()
                    .ok();
                self.told.push(text);
            }
            Msg::Did(text) if text.starts_with("told:InOrder") => {
                self.in_order = Some(text == "told:InOrder(true)");
                if self.forgets > 0 {
                    self.forgets -= 1;
                    self.in_order = None;
                }
                self.told.push(text);
            }
            Msg::Did(text) if text.starts_with("told:") => {
                self.frames += u64::from(text == "told:Frame");
                self.told.push(text);
            }
            Msg::Did(text) => {
                self.quit &= text != "stay";
                self.waiting = self.waiting.saturating_sub(1);
                self.took.push(text);
            }
            Msg::Writes(_) => {}
        }
        Vec::new()
    }

    fn message(&mut self, told: Told) -> Msg {
        match told {
            Told::Say(why) => Msg::Did(format!("said:{why}")),
            other => Msg::Did(format!("told:{other:?}")),
        }
    }

    /// The effects of the commands of the loop: bytes, the bell, a copy, whose bytes are the text
    /// after `copy:`, and a read of the screen, which answers whether a frame is there.
    fn effect(cmd: Cmd) -> Effect<Self> {
        match cmd {
            Cmd::Bytes(text) => Effect::Bytes(text.into_bytes()),
            Cmd::Ring => Effect::Ring,
            Cmd::Copy(text) => Effect::Copy(format!("copy:{text}").into_bytes(), Cmd::Serve(text)),
            Cmd::ReadScreen => Effect::Read(Box::new(|cells, _, executor| {
                let read = format!("read:{}", cells.is_some());
                let _ = executor.results().send(Msg::Did(read));
            })),
            other => Effect::Run(other),
        }
    }

    fn ring() -> bool {
        false
    }

    fn subscriptions(&self) -> Vec<()> {
        Vec::new()
    }

    fn next_wake(&self) -> Option<Instant> {
        None
    }

    fn frame_wait(&self) -> Option<Duration> {
        None
    }

    fn screen(&self) -> Size {
        Size::new(20, 5)
    }

    fn frames(&self) -> u64 {
        self.frames
    }

    fn cache(_: &Executor<TestRoute>) -> &Mutex<()> {
        &CACHE
    }

    fn view(&self, _: &mut ratatui::Frame, _: At, _: &()) {}

    fn show(&mut self, _: ()) {}

    fn cursor(&self) -> Cursor {
        Cursor {
            block: true,
            color: None,
        }
    }

    fn root(&self) -> &Path {
        Path::new("/test")
    }

    fn quit(&self) -> bool {
        self.quit
    }

    fn quits(&self) -> bool {
        self.ends
    }

    fn exit_waits(&self) -> bool {
        let stopping = self.stopping.is_some_and(|count| count > 0);
        let busy = self.in_order == Some(true);
        self.quit && (self.waiting > 0 || busy || stopping)
    }

    fn in_order(&self) -> Option<bool> {
        self.in_order
    }

    fn stopping(&self) -> Option<usize> {
        self.stopping
    }

    fn moves(&self, _: Option<&'static str>) -> Vec<String> {
        Vec::new()
    }

    fn given_up(
        &self,
        change: Option<&'static str>,
        _: Vec<String>,
        unsent: &[PathBuf],
    ) -> Option<String> {
        change.map(|change| format!("gave up {change}; {} not sent", unsent.len()))
    }

    fn way_out_words(
        &self,
        change: Option<&'static str>,
        moves: Vec<String>,
        unsent: &[PathBuf],
    ) -> Option<String> {
        self.given_up(change, moves, unsent)
    }
}
