//! The budget of the core with the times that a test gives.
use super::{
    Budget, Duration, Edge, Instant, TRIES, end, measured, next, stall_free, start, without,
    without_stalls,
};
use std::{cell, fs, thread};
use zendo_test_support::testing::{stalled, wait_of};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// The times of a test: `at(n)` is `n` ms after one start.
struct Clock(Instant);

impl Clock {
    fn at(&self, n: u64) -> Instant {
        self.0 + ms(n)
    }

    /// From `a` to `b` ms.
    fn span(&self, a: u64, b: u64) -> (Instant, Instant) {
        (self.at(a), self.at(b))
    }
}

// BUDGET-3, BUDGET-5, BUDGET-7: a cycle with a paste of 20 ms and two cursor keys of 1 ms each
// gets one record, with the time of the cycle, of the view, and of each type of message; a second
// cycle of 2 ms gets none.
#[test]
fn a_slow_cycle_is_one_record_of_its_messages() {
    let c = Clock(Instant::now());
    let mut budget = Budget::default();
    budget.updated("Paste", c.span(0, 20));
    budget.updated("Key", c.span(20, 21));
    budget.updated("Key", c.span(21, 22));
    let (cycle, record) = budget.viewed(c.span(22, 25));
    let record = record.expect("a record of the slow cycle");
    assert_eq!(cycle, ms(25));
    assert_eq!(
        (
            record["kind"].as_str(),
            record["micros"].as_u64(),
            record["view_micros"].as_u64()
        ),
        (Some("slow_cycle"), Some(25_000), Some(3_000)),
        "{record}"
    );
    assert_eq!(
        record["messages"]["Paste"],
        serde_json::json!({ "count": 1, "micros": 20_000, "longest_micros": 20_000 })
    );
    assert_eq!(
        record["messages"]["Key"],
        serde_json::json!({ "count": 2, "micros": 2_000, "longest_micros": 1_000 })
    );
    budget.updated("Key", c.span(100, 101));
    let (cycle, record) = budget.viewed(c.span(101, 102));
    assert_eq!(
        (cycle, record),
        (ms(2), None),
        "the second cycle is within the budget, and the first one is gone"
    );
}

// BUDGET-2 (S81-17): the cycle runs from the start of its first message to the filled buffer,
// with the work of the loop between them; a message before it that drew nothing adds only its
// `update`, not the time that the loop then waited.
#[test]
fn a_cycle_is_the_time_from_its_first_message() {
    let c = Clock(Instant::now());
    let mut budget = Budget::with_limit(Duration::ZERO);
    budget.updated("Drawn", c.span(0, 1));
    budget.waits();
    budget.updated("Key", c.span(5000, 5002));
    let (cycle, record) = budget.viewed(c.span(5006, 5010));
    assert_eq!(
        cycle,
        ms(11),
        "1 ms of the write's end, and 10 ms from the key to the buffer"
    );
    assert_eq!(
        record.expect("a record")["view_micros"].as_u64(),
        Some(4_000)
    );
    let (cycle, _) = budget.viewed(c.span(6000, 6003));
    assert_eq!(cycle, ms(3), "a frame with no message is its view");
}

// BUDGET-6: an `update` of half of the budget or more gets a record of its own, with the type of
// its message and its time; a shorter one gets none.
#[test]
fn a_slow_update_gets_a_record() {
    let c = Clock(Instant::now());
    let mut budget = Budget::default();
    assert!(
        budget
            .updated("Key", (c.at(0), c.at(0) + Duration::from_micros(3_999)))
            .is_none()
    );
    let record = budget
        .updated("Paste", c.span(10, 14))
        .expect("a record of the slow update");
    assert_eq!(
        record,
        serde_json::json!({ "kind": "slow_update", "message": "Paste", "micros": 4_000 })
    );
}

// BUDGET-1: a cycle of exactly the budget is within it.
#[test]
fn a_cycle_of_the_budget_is_within_it() {
    let c = Clock(Instant::now());
    let mut budget = Budget::default();
    budget.updated("Key", c.span(0, 3));
    assert!(budget.viewed(c.span(3, 8)).1.is_none());
}

// BUDGET-5: the longest `update` of a type is the longest of the cycle, not the last one.
#[test]
fn the_longest_update_of_a_type_is_kept() {
    let c = Clock(Instant::now());
    let mut budget = Budget::with_limit(Duration::ZERO);
    budget.updated("Key", c.span(0, 3));
    budget.updated("Key", c.span(3, 4));
    let record = budget.viewed(c.span(4, 5)).1.expect("a record");
    assert_eq!(
        record["messages"]["Key"]["longest_micros"].as_u64(),
        Some(3_000)
    );
}

