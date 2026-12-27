//! The thread of each new group of background processes, a rule across the background work and
//! the threads, which the agent group holds as their parent (COMP-9, ADR 0016, ADR 0023): the
//! Claude Code session that a group runs under, or the agent session whose last command step
//! started before it; and whether zendo reads its process tree now.
use super::{Agent, Msg, Out, Thread};
use crate::core::shared::agent::session_key;
use crate::core::shared::{At, SESSIONS};
use std::time::{Duration, Instant};

/// A process that starts this soon after a step belongs to that step.
const SLACK: Duration = Duration::from_secs(2);

/// After the start of the last command step, the scans go on this long: a command shows in the
/// background only after its step, and the step of a Claude Code session can come when it ended
/// (BG-1, ADR 0023).
pub(super) const SCAN_AFTER: Duration = Duration::from_secs(10);

/// True while zendo shall read its process tree: a command step of `threads` runs or started less
/// than `SCAN_AFTER` ago, or the background line is not `empty` (ADR 0023).
pub(super) fn scan_wanted<'a>(
    threads: impl IntoIterator<Item = &'a Thread>,
    empty: bool,
    now: Instant,
) -> bool {
    let recent = |t: &Thread| {
        exec_step(t, now, false).is_some_and(|s| now.saturating_duration_since(s) < SCAN_AFTER)
    };
    !empty
        || threads
            .into_iter()
            .any(|t| exec_step(t, now, true).is_some() || recent(t))
}

/// The start of the newest step of `t` that runs commands and started before `at` (with slack);
/// `running` keeps only the steps that have not ended.
pub(super) fn exec_step(t: &Thread, at: Instant, running: bool) -> Option<Instant> {
    t.items.command_before(at + SLACK, running)
}

impl Agent {
    /// zendo reads its process tree now: a command step runs or started a short time ago, or a
    /// background process is in the line (BG-13, ADR 0023).
    pub fn scans_processes(&self, now: Instant) -> bool {
        let empty = self.process_groups().is_empty();
        scan_wanted(self.threads().values(), empty, now)
    }

    /// The background processes asked for the thread of each new group of a scan, from the
    /// process that it runs under and its start; a command that a step runs now is not in the
    /// background yet. `fallback` is the thread of the chat, which the root gives.
    pub(super) fn place(
        &mut self,
        (groups, fallback): (Vec<(u32, Instant)>, String),
        at: At,
        out: &mut Vec<Out>,
    ) {
        let thread = |(under, started): (u32, Instant)| {
            let key = self.owner(under, started, &fallback);
            let t = self.threads().get(&key);
            let runs = t.and_then(|t| exec_step(t, started, true));
            runs.is_none().then_some(key)
        };
        let threads = groups.into_iter().map(thread).collect();
        self.route(Msg::processes_placed(threads), at, out);
    }

    /// The thread of a process: the Claude Code session that it runs under, or the agent session
    /// whose last command step started before it, else `fallback`.
    fn owner(&self, under: u32, started: Instant, fallback: &str) -> String {
        if let Some(n) = (0..SESSIONS).find(|n| self.slot_pid(*n) == Some(under)) {
            return session_key(n);
        }
        let step = |k: &String| {
            let t = self.threads().get(k);
            t.and_then(|t| exec_step(t, started, false))
        };
        (0..SESSIONS)
            .map(session_key)
            .filter_map(|k| step(&k).map(|s| (k, s)))
            .max_by_key(|(_, s)| *s)
            .map_or_else(|| fallback.to_string(), |(k, _)| k)
    }
}

#[cfg(test)]
#[path = "place_tests.rs"]
mod tests;
