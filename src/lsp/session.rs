//! The task of a language server (ADR 0037): it starts the program in the checkout, in a process
//! group of its own, makes the handshake, serves the commands of zendo and the messages of the
//! server, and stops the server: `shutdown`, `exit`, then the end by force. Its last event is
//! `Ended`.
//!
//! A writer task of its own writes the input of the server, so the loop always reads the commands
//! of zendo, also while a server reads no more input: a stop then ends it within its limits. The
//! group of the server ends with the task, also when the runtime drops the task at the exit of
//! zendo.

use crate::core::shared::lsp::client::{Cmd, End, Event};
use super::start::Start;
use super::conn::Conn;
use super::messages::{self, Incoming, kind_of};
use crate::core::shared::lsp::position::Encoding;
use super::queue::Queue;
use super::tokens::Legend;
use super::wire::{Item, pump};
use serde_json::{Value, json};
use std::process::{ExitStatus, Stdio};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, ChildStderr, ChildStdin, Command};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::task::JoinHandle;
use crate::procs;
use std::{io, mem, process};
use std::collections::{BTreeSet, VecDeque};
use std::io::ErrorKind;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tokio::time;

/// The bytes of the standard error of a server that the client keeps, for the text of a failure.
const TAIL: usize = 4096;

/// Why the work with a server ends.
enum Exit {
    /// zendo stops it.
    Stop,
    /// Its output closed, or a write to it failed.
    Gone,
    /// It answered `initialize` with an error.
    Refused(String),
    /// It did not answer `initialize` in time.
    Late(Duration),
}

/// The process group of a server: its drop ends the group, also when tokio drops the task, where
/// `kill_on_drop` ends only the server itself.
struct Group(Option<u32>);

/// The groups of the servers of this process that run, for `end_all`; after `end_all` the registry
/// is closed, and a group that a start makes later ends at once.
struct Groups {
    closed: bool,
    pids: BTreeSet<u32>,
}

static GROUPS: Mutex<Groups> = Mutex::new(Groups {
    closed: false,
    pids: BTreeSet::new(),
});

fn groups() -> MutexGuard<'static, Groups> {
    GROUPS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

impl Group {
    fn of(pid: Option<u32>) -> Group {
        let mut all = groups();
        if all.closed {
            drop(all);
            pid.into_iter().for_each(|pid| {
                procs::stop(pid, true);
            });
            return Group(None);
        }
        all.pids.extend(pid);
        Group(pid)
    }

    /// Ends the group now; the drop then does nothing.
    fn end(&mut self) {
        if let Some(pid) = self.0.take() {
            groups().pids.remove(&pid);
            procs::stop(pid, true);
        }
    }
}

/// Ends the group of each server of this process that runs, by force, and closes the registry: a
/// server that starts after it ends at once.
pub(crate) fn end_all() {
    let pids = {
        let mut all = groups();
        all.closed = true;
        mem::take(&mut all.pids)
    };
    pids.into_iter().for_each(|pid| {
        procs::stop(pid, true);
    });
}

impl Drop for Group {
    fn drop(&mut self) {
        self.end();
    }
}

/// The pipes and the process of a server that runs. The group comes first, so its drop ends the
/// group while the process of the server is not yet reaped.
struct Running {
    group: Group,
    child: Child,
    inbox: UnboundedReceiver<Item>,
    stderr: JoinHandle<String>,
}

