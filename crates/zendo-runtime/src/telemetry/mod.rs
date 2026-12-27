//! Telemetry log (docs/zendo/telemetry.md): each action of the keymap becomes one event, a line of
//! JSON, in rolling files in `telemetry/` of the data folder (TELEM-1 to TELEM-4, ADR 0025). The
//! events stay in memory; a thread of their own writes them every 15 seconds and at the exit
//! (TELEM-5, TELEM-8, TELEM-9). The log goes nowhere until the user agrees to share it (TELEM-13).

mod log;

use crate::core::shared::telemetry::{Event, Trigger};
use crate::setup::config;
use chrono::{SecondsFormat, Utc};
use std::env::consts::OS;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::{fs, io, process, thread};

/// The time between two writes of the log (TELEM-8).
pub const EVERY: Duration = Duration::from_secs(15);

/// The first time `from` plus a whole number of `every` that comes after `now`.
fn next_after(from: Instant, every: Duration, now: Instant) -> Instant {
    let every = every.max(Duration::from_millis(1));
    let past = now.saturating_duration_since(from).as_nanos() / every.as_nanos();
    from + every * u32::try_from(past + 1).unwrap_or(u32::MAX)
}

/// How long the exit waits for the last write (TELEM-9).
const LAST_WRITE: Duration = Duration::from_secs(1);

/// The folders of the summaries of earlier versions, which go at the start (TELEM-14).
const OLD: [&str; 2] = ["usage", "responsiveness"];

/// The name of a trigger in a line of the log.
fn trigger_name(trigger: Trigger) -> &'static str {
    match trigger {
        Trigger::Key => "key",
        Trigger::Mouse => "mouse",
    }
}

/// One line of JSON of `event` of the process `pid` of zendo `version`, with nothing that
/// identifies the user (TELEM-6, TELEM-7).
pub fn line(event: &Event, pid: u32, version: &str) -> String {
    let mut v = serde_json::json!({
        "at": event.at.to_rfc3339_opts(SecondsFormat::Millis, true),
        "zendo": version,
        "os": OS,
        "pid": pid,
        "pane": event.pane.name(),
        "action": event.action,
        "trigger": trigger_name(event.trigger),
    });
    if let Some(w) = event.wait {
        v["wait_ms"] = u64::try_from(w.as_millis()).unwrap_or(u64::MAX).into();
    }
    v.to_string()
}

/// The telemetry of this zendo process: the events that wait in memory, and the thread that writes
/// them.
pub struct Telemetry {
    /// The folder of the log; `None` when the log is off.
    dir: Option<PathBuf>,
    pid: u32,
    /// The version of zendo that each line names: the root gives it at the start (ADR 0049).
    version: &'static str,
    waiting: Vec<Event>,
    /// The records of the measurements of the runtime that wait, as lines (BUDGET-7, FRAME-8).
    measured: Vec<String>,
    /// The last time that the events went to the writer.
    sent: Instant,
    /// The time between two writes: `EVERY`, shorter in a test.
    every: Duration,
    writer: Option<log::Writer>,
}

impl Default for Telemetry {
    /// Off: an app records only when its start turns the log on.
    fn default() -> Self {
        Telemetry {
            dir: None,
            pid: 0,
            version: "",
            waiting: Vec::new(),
            measured: Vec::new(),
            sent: Instant::now(),
            every: EVERY,
            writer: None,
        }
    }
}

impl Telemetry {
    /// The log with `every` between two writes, in place of `EVERY`: for a test of the loop.
    pub fn every(self, every: Duration) -> Telemetry {
        Telemetry { every, ..self }
    }

    /// The log whose lines name the version `version` of zendo, which the root reads (ADR 0049).
    pub fn version(self, version: &'static str) -> Telemetry {
        Telemetry { version, ..self }
    }

    /// The log of process `pid` in `telemetry/` of the data folder `data`.
    pub fn start(data: &Path, pid: u32) -> Telemetry {
        Telemetry::writing(data, pid, log::append)
    }

    /// As `start`, with the function that appends text to a file.
    pub fn writing(
        data: &Path,
        pid: u32,
        append: impl FnMut(&Path, &str) -> io::Result<()> + Send + 'static,
    ) -> Telemetry {
        remove_old(data);
        let dir = data.join("telemetry");
        let writer = log::Writer::spawn(log::Roll::new(dir.clone(), pid, Box::new(append)));
        Telemetry {
            dir: Some(dir),
            pid,
            writer: Some(writer),
            ..Telemetry::default()
        }
    }

    /// The log of this process in the data folder of zendo; off with `stats = false` (TELEM-12).
    pub fn for_process(on: bool) -> Telemetry {
        let data = config::data_dir();
        if on {
            return Telemetry::start(&data, process::id());
        }
        remove_old(&data);
        Telemetry::default()
    }