// BUDGET-3, BUDGET-6 (S81-18): 256 slow updates of one cycle give at most ten records in a
// second; the first record of the next second counts the ones that the limit dropped.
#[test]
fn the_records_of_the_budget_are_few() {
    let c = Clock(Instant::now());
    let mut budget = Budget::default();
    let records = (0..256)
        .filter_map(|n| budget.updated("Agent", c.span(n, n + 5)))
        .count();
    assert_eq!(records, 10);
    let (_, record) = budget.viewed(c.span(1500, 1600));
    assert_eq!(
        record.expect("the record of the cycle")["dropped"].as_u64(),
        Some(246)
    );
    assert!(
        budget
            .updated("Agent", c.span(1700, 1705))
            .is_some_and(|record| record.get("dropped").is_none()),
        "counted once"
    );
}

// BUDGET-3, BUDGET-7 (S81-90): the record of a slow cycle is never dropped: in a second with 12
// slow updates, the limit drops updates, and the cycle keeps its record with the count of them.
#[test]
fn a_slow_cycle_keeps_its_record_over_the_limit() {
    let c = Clock(Instant::now());
    let mut budget = Budget::default();
    let updates: Vec<serde_json::Value> = (0..12)
        .filter_map(|n| budget.updated("Key", c.span(n * 5, n * 5 + 5)))
        .collect();
    assert_eq!(updates.len(), 10, "the limit of a second");
    let (_, cycle) = budget.viewed(c.span(60, 62));
    let cycle = cycle.expect("the cycle keeps its record");
    assert_eq!(
        (cycle["kind"].as_str(), cycle["dropped"].as_u64()),
        (Some("slow_cycle"), Some(2)),
        "{cycle}"
    );
}

// BUDGET-7 (S81-90): records that the limit dropped and that no later record counted are one
// record of their count at the end.
#[test]
fn the_dropped_records_are_counted_at_the_end() {
    let c = Clock(Instant::now());
    let mut budget = Budget::default();
    (0..13).for_each(|n| drop(budget.updated("Key", c.span(n * 5, n * 5 + 5))));
    let last = budget.dropped().expect("a record of the dropped ones");
    assert_eq!(
        (last["kind"].as_str(), last["dropped"].as_u64()),
        (Some("slow_dropped"), Some(3)),
        "{last}"
    );
    assert!(budget.dropped().is_none(), "counted once");
}

// BUDGET-2: a test of the loop on a loaded machine measures without the time that the thread of
// the loop waited for a CPU: a span in which the thread waited 30 ms more is 30 ms shorter.
#[test]
fn a_measurement_without_stalls_leaves_out_the_wait_for_a_cpu() {
    let c = Clock(Instant::now());
    let (from, to) = c.span(10, 50);
    let span = without(to, ms(35)).saturating_duration_since(without(from, ms(5)));
    assert_eq!(span, ms(10));
}

// BUDGET-2: the wait for a CPU is the second number of the schedule statistics of the thread, in
// nanoseconds; a text that has none is no wait.
#[test]
fn the_wait_for_a_cpu_is_read_from_the_statistics_of_the_thread() {
    assert_eq!(wait_of("290606 25038 4\n"), Duration::from_nanos(25038));
    assert_eq!(wait_of(""), Duration::ZERO);
    if cfg!(target_os = "linux") {
        let (before, now_wait) = (stalled(), stalled());
        assert!(
            fs::read_to_string("/proc/thread-self/schedstat")
                .is_ok_and(|text| text.split_whitespace().count() == 3)
                && now_wait >= before
        );
    }
}

// BUDGET-2: only a test that asks measures without the stalls; the clock of the program is the
// clock.
#[test]
fn a_measurement_of_the_program_is_the_clock() {
    let before = Instant::now();
    let (from, to) = (start(), end());
    assert!(before <= from && from <= to && to <= Instant::now());
}

