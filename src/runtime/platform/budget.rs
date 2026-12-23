//! The time budget of the core (BUDGET-1 to BUDGET-7): the runtime measures each `update` call
//! and each cycle of the UI loop here, and nowhere else; the components hold no measurement. A
//! cycle runs from the start of the first message that makes the loop draw to the filled buffer
//! of the frame, with the work of the loop between them (S81-17). A message that draws nothing,
//! such as the end of a write, adds only its `update`. The write of the frame is a measurement of
//! its own (FRAME-5).
use std::collections::BTreeMap;
use std::mem;
use std::time::{Duration, Instant};
#[cfg(test)]
use std::{cell, fs};

/// The budget of one cycle (BUDGET-1).
pub const BUDGET: Duration = Duration::from_millis(8);
/// At most this many records of the budget in a second, as for the slow writes (FRAME-8): the
/// measurements do not push the events of use out of the log (S81-18).
const RECORDS_A_SECOND: u32 = 10;

/// The `update` calls of one type of message in a cycle.
#[derive(Default)]
struct Calls {
    count: u32,
    sum: Duration,
    longest: Duration,
}

/// The cycle that runs, and the records of this second.
pub struct Budget {
    limit: Duration,
    calls: BTreeMap<&'static str, Calls>,
    /// The start of the first message of the cycle that draws.
    start: Option<Instant>,
    /// The `update` times since `start`.
    since: Duration,
    /// The `update` times of the messages before that drew nothing.
    before: Duration,
    /// The start of this second, its records, and the records that the limit dropped.
    second: Option<Instant>,
    records: u32,
    dropped: u32,
    /// The most records in a second.
    most: u32,
}

impl Default for Budget {
    fn default() -> Self {
        Budget::with_limit(BUDGET)
    }
}

/// The start of a span that the budget measures on the thread of the loop (BUDGET-2).
pub(crate) fn start() -> Instant {
    stall_free(Edge::Start).unwrap_or_else(Instant::now)
}

/// The end of a span that the budget measures on the thread of the loop (BUDGET-2).
pub(crate) fn end() -> Instant {
    stall_free(Edge::End).unwrap_or_else(Instant::now)
}

/// The edge of a span that a time is: where a time that is not exact goes, so that the span gets
/// longer, never shorter.
#[derive(Clone, Copy, Debug)]
pub(in crate::runtime) enum Edge {
    Start,
    End,
}

#[cfg(not(test))]
fn stall_free(_: Edge) -> Option<Instant> {
    None
}

/// A test of the loop on a loaded machine leaves out the time that the thread waited for a CPU
/// (`without_stalls`): a cycle then counts its work and its waits in the loop, and not the turns of
/// the other programs of the machine.
#[cfg(test)]
fn stall_free(edge: Edge) -> Option<Instant> {
    WITHOUT_STALLS
        .with(|on| on.get())
        .then(|| LAST.with(|last| next(edge, last, &mut Instant::now, &mut stalled)))
}

#[cfg(test)]
thread_local! {
    static WITHOUT_STALLS: cell::Cell<bool> = const { cell::Cell::new(false) };
    /// The latest time that the clock without stalls of this thread gave.
    static LAST: cell::Cell<Option<Instant>> = const { cell::Cell::new(None) };
}

/// The measurements of this thread leave out the time that it waited for a CPU.
#[cfg(test)]
pub(crate) fn without_stalls() {
    WITHOUT_STALLS.with(|on| on.set(true));
}

/// The tries of a measurement to read the same wait before and after the clock.
#[cfg(test)]
const TRIES: usize = 8;

/// The time of `clock` less the wait for a CPU of `wait`, at the edge `edge` of a span (TCK-1). The
/// wait is read before and after the clock: a try whose two reads are equal gives the time exactly.
/// When no try does, the time of the last try lies between two values: a start takes the earlier
/// one (the wait after the clock) and an end the later one (the wait before it). An end is never
/// before `last`, the latest time of the thread, so it is not before its start or the end before
/// it; a start is never lifted (TCK-3). So the span is never shorter than its work.
#[cfg(test)]
fn measured(
    edge: Edge,
    last: Option<Instant>,
    clock: &mut impl FnMut() -> Instant,
    wait: &mut impl FnMut() -> Duration,
) -> Instant {
    let mut bounds = || {
        let (before, now, after) = (wait(), clock(), wait());
        (without(now, after), without(now, before))
    };
    let mut tried = bounds();
    for _ in 1..TRIES {
        if tried.0 == tried.1 {
            break;
        }
        tried = bounds();
    }
    let (earlier, later) = tried;
    match edge {
        Edge::Start => earlier,
        Edge::End => last.map_or(later, |last| later.max(last)),
    }
}

/// The time of the edge `edge` (`measured`); `last` keeps the latest time of the thread, which a
/// start before it does not move back.
#[cfg(test)]
fn next(
    edge: Edge,
    last: &cell::Cell<Option<Instant>>,
    clock: &mut impl FnMut() -> Instant,
    wait: &mut impl FnMut() -> Duration,
) -> Instant {
    let time = measured(edge, last.get(), clock, wait);
    last.set(Some(last.get().map_or(time, |latest| latest.max(time))));
    time
}

