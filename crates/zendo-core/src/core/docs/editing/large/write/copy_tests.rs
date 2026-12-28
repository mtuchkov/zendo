use super::Copy;
use crate::core::shared::large_draft;

// DOC-37: one copy is asked for a base, and none while it is asked or held; a save merges over the
// copy that holds the base and renews it into the other key; the base that the draft leaves takes
// its copies with it.
#[test]
fn a_copy_is_asked_once_renewed_by_a_save_and_goes_with_its_base() {
    let mut copy = Copy::default();
    let (ticket, key) = copy.ask(7).expect("the first ask");
    assert!(copy.ask(7).is_none(), "no second ask while one runs");
    assert!(copy.answered(ticket, true) && copy.held());
    assert!(copy.ask(7).is_none(), "no ask while a copy is held");
    let sent = copy.for_save().expect("the save merges over the copy");
    assert_eq!(
        sent,
        large_draft::Copy {
            held: key,
            next: key ^ 1
        }
    );
    copy.saved(Some(true));
    assert_eq!(copy.for_save().map(|c| c.held), Some(key ^ 1), "renewed");
    copy.saved(None);
    let mut left = copy.left();
    assert!(!left.held());
    assert_eq!(left.take_gone(), [key ^ 1], "the copy of the old base goes");
    assert!(left.take_gone().is_empty(), "once");
}

// DOC-39, TICKET-1: an answer of an ask that the draft left is old, and changes nothing; the ask
// of the new base names the other key, so that the removal of the old copy cannot remove it.
#[test]
fn an_old_answer_changes_nothing_and_a_new_ask_takes_the_other_key() {
    let mut copy = Copy::default();
    let (old, key) = copy.ask(3).unwrap();
    let mut copy = copy.left();
    assert!(!copy.answered(old, true) && !copy.held());
    let (_, next) = copy.ask(3).unwrap();
    assert_ne!(next, key);
    assert_eq!(copy.take_gone(), [key]);
}

// DOC-40: a copy that failed, or met other bytes, is not asked again until the next save, which
// merges with no copy; a save that wrote but could not renew the copy leaves no copy of the base.
#[test]
fn a_refused_copy_waits_for_the_next_save() {
    let mut copy = Copy::default();
    let (ticket, key) = copy.ask(1).unwrap();
    assert!(copy.answered(ticket, false));
    assert_eq!(copy.take_gone(), [key]);
    assert!(copy.ask(1).is_none(), "no ask at each key after a refusal");
    assert!(
        copy.for_save().is_none(),
        "the save has no copy: the append rule"
    );
    let (ticket, key) = copy.ask(1).expect("the save asks again");
    assert!(copy.answered(ticket, true));
    copy.for_save();
    copy.saved(Some(false));
    assert!(!copy.held());
    assert_eq!(copy.take_gone(), [key, key ^ 1]);
}
