use super::*;

// FORK-20: each fork keeps its slot; a new fork gets a free one, never the slot that waits for the
// end of a turn.
#[test]
fn a_fork_slot_is_its_own_and_never_the_held_one() {
    let mut s = Sessions::default();
    let first = SESSIONS + TERMINALS;
    let a = s.fork_slot(100, None).unwrap();
    assert_eq!(a, first);
    assert_eq!(s.fork_slot(100, None), Some(a), "the same fork, the same slot");
    assert_eq!(s.zendo_id(a), 100);
    let all: Vec<usize> = (1..super::super::FORK_SLOTS).map(|k| s.fork_slot(100 + k, None).unwrap()).collect();
    assert_eq!(all.len(), super::super::FORK_SLOTS - 1);
    // Every slot had a fork, and none runs: a new fork takes one, but not the held one.
    assert_ne!(s.fork_slot(200, Some(first)), Some(first));
}
