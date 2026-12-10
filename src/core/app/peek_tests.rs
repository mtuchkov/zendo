//! The held key of the other version without an app.
use super::*;

// TICKET-6, TICKET-7 (B4A-2): the read of the other version that a new hold replaces is cancelled,
// and so is the read that waits when the key goes up.
#[test]
fn the_read_that_a_hold_or_its_end_makes_old_is_cancelled() {
    let mut peek = Peek::default();
    let at = Instant::now();
    let (Some(main), None) = peek.update(Msg::Hold { other: Other::Main, at, doc: true }) else { panic!("a read starts") };
    let (Some(disk), replaced) = peek.update(Msg::Hold { other: Other::Disk, at, doc: true }) else { panic!("a read starts") };
    assert_eq!(replaced, Some(main), "the read of main is old");
    assert_eq!(peek.update(Msg::End), (None, Some(disk)), "the key went up: the read of the disk is old");
    assert_eq!(peek.update(Msg::End), (None, None), "no read waits");
}