/// The time `now` less the time `stalled` that the thread waited for a CPU since it started.
#[cfg(test)]
fn without(now: Instant, stalled: Duration) -> Instant {
    now.checked_sub(stalled).unwrap_or(now)
}

/// The time that this thread waited for a CPU since it started, as Linux counts it; none where
/// the system does not tell it.
#[cfg(test)]
pub(crate) fn stalled() -> Duration {
    wait_of(&fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default())
}

/// The wait for a CPU in the schedule statistics of a thread: the second number, in
/// nanoseconds, after the time on the CPU.
#[cfg(test)]
fn wait_of(text: &str) -> Duration {
    Duration::from_nanos(
        text.split_whitespace()
            .nth(1)
            .and_then(|wait| wait.parse().ok())
            .unwrap_or(0),
    )
}

/// A time in microseconds, for a record.
fn micros(time: Duration) -> u64 {
    u64::try_from(time.as_micros()).unwrap_or(u64::MAX)
}

impl Budget {
    /// The measurements with the budget `limit`: a test can make each cycle slow.
    pub fn with_limit(limit: Duration) -> Self {
        Budget {
            limit,
            calls: BTreeMap::new(),
            start: None,
            since: Duration::ZERO,
            before: Duration::ZERO,
            second: None,
            records: 0,
            dropped: 0,
            most: RECORDS_A_SECOND,
        }
    }

    /// A budget of zero with no limit of the records: a test of the loop gets a record of each
    /// cycle and of each `update`.
    pub fn each_cycle() -> Self {
        Budget {
            most: u32::MAX,
            ..Budget::with_limit(Duration::ZERO)
        }
    }

    /// The `update` of a message of the type `kind` ran from `from` to `to`. A call of half of the
    /// budget or more gets a record of its own (BUDGET-6).
    pub fn updated(
        &mut self,
        kind: &'static str,
        (from, to): (Instant, Instant),
    ) -> Option<serde_json::Value> {
        let took = to.saturating_duration_since(from);
        let calls = self.calls.entry(kind).or_default();
        (calls.count, calls.sum, calls.longest) =
            (calls.count + 1, calls.sum + took, calls.longest.max(took));
        self.start.get_or_insert(from);
        self.since += took;
        let record = (took >= self.limit / 2).then(|| serde_json::json!({ "kind": "slow_update", "message": kind, "micros": micros(took) }));
        record.and_then(|record| self.limited(record, to, false))
    }

    /// The loop waits with no draw: the messages since the start drew nothing, and only their
    /// `update` times go into the next cycle (S81-17).
    pub fn waits(&mut self) {
        if self.start.take().is_some() {
            self.before += mem::take(&mut self.since);
        }
    }

    /// The `view` filled the buffer of the frame from `from` to `to`: the cycle ends, with its
    /// time. A cycle over the budget gets one record: its time, the time of the `view`, and for
    /// each type of message its count, the sum and the longest of its `update` times (BUDGET-3,
    /// BUDGET-5).
    pub fn viewed(
        &mut self,
        (from, to): (Instant, Instant),
    ) -> (Duration, Option<serde_json::Value>) {
        let start = self.start.take().unwrap_or(from);
        let cycle = to.saturating_duration_since(start) + mem::take(&mut self.before);
        self.since = Duration::ZERO;
        let calls = mem::take(&mut self.calls);
        let messages: serde_json::Map<String, serde_json::Value> = calls.iter().map(|(kind, calls)| ((*kind).to_string(), serde_json::json!({ "count": calls.count, "micros": micros(calls.sum), "longest_micros": micros(calls.longest) }))).collect();
        let view = to.saturating_duration_since(from);
        let record = (cycle > self.limit).then(|| serde_json::json!({ "kind": "slow_cycle", "micros": micros(cycle), "view_micros": micros(view), "messages": messages }));
        (
            cycle,
            record.and_then(|record| self.limited(record, to, true)),
        )
    }

    /// At most `RECORDS_A_SECOND` records in a second; the next record after the limit counts the
    /// ones that it dropped (S81-18). The record of a slow cycle, which BUDGET-3 asks for, is never
    /// dropped: the records of slow updates give way (S81-90).
    fn limited(
        &mut self,
        mut record: serde_json::Value,
        now: Instant,
        kept: bool,
    ) -> Option<serde_json::Value> {
        if self
            .second
            .is_none_or(|second| now.saturating_duration_since(second) >= Duration::from_secs(1))
        {
            (self.second, self.records) = (Some(now), 0);
        }
        if self.records >= self.most && !kept {
            self.dropped += 1;
            return None;
        }
        self.records += 1;
        if self.dropped > 0 {
            record["dropped"] = mem::take(&mut self.dropped).into();
        }
        Some(record)
    }

    /// The count of the records that the limit dropped and that no record after them counted, as
    /// one record: the end of the run writes it (BUDGET-7, S81-90).
    pub fn dropped(&mut self) -> Option<serde_json::Value> {
        let dropped = mem::take(&mut self.dropped);
        (dropped > 0).then(|| serde_json::json!({ "kind": "slow_dropped", "dropped": dropped }))
    }
}

#[cfg(test)]
#[path = "budget_tests.rs"]
mod tests;
