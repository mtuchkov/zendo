//! A program of the tests of the mechanisms of the platform: commands and messages of its own, so
//! that a test of the executor, the lane or the writer names no command of the core (PILLAR-18,
//! ADR 0049). A test gives the work of each command (`Executor::start_with`).
use super::gate::{Gate, Let};
use super::outlet::Outlet;
use super::route::{Route, Serve};
use super::sources::{Asked, Knows, Sinks, Sources, Start};
use super::writer::{self, Writer};
use crate::core::shared::writes_io;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tokio::sync::Notify;
use tokio::sync::mpsc::UnboundedSender;

/// The program of the tests.
pub(crate) struct TestRoute;

/// A command of the test program.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Cmd {
    /// A save of a file of the program: in order; the exit names it when it is not done.
    Save(String),
    /// A read that only gives an answer: in order; the exit does not start it.
    Load(String),
    /// A write of the document at the path: it goes to the queue of its path in the writer.
    Write(PathBuf, String),
    /// A command of the backup of the document at the path: it waits in the queue of its path.
    Backup(PathBuf, String),
    /// A command in order that is no write: it waits for the writes asked before it.
    Move(String),
    /// A request with the key of its ticket: on a thread of its own; a cancel aborts its task.
    Request(u64, String),
    /// A request in order with the key of its ticket: it waits in the lane; a cancel aborts its
    /// task.
    Queued(u64, String),
    /// The cancel of the request with the key.
    Cancel(u64),
    /// A command that a service of the program takes.
    Serve(String),
    /// Bytes that the loop writes to the terminal itself.
    Bytes(String),
    /// The sound of a turn that ended.
    Ring,
    /// A copy of the text: the loop writes its bytes, and a service takes the copy.
    Copy(String),
    /// A read of the last frame that the terminal shows.
    ReadScreen,
}

/// A message of the test program.
#[derive(Debug)]
pub(crate) enum Msg {
    /// The answer of a command: the text of the work.
    Did(String),
    /// The news of the writer.
    Writes(writes_io::News),
}

/// What a test of the executor names as the change of a save that is not done at the exit.
pub(crate) const SAVE: &str = "a save of the program";
/// What a test of the lane names as the change of a move that is not done at the exit.
pub(crate) const MOVE: &str = "a move of the program";
/// What a test of the executor names as the change of a write that is not done at the exit.
pub(crate) const WRITE: &str = "a write of a document";

fn path_of(command: &Cmd) -> Option<&PathBuf> {
    match command {
        Cmd::Write(path, _) | Cmd::Backup(path, _) => Some(path),
        _ => None,
    }
}

fn write_of(command: &Cmd) -> Option<&PathBuf> {
    match command {
        Cmd::Write(path, _) => Some(path),
        _ => None,
    }
}

impl Route for TestRoute {
    type Cmd = Cmd;
    type Msg = Msg;
    type Sub = ();
    type Context = ();
    type Key = u64;
    type Services = Services;

    const WRITES: writer::Keys<Self> = writer::Keys {
        goes: |command| path_of(command).is_some(),
        queue: path_of,
        write: write_of,
        failure: |_, _| None,
        replace: |_, new| new,
    };

    fn perform(command: Cmd, _: &()) -> Vec<Msg> {
        vec![Msg::Did(format!("{command:?}"))]
    }

    fn cancel(command: &Cmd) -> Option<u64> {
        match command {
            Cmd::Cancel(key) => Some(*key),
            _ => None,
        }
    }

    fn key(command: &Cmd) -> Option<u64> {
        match command {
            Cmd::Request(key, _) | Cmd::Queued(key, _) => Some(*key),
            _ => None,
        }
    }

    fn in_order(command: &Cmd) -> bool {
        !matches!(
            command,
            Cmd::Request(..)
                | Cmd::Cancel(_)
                | Cmd::Serve(_)
                | Cmd::Bytes(_)
                | Cmd::Ring
                | Cmd::Copy(_)
                | Cmd::ReadScreen
        )
    }

