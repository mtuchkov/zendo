//! The budget of the core with the times that a test gives.
use super::*;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

// BUDGET-3, BUDGET-5, BUDGET-7: a cycle with a paste of 20 ms and two cursor keys of 1 ms each
// gets one record, with the time of the cycle, of the view, and of each type of message; a second
// cycle of 2 ms gets none.
#[test]
fn a_slow_cycle_gets_a_record() {
    let mut budget = Budget::default();
    budget.updated("Paste", ms(20));
    budget.updated("Key", ms(1));
    budget.updated("Key", ms(1));
    let (cycle, record) = budget.viewed(ms(3));
    let record = record.expect("a record of the slow cycle");
    assert_eq!(cycle, ms(25));
    assert_eq!((record["kind"].as_str(), record["micros"].as_u64(), record["view_micros"].as_u64()), (Some("slow_cycle"), Some(25_000), Some(3_000)), "{record}");
    assert_eq!(record["messages"]["Paste"], serde_json::json!({ "count": 1, "micros": 20_000, "longest_micros": 20_000 }));
    assert_eq!(record["messages"]["Key"], serde_json::json!({ "count": 2, "micros": 2_000, "longest_micros": 1_000 }));
    budget.updated("Key", ms(1));
    let (cycle, record) = budget.viewed(ms(1));
    assert_eq!((cycle, record), (ms(2), None), "the second cycle is within the budget, and the first one is gone");
}

// BUDGET-6: an `update` of half of the budget or more gets a record of its own, with the type of
// its message and its time; a shorter one gets none.
#[test]
fn a_slow_update_gets_a_record() {
    let mut budget = Budget::default();
    assert!(budget.updated("Key", Duration::from_micros(3_999)).is_none());
    let record = budget.updated("Paste", ms(4)).expect("a record of the slow update");
    assert_eq!(record, serde_json::json!({ "kind": "slow_update", "message": "Paste", "micros": 4_000 }));
}

// BUDGET-1: a cycle of exactly the budget is within it.
#[test]
fn a_cycle_of_the_budget_is_within_it() {
    let mut budget = Budget::default();
    budget.updated("Key", ms(3));
    assert!(budget.viewed(ms(5)).1.is_none());
}

// BUDGET-5: the longest `update` of a type is the longest of the cycle, not the last one.
#[test]
fn the_longest_update_of_a_type_is_kept() {
    let mut budget = Budget::with_limit(Duration::ZERO);
    budget.updated("Key", ms(3));
    budget.updated("Key", ms(1));
    let record = budget.viewed(ms(1)).1.expect("a record");
    assert_eq!(record["messages"]["Key"]["longest_micros"].as_u64(), Some(3_000));
}