/// The reads of one measurement of a test, in their order: the wait, the clock, the wait, for
/// each try.
fn reads(
    c: &Clock,
    tries: &[(u64, u64, u64)],
) -> (impl FnMut() -> Instant, impl FnMut() -> Duration) {
    let times: Vec<Instant> = tries.iter().map(|(_, at, _)| c.at(*at)).collect();
    let waits: Vec<Duration> = tries
        .iter()
        .flat_map(|(before, _, after)| [ms(*before), ms(*after)])
        .collect();
    let (mut times, mut waits) = (times.into_iter(), waits.into_iter());
    (
        move || times.next().expect("a read of the clock"),
        move || waits.next().expect("a read of the wait"),
    )
}

// BUDGET-2, TCK-1: a wait for a CPU between the read of the clock and the read of the wait after it
// lies outside the span: the measurement reads again, and takes the time of the try whose two
// reads of the wait are equal.
#[test]
fn a_wait_beside_the_read_of_the_clock_is_read_again() {
    let c = Clock(Instant::now());
    for edge in [Edge::Start, Edge::End] {
        let (mut clock, mut wait) = reads(&c, &[(5, 40, 9), (9, 50, 9)]);
        assert_eq!(
            measured(edge, None, &mut clock, &mut wait),
            without(c.at(50), ms(9)),
            "{edge:?}"
        );
    }
}

// BUDGET-2, TCK-1: when no try reads the same wait twice, a start takes the wait after the clock
// and an end the wait before it: each is on the side of its span that makes the span longer, never
// shorter than its work.
#[test]
fn a_measurement_without_an_equal_try_never_shortens_its_span() {
    let c = Clock(Instant::now());
    let tries: Vec<(u64, u64, u64)> = (0..TRIES as u64)
        .map(|n| (n * 2, 100 + n, n * 2 + 1))
        .collect();
    let last = c.at(100 + TRIES as u64 - 1);
    let (mut clock, mut wait) = reads(&c, &tries);
    let from = measured(Edge::Start, None, &mut clock, &mut wait);
    assert_eq!(
        from,
        without(last, ms(TRIES as u64 * 2 - 1)),
        "the start takes the larger wait"
    );
    let (mut clock, mut wait) = reads(&c, &tries);
    let to = measured(Edge::End, None, &mut clock, &mut wait);
    assert_eq!(
        to,
        without(last, ms(TRIES as u64 * 2 - 2)),
        "the end takes the smaller wait"
    );
    assert!(to > from);
}

// BUDGET-2, TCK-1, TCK-3: an end is never before the last time of its thread, so no span ends
// before it starts and no end is before the end before it; a start is never lifted, so a lift never
// shortens the span that it starts.
#[test]
fn an_end_never_goes_back_and_a_start_is_never_lifted() {
    let c = Clock(Instant::now());
    let last = c.at(60);
    let (mut clock, mut wait) = reads(&c, &[(0, 50, 0)]);
    assert_eq!(measured(Edge::End, Some(last), &mut clock, &mut wait), last);
    let (mut clock, mut wait) = reads(&c, &[(0, 50, 0)]);
    assert_eq!(
        measured(Edge::Start, Some(last), &mut clock, &mut wait),
        c.at(50),
        "a start keeps its time"
    );
    let (mut clock, mut wait) = reads(&c, &[(0, 70, 0)]);
    assert_eq!(
        measured(Edge::Start, Some(last), &mut clock, &mut wait),
        c.at(70)
    );
}

// BUDGET-2, TCK-3: the last time of a thread is the latest time that it gave: a start before the
// last end leaves it, and the next end is not before that end.
#[test]
fn the_last_time_is_the_latest_one() {
    let c = Clock(Instant::now());
    let last = cell::Cell::new(None);
    let (mut clock, mut wait) = reads(&c, &[(0, 60, 0), (0, 50, 0), (0, 55, 0)]);
    let times =
        [Edge::End, Edge::Start, Edge::End].map(|edge| next(edge, &last, &mut clock, &mut wait));
    assert_eq!(times, [c.at(60), c.at(50), c.at(60)]);
    assert_eq!(last.get(), Some(c.at(60)));
}

// BUDGET-2, TCK-2: `without_stalls` turns the clock without stalls on for its own thread only.
#[test]
fn the_clock_without_stalls_is_on_only_for_the_thread_that_asks() {
    thread::spawn(|| {
        assert!(stall_free(Edge::Start).is_none(), "off on a new thread");
        without_stalls(stalled);
        assert!(
            stall_free(Edge::Start).is_some() && stall_free(Edge::End).is_some(),
            "on after the ask"
        );
        thread::spawn(|| assert!(stall_free(Edge::End).is_none(), "off on another thread"))
            .join()
            .unwrap();
    })
    .join()
    .unwrap();
}
