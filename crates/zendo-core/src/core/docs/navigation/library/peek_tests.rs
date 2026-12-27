//! The held key of the other version without an app.
use super::{Duration, FIRST_REPEAT, Msg, NEXT_REPEAT, Other, Peek};
use crate::core::shared::other::PeekView;
use zendo_test_support::testing;

// TICKET-6, TICKET-7 (B4A-2): the read of the other version that a new hold replaces is cancelled,
// and so is the read that waits when the key goes up.
#[test]
fn the_read_that_a_hold_or_its_end_makes_old_is_cancelled() {
    let mut peek = Peek::default();
    let at = testing::now();
    let (Some(main), None, false) = peek.update(
        Msg::Hold {
            other: Other::Main,
            doc: true,
        },
        at,
    ) else {
        panic!("a read starts")
    };
    let (Some(disk), replaced, false) = peek.update(
        Msg::Hold {
            other: Other::Disk,
            doc: true,
        },
        at,
    ) else {
        panic!("a read starts")
    };
    assert_eq!(replaced, Some(main), "the read of main is old");
    assert_eq!(
        peek.update(Msg::End, at),
        (None, Some(disk), true),
        "the key went up: the read of the disk is old"
    );
    assert_eq!(
        peek.update(Msg::End, at),
        (None, None, false),
        "no read waits"
    );
}

// FILES-46: the held key counts as up when no auto-repeat came for a while, the first wait longer
// than the next ones; a tick before that keeps the other version, a tick after it ends the hold.
#[test]
fn a_tick_ends_the_hold_once_no_repeat_came_for_a_while() {
    let mut peek = Peek::default();
    let at = testing::now();
    assert_eq!(peek.ends(), None, "no key is held");
    peek.update(
        Msg::Hold {
            other: Other::Main,
            doc: false,
        },
        at,
    );
    assert_eq!(
        peek.ends(),
        Some(at + FIRST_REPEAT + Duration::from_millis(1))
    );
    peek.update(Msg::Tick, at + FIRST_REPEAT);
    assert_eq!(
        peek.on(),
        Some(Other::Main),
        "the first repeat can still come"
    );
    peek.update(
        Msg::Hold {
            other: Other::Main,
            doc: false,
        },
        at,
    );
    assert_eq!(
        peek.ends(),
        Some(at + NEXT_REPEAT + Duration::from_millis(1)),
        "the key repeats"
    );
    peek.update(Msg::Tick, at + NEXT_REPEAT + Duration::from_millis(1));
    assert_eq!(peek.on(), None, "no repeat came for a while: the key is up");
}

// FILES-45, FILES-46: the release of the held key, or another key, ends the hold; one more
// auto-repeat of a key of another version does not.
#[test]
fn a_release_or_another_key_ends_the_hold() {
    let mut peek = Peek::default();
    let at = testing::now();
    peek.update(
        Msg::Hold {
            other: Other::Disk,
            doc: false,
        },
        at,
    );
    peek.update(
        Msg::Key {
            up: false,
            held: true,
        },
        at,
    );
    assert_eq!(peek.on(), Some(Other::Disk), "the key repeats");
    peek.update(
        Msg::Key {
            up: false,
            held: false,
        },
        at,
    );
    assert_eq!(peek.on(), None, "another key ends the hold");
    peek.update(
        Msg::Hold {
            other: Other::Disk,
            doc: false,
        },
        at,
    );
    peek.update(
        Msg::Key {
            up: true,
            held: true,
        },
        at,
    );
    assert_eq!(peek.on(), None, "the release ends the hold");
}

// MSG-3 (#302): the held key takes the time of the message of the root as a parameter of its
// update: a hold keeps it, and a tick at a later time ends the hold.
#[test]
fn the_held_key_takes_the_time_of_its_update() {
    let mut peek = Peek::default();
    let at = testing::now();
    peek.update(
        Msg::Hold {
            other: Other::Disk,
            doc: false,
        },
        at,
    );
    assert_eq!(
        peek.ends(),
        Some(at + FIRST_REPEAT + Duration::from_millis(1))
    );
    peek.update(Msg::Tick, at + FIRST_REPEAT + Duration::from_millis(1));
    assert_eq!(peek.on(), None, "the key is up");
}

// FILES-45, FILES-46, VIEW-1: the view of the held key gives what the screen draws of it: the
// version that it shows and when the key counts as up; nothing once the key is up.
#[test]
fn the_view_gives_the_version_of_the_held_key_and_its_end() {
    let (mut peek, at) = (Peek::default(), testing::now());
    assert_eq!(peek.view(), PeekView::default(), "no key is held");
    peek.update(
        Msg::Hold {
            other: Other::Disk,
            doc: false,
        },
        at,
    );
    assert_eq!(
        peek.view(),
        PeekView {
            on: Some(Other::Disk),
            ends: Some(at + FIRST_REPEAT + Duration::from_millis(1)),
        }
    );
    peek.update(Msg::End, at);
    assert_eq!(peek.view(), PeekView::default(), "the key is up");
}

// FILES-45, FILES-46, COMP-8: the held key tells when its hold ends, so the library tells the end
// with no read of the key: an end of a hold, also by a tick, tells it once; a new hold does not.
#[test]
fn the_end_of_a_hold_tells_itself() {
    let mut peek = Peek::default();
    let at = testing::now();
    let hold = |other| Msg::Hold { other, doc: false };
    assert!(!peek.update(hold(Other::Main), at).2, "a hold starts");
    assert!(!peek.update(hold(Other::Disk), at).2, "another version");
    assert!(peek.update(Msg::End, at).2, "the key went up");
    assert!(!peek.update(Msg::End, at).2, "no key is held");
    peek.update(hold(Other::Main), at);
    assert!(
        peek.update(Msg::Tick, at + FIRST_REPEAT * 2).2,
        "no repeat came"
    );
}
