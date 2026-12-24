//! The decision of the stop, with no state of the process: a test does not stop the writes of
//! the other tests.
use super::{alive, refuse};

// FAIL-9: after the stop a write gets an error that says why, and before it none.
#[test]
fn a_write_after_the_stop_gets_an_error() {
    let refused = refuse(true).unwrap_err().to_string();
    assert!(refused.contains("no write starts"), "{refused}");
    assert!(
        refuse(false).is_ok() && alive().is_ok(),
        "no panic ended this process"
    );
}
