//! The decision of the hook of a panic, and the count of the guarded works, with no hook of the
//! process: a test changes no state that other tests share.
use super::{Restore, gives_back};
use std::panic::{self, AssertUnwindSafe};
use std::thread;

// FAIL-8, COMMAND-10: only a panic of the thread of the loop that no guard catches gives the
// terminal back; a panic in a guarded work or on another thread leaves it to the loop.
#[test]
fn only_a_panic_of_the_loop_that_no_guard_catches_gives_the_terminal_back() {
    let of_loop = thread::current().id();
    let other = thread::spawn(|| thread::current().id()).join().unwrap();
    assert!(
        gives_back(of_loop, of_loop, 0),
        "the loop ends by the panic"
    );
    assert!(
        !gives_back(of_loop, of_loop, 1),
        "a guard catches the panic of the loop"
    );
    assert!(!gives_back(of_loop, other, 0), "another thread panics");
}

// COMMAND-10: a guarded work counts while it runs, also nested, and the count goes down again
// when it ends by a panic, so the next panic of the loop gives the terminal back (FAIL-8).
#[test]
fn a_guarded_work_counts_while_it_runs() {
    assert_eq!(Restore::depth(), 0);
    let inner = Restore::guarded(|| Restore::guarded(Restore::depth));
    assert_eq!(inner, 2, "nested guarded works");
    let caught = panic::catch_unwind(AssertUnwindSafe(|| {
        Restore::guarded(|| panic!("a defect in a guarded work"))
    }));
    assert!(caught.is_err());
    assert_eq!(Restore::depth(), 0, "the count goes down after the panic");
}