    fn change(command: &Cmd) -> Option<&'static str> {
        match command {
            Cmd::Save(_) => Some(SAVE),
            Cmd::Move(_) => Some(MOVE),
            Cmd::Write(..) | Cmd::Backup(..) => Some(WRITE),
            _ => None,
        }
    }

    fn write_of(command: &Cmd) -> Option<&PathBuf> {
        write_of(command)
    }

    fn of_files(command: &Cmd) -> bool {
        matches!(command, Cmd::Write(..) | Cmd::Backup(..) | Cmd::Move(_))
    }

    fn to_gate(_: &Cmd) -> bool {
        false
    }

    fn gate(_: Writer<Self>, _: Arc<Notify>) -> Box<dyn Gate<Self> + Send> {
        Box::new(Open)
    }

    fn to_sources(command: Cmd) -> ControlFlow<Asked, Cmd> {
        ControlFlow::Continue(command)
    }

    fn spread(command: Cmd, _: &()) -> ControlFlow<Vec<Cmd>, Cmd> {
        ControlFlow::Continue(command)
    }

    fn kind(_: &Msg) -> &'static str {
        "test"
    }

    fn told(results: &UnboundedSender<Msg>) -> Box<dyn writer::Told<Msg>> {
        Box::new(Told(results.clone()))
    }

    fn services(_: UnboundedSender<Msg>, _: &()) -> Services {
        Services::default()
    }

    fn sources(_: UnboundedSender<Msg>) -> Sources<()> {
        let nowhere = || Arc::new(Nowhere);
        let sinks = Sinks {
            seen: nowhere(),
            failed: nowhere(),
            tree: super::tree_watch::Sinks {
                tree: nowhere(),
                limit: nowhere(),
                failed: nowhere(),
            },
        };
        Sources::new(sinks, Box::new(NoSources), |_| None, KNOWS)
    }

    fn subscribe(_: &mut Sources<()>, _: &mut Services, _: &[()]) {}
}

/// The test program subscribes to nothing, so the sources ask nothing of the documents.
const KNOWS: Knows = Knows {
    look: |_| unreachable!("the test program looks at no disk"),
    scan: |_, _| unreachable!("the test program scans no tree"),
    notes: |_| Vec::new(),
    notes_folders: |_| Vec::new(),
    named: |_| Vec::new(),
};

/// The gate of the test program lets each command go.
struct Open;

impl Gate<TestRoute> for Open {
    fn hold(&mut self, command: Cmd) -> Vec<Let<TestRoute>> {
        vec![Let::Go(command)]
    }

    fn ready(&mut self) -> Vec<Let<TestRoute>> {
        Vec::new()
    }
}

/// The outlet of the news of the writes into the results of the test.
struct Told(UnboundedSender<Msg>);

impl Outlet<writes_io::News> for Told {
    fn send(&self, news: writes_io::News) -> bool {
        self.0.send(Msg::Writes(news)).is_ok()
    }

    fn is_closed(&self) -> bool {
        self.0.is_closed()
    }
}

impl writer::Told<Msg> for Told {
    fn queue(&self) -> &UnboundedSender<Msg> {
        &self.0
    }
}

/// An outlet that no one reads.
struct Nowhere;

impl<T> Outlet<T> for Nowhere {
    fn send(&self, _: T) -> bool {
        false
    }

    fn is_closed(&self) -> bool {
        true
    }
}

/// The test program has no source of its own.
struct NoSources;

impl Start<()> for NoSources {
    fn sync(&mut self, _: &[()]) {}
}

/// The records of the measurements that the services of the test program took.
pub(crate) type Records = Arc<Mutex<Vec<serde_json::Value>>>;

/// The services of the test program: they take each `Cmd::Serve` and keep it, with each record
/// of a measurement; a test that gives them at the start keeps a clone of each.
#[derive(Default)]
pub(crate) struct Services {
    pub(crate) taken: Arc<Mutex<Vec<String>>>,
    pub(crate) records: Records,
    wake: Arc<Notify>,
    /// The notices of the quit that the services got.
    pub(crate) quits: Arc<Mutex<usize>>,
    /// The programs that still stop, as a test sets them.
    pub(crate) stopping: Arc<Mutex<usize>>,
}

impl Serve<TestRoute> for Services {
    type Telemetry = ();

    fn take(&mut self, command: Cmd) -> Option<Cmd> {
        match command {
            Cmd::Serve(what) => {
                self.taken.lock().unwrap().push(what);
                None
            }
            other => Some(other),
        }
    }

    fn wake(&self) -> Arc<Notify> {
        Arc::clone(&self.wake)
    }

    fn printed(&self) -> Arc<Notify> {
        Arc::clone(&self.wake)
    }

    fn screens(&mut self) -> Option<Msg> {
        None
    }

    fn poll(&mut self) -> Vec<Msg> {
        Vec::new()
    }

    fn tick(&mut self, _: Instant) {}

    fn due(&mut self) -> Option<Instant> {
        None
    }

    fn measure(&mut self, record: serde_json::Value) {
        self.records.lock().unwrap().push(record);
    }

    fn set_telemetry(&mut self, _: ()) {}

    fn set_version(&mut self, _: &'static str) {}

    fn finish(&mut self, _: Instant) -> Option<&'static str> {
        None
    }

    fn quit(&mut self) {
        *self.quits.lock().unwrap() += 1;
    }

    fn stopping(&mut self, _: Instant) -> usize {
        *self.stopping.lock().unwrap()
    }
}

/// The path of a document of a test, which the writer only uses as the key of its queue.
pub(crate) fn doc(name: &str) -> PathBuf {
    Path::new("/test/docs").join(name)
}
