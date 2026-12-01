//! The update check without an app (ADR 0008).
use super::*;

// ADR 0008: a newer commit that the check found stays for the top line; a check that finds
// nothing leaves what an earlier one found.
#[test]
fn a_newer_commit_stays() {
    let mut u = Update::default();
    assert!(!u.found(None) && u.latest().is_none());
    assert!(u.found(Some("abc1234".to_string())));
    assert!(!u.found(None));
    assert_eq!(u.latest().map(String::as_str), Some("abc1234"));
    assert!(!u.upgrade_now());
    u.upgrade();
    assert!(u.upgrade_now());
}
