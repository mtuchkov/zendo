//! The time budget of the core (BUDGET-1 to BUDGET-7): the runtime measures each `update` call
//! and each cycle of the UI loop here, and nowhere else; the components hold no measurement. A
//! cycle is the time of the core from its first message to the filled buffer of the frame: its
//! `update` calls and its `view`. The write of the frame is a measurement of its own (FRAME-5).
use std::collections::BTreeMap;
use std::time::Duration;

/// The budget of one cycle (BUDGET-1).
pub const BUDGET: Duration = Duration::from_millis(8);

/// The `update` calls of one type of message in a cycle.
#[derive(Default)]
struct Calls {
    count: u32,
    sum: Duration,
    longest: Duration,
}

/// The cycle that runs: the `update` calls by the type of their message.
pub struct Budget {
    limit: Duration,
    calls: BTreeMap<&'static str, Calls>,
}

impl Default for Budget {
    fn default() -> Self {
        Budget::with_limit(BUDGET)
    }
}

/// A time in microseconds, for a record.
fn micros(time: Duration) -> u64 {
    u64::try_from(time.as_micros()).unwrap_or(u64::MAX)
}

impl Budget {
    /// The measurements with the budget `limit`: a test can make each cycle slow.
    pub fn with_limit(limit: Duration) -> Self {
        Budget { limit, calls: BTreeMap::new() }
    }

    /// The `update` of a message of the type `kind` took `took`. A call of half of the budget or
    /// more gets a record of its own (BUDGET-6).
    pub fn updated(&mut self, kind: &'static str, took: Duration) -> Option<serde_json::Value> {
        let calls = self.calls.entry(kind).or_default();
        (calls.count, calls.sum, calls.longest) = (calls.count + 1, calls.sum + took, calls.longest.max(took));
        (took >= self.limit / 2).then(|| serde_json::json!({ "kind": "slow_update", "message": kind, "micros": micros(took) }))
    }

    /// The `view` filled the buffer of the frame in `view`: the cycle ends, with its time. A cycle
    /// over the budget gets one record: its time, the time of the `view`, and for each type of
    /// message its count, the sum and the longest of its `update` times (BUDGET-3, BUDGET-5).
    pub fn viewed(&mut self, view: Duration) -> (Duration, Option<serde_json::Value>) {
        let calls = std::mem::take(&mut self.calls);
        let cycle = calls.values().map(|calls| calls.sum).sum::<Duration>() + view;
        let messages: serde_json::Map<String, serde_json::Value> = calls.iter().map(|(kind, calls)| ((*kind).to_string(), serde_json::json!({ "count": calls.count, "micros": micros(calls.sum), "longest_micros": micros(calls.longest) }))).collect();
        let record = (cycle > self.limit).then(|| serde_json::json!({ "kind": "slow_cycle", "micros": micros(cycle), "view_micros": micros(view), "messages": messages }));
        (cycle, record)
    }
}

#[cfg(test)]
#[path = "budget_tests.rs"]
mod tests;
