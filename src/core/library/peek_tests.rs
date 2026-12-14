//! The held key of the other version without an app.
use super::*;

// TICKET-6, TICKET-7 (B4A-2): the read of the other version that a new hold replaces is cancelled,
// and so is the read that waits when the key goes up.
#[test]
fn the_read_that_a_hold_or_its_end_makes_old_is_cancelled() {
    let mut peek = Peek::default();
    let at = Instant::now();
    let (Some(main), None) = peek.update(Msg::Hold {
        other: Other::Main,
        at,
        doc: true,
    }) else {
        panic!("a read starts")
    };
    let (Some(disk), replaced) = peek.update(Msg::Hold {
        other: Other::Disk,
        at,
        doc: true,
    }) else {
        panic!("a read starts")
    };
    assert_eq!(replaced, Some(main), "the read of main is old");
    assert_eq!(
        peek.update(Msg::End),
        (None, Some(disk)),
        "the key went up: the read of the disk is old"
    );
    assert_eq!(peek.update(Msg::End), (None, None), "no read waits");
}

// FILES-46: the held key counts as up when no auto-repeat came for a while, the first wait longer
// than the next ones; a tick before that keeps the other version, a tick after it ends the hold.
#[test]
fn a_tick_ends_the_hold_once_no_repeat_came_for_a_while() {
    let mut peek = Peek::default();
    let at = Instant::now();
    assert_eq!(peek.ends(), None, "no key is held");
    peek.update(Msg::Hold {
        other: Other::Main,
        at,
        doc: false,
    });
    assert_eq!(
        peek.ends(),
        Some(at + FIRST_REPEAT + Duration::from_millis(1))
    );
    peek.update(Msg::Tick(at + FIRST_REPEAT));
    assert_eq!(
        peek.on(),
        Some(Other::Main),
        "the first repeat can still come"
    );
    peek.update(Msg::Hold {
        other: Other::Main,
        at,
        doc: false,
    });
    assert_eq!(
        peek.ends(),
        Some(at + NEXT_REPEAT + Duration::from_millis(1)),
        "the key repeats"
    );
    peek.update(Msg::Tick(at + NEXT_REPEAT + Duration::from_millis(1)));
    assert_eq!(peek.on(), None, "no repeat came for a while: the key is up");
}

// FILES-45, FILES-46: the release of the held key, or another key, ends the hold; one more
// auto-repeat of a key of another version does not.
#[test]
fn a_release_or_another_key_ends_the_hold() {
    let mut peek = Peek::default();
    let at = Instant::now();
    peek.update(Msg::Hold {
        other: Other::Disk,
        at,
        doc: false,
    });
    peek.update(Msg::Key {
        up: false,
        held: true,
    });
    assert_eq!(peek.on(), Some(Other::Disk), "the key repeats");
    peek.update(Msg::Key {
        up: false,
        held: false,
    });
    assert_eq!(peek.on(), None, "another key ends the hold");
    peek.update(Msg::Hold {
        other: Other::Disk,
        at,
        doc: false,
    });
    peek.update(Msg::Key {
        up: true,
        held: true,
    });
    assert_eq!(peek.on(), None, "the release ends the hold");
}
