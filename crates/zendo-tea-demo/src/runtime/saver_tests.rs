use std::time::{Duration, Instant};

use super::Saver;

const DEBOUNCE: Duration = Duration::from_millis(300);

#[test]
fn ten_changes_give_one_write() {
    // WRITE-9
    let mut saver = Saver::new(DEBOUNCE);
    let start = Instant::now();
    for v in 1..=10 {
        saver.note(Some(v), start + Duration::from_millis(v * 10));
        assert!(!saver.start(start + Duration::from_millis(v * 10)));
    }
    assert!(saver.start(start + Duration::from_millis(100) + DEBOUNCE));
    assert!(!saver.start(start + Duration::from_secs(5)), "one write");
}

#[test]
fn the_queue_keeps_only_the_last_request() {
    // WRITE-1, WRITE-2: while a write runs, the next one waits, and only the last one stays.
    let mut saver = Saver::new(Duration::ZERO);
    let now = Instant::now();
    saver.note(Some(1), now);
    assert!(saver.start(now));
    saver.note(Some(2), now);
    saver.note(Some(3), now);
    assert!(!saver.start(now), "one write at a time");
    assert_eq!(saver.wake(), None);
    saver.done();
    assert!(saver.start(now));
    saver.done();
    assert!(!saver.start(now), "version 2 was not written on its own");
    assert!(saver.is_idle());
}

#[test]
fn exit_does_not_wait_for_the_debounce() {
    // WRITE-7
    let mut saver = Saver::new(DEBOUNCE);
    let now = Instant::now();
    saver.note(Some(1), now);
    saver.hurry(now);
    assert!(saver.start(now));
}

#[test]
fn the_exit_tries_a_failed_write_once_more() {
    // WRITE-7, WRITE-3: a version that is still not saved after a failed write goes again at the
    // exit, one time. While the demo runs, only the next change tries again.
    let mut saver = Saver::new(DEBOUNCE);
    let now = Instant::now() + DEBOUNCE;
    saver.note(Some(1), now - DEBOUNCE);
    assert!(saver.start(now));
    saver.done();
    saver.note(Some(1), now);
    assert!(
        saver.is_idle(),
        "the failed version does not go again on its own"
    );
    saver.hurry(now);
    assert!(saver.start(now), "the exit tries again");
    saver.done();
    saver.note(Some(1), now);
    assert!(saver.is_idle(), "one more try, then the exit ends");
}

#[test]
fn the_exit_has_nothing_to_write_when_all_is_saved() {
    // WRITE-7
    let mut saver = Saver::new(DEBOUNCE);
    let now = Instant::now() + DEBOUNCE;
    saver.note(Some(1), now - DEBOUNCE);
    assert!(saver.start(now));
    saver.done();
    saver.note(None, now);
    saver.hurry(now);
    assert!(saver.is_idle());
}
