//! The time budget of the core, measured in one place (chapter 13 of the zendo book; BUDGET-1,
//! BUDGET-2): each `update`, and each cycle from its first message to the filled frame.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use serde_json::json;

use super::telemetry::Telemetry;

pub const BUDGET: Duration = Duration::from_millis(8);

#[derive(Default)]
struct Kind {
    count: u32,
    sum: Duration,
    longest: Duration,
}

pub struct Cycle {
    started: Instant,
    kinds: BTreeMap<&'static str, Kind>,
}

impl Cycle {
    pub fn start() -> Self {
        Self {
            started: Instant::now(),
            kinds: BTreeMap::new(),
        }
    }

    /// BUDGET-6: one `update` of half the budget or more is a record of its own.
    pub fn update(&mut self, kind: &'static str, took: Duration, telemetry: &Telemetry) {
        if took >= BUDGET / 2 {
            telemetry.record(
                json!({ "kind": "slow_update", "message": kind, "micros": took.as_micros() }),
            );
        }
        let entry = self.kinds.entry(kind).or_default();
        entry.count += 1;
        entry.sum += took;
        entry.longest = entry.longest.max(took);
    }

    /// BUDGET-3, BUDGET-5: a cycle over the budget is one record, with its messages by type.
    pub fn finish(self, view: Duration, telemetry: &Telemetry) {
        let took = self.started.elapsed();
        if took <= BUDGET {
            return;
        }
        let messages: Vec<_> = self
            .kinds
            .iter()
            .map(|(kind, k)| json!({ "type": kind, "count": k.count, "micros": k.sum.as_micros(), "longest": k.longest.as_micros() }))
            .collect();
        telemetry.record(json!({ "kind": "slow_cycle", "micros": took.as_micros(), "view": view.as_micros(), "messages": messages }));
    }
}
