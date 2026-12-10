//! The status bar alone (COMP-4).
use super::*;

// COMP-4, ENV-7: messages that come together show one after another, each for its time.
#[test]
fn the_status_runs_alone() {
    let (mut s, at) = (Status::default(), Instant::now());
    s.update(Msg::SayEach(vec!["one".into(), "two".into()], at));
    assert_eq!(s.flash.as_ref().map(|(t, _)| t.as_str()), Some("one"));
    s.update(Msg::Tick(at + FLASH / 2));
    assert_eq!(s.flash.as_ref().map(|(t, _)| t.as_str()), Some("one"), "its time is not over");
    let later = at + FLASH + Duration::from_millis(1);
    s.update(Msg::Tick(later));
    assert_eq!(s.flash.as_ref().map(|(t, _)| t.as_str()), Some("two"));
    assert_eq!(s.ends_at(), Some(later + FLASH));
    s.update(Msg::Tick(later + FLASH + Duration::from_millis(1)));
    assert!(s.flash.is_none());
}

// COMP-4, ENV-7, A6W-120: words that are no longer true go only when they show, and the next
// message that waits shows in their place.
#[test]
fn words_that_are_no_longer_true_go() {
    let (mut s, at) = (Status::default(), Instant::now());
    s.update(Msg::SayEach(vec!["one".into(), "two".into()], at));
    s.update(Msg::Unsay("two".into(), at));
    assert_eq!(s.flash.as_ref().map(|(t, _)| t.as_str()), Some("one"), "another message shows");
    s.update(Msg::Unsay("one".into(), at + FLASH / 2));
    assert_eq!(s.flash, Some(("two".into(), at + FLASH / 2)));
    s.update(Msg::Unsay("two".into(), at + FLASH));
    assert!(s.flash.is_none());
}
