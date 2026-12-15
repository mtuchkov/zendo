use super::{fork, fork_of, known, parse, show};

// FORK-1: a fork has the id `<parent id>-<n>`; the board keeps it as a number.
#[test]
fn a_fork_id_reads_and_shows_as_parent_and_number() {
    assert_eq!(parse("0-1"), Some(fork(0, 1)));
    assert_eq!(show(fork(2, 3)), "2-3");
    assert_eq!(fork_of(fork(4, 0)), Some((4, 0)));
    assert_eq!(parse("3"), Some(3));
    assert_eq!(show(3), "3");
    assert_eq!(fork_of(3), None);
}

// FORK-1: only the ids of agent sessions and of their forks are known.
#[test]
fn other_ids_are_not_known() {
    for text in ["5", "9-0", "0-100", "a-1", "0-", "-1", "", "1-2-3"] {
        assert_eq!(parse(text), None, "{text}");
    }
    assert!(!known(fork(5, 0)));
    assert!(known(fork(0, 99)));
}