pub(crate) async fn run(start: Start, mut rx: UnboundedReceiver<Cmd>, events: UnboundedSender<Event>) {
    let reason = match spawn(&start, events.clone()) {
        Err(_) if !start.root.is_dir() => End::Failed(format!("the checkout {} is not there", start.root.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => End::Missing(format!("{}: {e}", start.command.first().map_or("", String::as_str))),
        Err(e) => End::Failed(format!("the server did not start: {e}")),
        Ok((conn, running)) => serve(&start, conn, running, &mut rx).await,
    };
    let _ = events.send(Event::Ended { reason });
}

/// Starts the program of `start` with its pipes, in a process group of its own, so that a stop
/// ends the programs that it starts too.
fn spawn(start: &Start, events: UnboundedSender<Event>) -> io::Result<(Conn, Running)> {
    let (program, args) = start.command.split_first().ok_or_else(|| io::Error::new(ErrorKind::NotFound, "the command is empty"))?;
    let mut command = Command::new(program);
    command.args(args).current_dir(&start.root).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true);
    #[cfg(unix)]
    command.process_group(0);
    let mut child = command.spawn()?;
    let (Some(stdin), Some(stdout), Some(stderr)) = (child.stdin.take(), child.stdout.take(), child.stderr.take()) else {
        return Err(io::Error::other("the server has no pipes"));
    };
    let (tx, inbox) = unbounded_channel();
    tokio::spawn(pump(stdout, tx));
    let queue = Queue::default();
    tokio::spawn(write(stdin, queue.clone()));
    let running = Running { group: Group::of(child.id()), child, inbox, stderr: tokio::spawn(tail(stderr)) };
    Ok((Conn::new(queue, events, start.language.clone(), start.root.clone()), running))
}

/// Writes the frames of the queue into the input of the server, until the queue ends or a write
/// fails; then the input closes, and the queue refuses more frames.
async fn write(mut stdin: ChildStdin, queue: Queue) {
    while let Some(bytes) = queue.next().await {
        if stdin.write_all(&bytes).await.is_err() || stdin.flush().await.is_err() {
            queue.broke();
            return;
        }
    }
}

/// The work with a server that started, to its end.
async fn serve(start: &Start, mut conn: Conn, mut running: Running, rx: &mut UnboundedReceiver<Cmd>) -> End {
    let mut parked = Vec::new();
    let exit = match handshake(start, &mut conn, &mut running.inbox, rx, &mut parked).await {
        Ok(()) => serve_ready(&mut conn, &mut running.inbox, rx, parked).await,
        Err(exit) => exit,
    };
    let limit = start.limits.stop;
    match exit {
        Exit::Stop => {
            stop(&mut conn, &mut running, limit).await;
            End::Stopped
        }
        Exit::Gone => {
            conn.close();
            let status = finish(&mut running, limit).await;
            let last = time::timeout(limit, &mut running.stderr).await.ok().and_then(Result::ok).unwrap_or_default();
            End::Failed(gone(status, &last, &conn.bad))
        }
        Exit::Refused(text) => {
            stop(&mut conn, &mut running, limit).await;
            End::Failed(format!("the server refused initialize: {text}"))
        }
        Exit::Late(limit) => {
            conn.close();
            finish(&mut running, Duration::ZERO).await;
            End::Failed(format!("the server did not answer initialize in {} s", limit.as_secs_f32()))
        }
    }
}

/// `initialize`, its answer, then `initialized` and `Ready`. The commands that come meanwhile wait
/// in `parked`; a stop ends the wait.
async fn handshake(start: &Start, conn: &mut Conn, inbox: &mut UnboundedReceiver<Item>, rx: &mut UnboundedReceiver<Cmd>, parked: &mut Vec<Cmd>) -> Result<(), Exit> {
    let id = conn.call("initialize", messages::initialize(&start.root, process::id(), start.options.as_ref())).map_err(|_| Exit::Gone)?;
    let deadline = time::sleep(start.limits.initialize);
    tokio::pin!(deadline);
    loop {
        tokio::select! {
            item = inbox.recv() => match item {
                None => return Err(Exit::Gone),
                Some(Ok(m)) if kind_of(&m) == Incoming::Answer(id) => return ready(conn, &m),
                Some(item) => conn.incoming(item).await.map_err(|_| Exit::Gone)?,
            },
            cmd = rx.recv() => match cmd {
                None | Some(Cmd::Stop) => return Err(Exit::Stop),
                Some(cmd) => parked.push(cmd),
            },
            () = &mut deadline => return Err(Exit::Late(start.limits.initialize)),
        }
    }
}

/// The answer to `initialize`: the encoding and the legend of the server, then `initialized`.
fn ready(conn: &mut Conn, answer: &Value) -> Result<(), Exit> {
    if let Some(error) = answer.get("error") {
        return Err(Exit::Refused(error["message"].as_str().unwrap_or("no reason").to_string()));
    }
    let capabilities = &answer["result"]["capabilities"];
    conn.encoding = Encoding::of(capabilities["positionEncoding"].as_str());
    conn.legend = Legend::of(capabilities);
    conn.notify("initialized", json!({})).map_err(|_| Exit::Gone)?;
    conn.emit(Event::Ready { encoding: conn.encoding });
    Ok(())
}

/// The commands of zendo and the messages of the server, until a stop or the end of the server.
async fn serve_ready(conn: &mut Conn, inbox: &mut UnboundedReceiver<Item>, rx: &mut UnboundedReceiver<Cmd>, parked: Vec<Cmd>) -> Exit {
    for cmd in parked {
        if conn.command(cmd).await.is_err() {
            return Exit::Gone;
        }
    }
    loop {
        let done = tokio::select! {
            item = inbox.recv() => match item {
                None => return Exit::Gone,
                Some(item) => conn.incoming(item).await,
            },
            cmd = rx.recv() => match cmd {
                None | Some(Cmd::Stop) => return Exit::Stop,
                Some(cmd) => conn.command(cmd).await,
            },
        };
        if done.is_err() {
            return Exit::Gone;
        }
    }
}

/// `shutdown`, its answer within `limit`, `exit`, the end of the input, then the end of the
/// process within `limit`, else by force. No step waits for the server to read.
async fn stop(conn: &mut Conn, running: &mut Running, limit: Duration) {
    if let Ok(id) = conn.call("shutdown", Value::Null) {
        let answered = async {
            while let Some(item) = running.inbox.recv().await {
                if item.is_ok_and(|m| kind_of(&m) == Incoming::Answer(id)) {
                    break;
                }
            }
        };
        let _ = time::timeout(limit, answered).await;
        let _ = conn.notify("exit", Value::Null);
    }
    conn.close();
    finish(running, limit).await;
}

/// The end of the process within `limit`, else by force; then the end of the rest of its group.
/// The process is reaped, so it leaves no zombie.
async fn finish(running: &mut Running, limit: Duration) -> Option<ExitStatus> {
    let status = time::timeout(limit, running.child.wait()).await.ok().and_then(Result::ok);
    running.group.end();
    if status.is_none() {
        let _ = running.child.kill().await;
    }
    status
}

/// The last line of the standard error of a server that is not empty.
async fn tail(mut stderr: ChildStderr) -> String {
    let mut kept = Vec::new();
    let mut chunk = [0u8; 4096];
    while let Ok(n @ 1..) = stderr.read(&mut chunk).await {
        kept.extend_from_slice(&chunk[..n]);
        kept.drain(..kept.len().saturating_sub(TAIL));
    }
    let text = String::from_utf8_lossy(&kept);
    text.lines().rev().map(str::trim).find(|l| !l.is_empty()).unwrap_or_default().to_string()
}

/// The text of the end of a server that zendo did not stop.
fn gone(status: Option<ExitStatus>, last: &str, (bad, broken): &(usize, VecDeque<String>)) -> String {
    let mut text = match status.map(|s| s.code()) {
        Some(Some(code)) => format!("the server ended with code {code}"),
        Some(None) => "the server ended by a signal".to_string(),
        None => "the server closed its output".to_string(),
    };
    if !last.is_empty() {
        text.push_str(&format!(": {last}"));
    }
    if let Some(latest) = broken.back() {
        text.push_str(&format!(" ({bad} broken messages, the last: {latest})"));
    }
    text
}