    /// The folder of the log, when the log is on.
    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    /// One more event; nothing when the log is off.
    pub fn record(&mut self, event: Event) {
        if self.writer.is_some() {
            self.waiting.push(event);
        }
    }

    /// One record of a measurement of the runtime, with a field `kind` that names it: one event of
    /// the log, with the fields of each event (BUDGET-7, TELEM-6); nothing when the log is off.
    pub fn measure(&mut self, record: serde_json::Value) {
        if self.writer.is_none() {
            return;
        }
        let mut line = serde_json::json!({ "at": Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true), "zendo": self.version, "os": OS, "pid": self.pid });
        if let (Some(line), serde_json::Value::Object(fields)) = (line.as_object_mut(), record) {
            line.extend(fields);
        }
        self.measured.push(line.to_string());
    }

    /// The events that wait in memory for the next write.
    pub fn waiting(&self) -> &[Event] {
        &self.waiting
    }

    /// When the events that wait are due to the writer: one interval after the last write; none
    /// while nothing waits, so that the loop wakes for the log only then (TELEM-8, ASYNC-1). A
    /// write that failed keeps the log due: the tick writes its lines again (TELEM-11, S81-50). A
    /// write that stays open keeps it due at the next time of the interval after now, never in
    /// the past (S81-55); a writer whose thread is gone turns the log off. The writes that ended
    /// are taken first, with no wait.
    pub fn due(&mut self) -> Option<Instant> {
        let now = Instant::now();
        let w = self.writer.as_mut()?;
        w.settle(now);
        if w.gone() {
            // The log goes off: nothing more waits for a writer that never writes.
            (self.writer, self.waiting, self.measured) = (None, Vec::new(), Vec::new());
            return None;
        }
        if !self.waiting.is_empty() || !self.measured.is_empty() || w.lost() {
            return Some(self.sent + self.every);
        }
        w.unsettled()
            .then(|| next_after(self.sent, self.every, now))
    }

    /// Give the events to the writer when the last write is 15 seconds old, also to write again
    /// what a failed write kept (TELEM-8, TELEM-11).
    pub fn tick(&mut self, now: Instant) {
        let Some(w) = &mut self.writer else { return };
        w.settle(Instant::now());
        if (!self.waiting.is_empty() || !self.measured.is_empty() || w.lost())
            && now.saturating_duration_since(self.sent) >= self.every
        {
            self.send(now);
        }
    }

    /// At the exit: give the events to the writer, and wait at most one second (TELEM-9).
    pub fn finish(&mut self) {
        self.finish_until(Instant::now() + LAST_WRITE);
    }

    /// The same, within the limit of the exit too: the wait ends at `end` at the latest (WRITE-7,
    /// B4B-3).
    pub fn finish_until(&mut self, end: Instant) {
        let until = end.min(Instant::now() + LAST_WRITE);
        let Some(w) = &mut self.writer else { return };
        w.settle(until);
        if !self.waiting.is_empty() || !self.measured.is_empty() || w.lost() {
            self.send(Instant::now());
        }
        if let Some(w) = &mut self.writer {
            w.settle(until);
        }
    }

    fn send(&mut self, now: Instant) {
        self.sent = now;
        let (pid, version) = (self.pid, self.version);
        let events = self.waiting.drain(..).map(|e| line(&e, pid, version));
        let lines = events.chain(self.measured.drain(..)).collect();
        if let Some(w) = &mut self.writer {
            w.send(lines);
        }
    }
}

/// Delete the folders of the summaries of earlier versions (TELEM-14).
fn remove_old(data: &Path) {
    for f in OLD {
        let _ = fs::remove_dir_all(data.join(f));
    }
}

/// The events of the log in the data folder `data`, oldest first; a line that does not parse, such
/// as the last line of a crash, is skipped.
#[doc(hidden)]
pub fn read(data: &Path) -> Vec<serde_json::Value> {
    let dir = data.join("telemetry");
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .map(|d| {
            d.flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files
        .iter()
        .filter_map(|f| fs::read_to_string(f).ok())
        .flat_map(|t| {
            t.lines()
                .filter_map(|l| serde_json::from_str(l).ok())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// For a test: the events of the log in `data` (`read`) as soon as `done` holds for them, read
/// again until then for at most `most`. The thread of the writer ends its write in its own time:
/// the exit waits for it only up to its limit (TELEM-9), so a test waits for the write, not for a
/// machine fast enough to end it within the limit.
#[doc(hidden)]
pub fn read_when(
    data: &Path,
    most: Duration,
    done: impl Fn(&[serde_json::Value]) -> bool,
) -> Vec<serde_json::Value> {
    let until = Instant::now() + most;
    let mut events = read(data);
    while !done(&events) && Instant::now() < until {
        thread::sleep(Duration::from_millis(10));
        events = read(data);
    }
    events
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
