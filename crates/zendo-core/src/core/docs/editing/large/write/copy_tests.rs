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
    copy.saved(Some(true), true);
    assert_eq!(copy.for_save().map(|c| c.held), Some(key ^ 1), "renewed");
    copy.saved(None, true);
    let mut left = copy.left();
    assert!(!left.held());
    assert_eq!(
        left.take_gone(),
        [key, key ^ 1],
        "the copies of the old bases go"
    );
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
    assert!(
        !copy.answered(old, false),
        "the old answer is old also after the new ask (TICKET-1)"
    );
}

// DOC-40: a copy that failed, or met other bytes, is not asked again at each key; the next save
// asks for it again, before the save in the ordered lane, and names it; a save that wrote but could
// not renew the copy leaves no copy of the base.
#[test]
fn a_refused_copy_waits_for_the_next_save() {
    let mut copy = Copy::default();
    let (ticket, key) = copy.ask(1).unwrap();
    assert!(copy.answered(ticket, false));
    assert_eq!(copy.take_gone(), [key]);
    assert!(copy.ask(1).is_none(), "no ask at each key after a refusal");
    let (ticket, key) = copy.retry(1).expect("the save asks again");
    assert!(copy.retry(1).is_none(), "one ask at a time");
    assert_eq!(
        copy.for_save().map(|c| c.held),
        Some(key),
        "the save names it"
    );
    assert!(copy.answered(ticket, true));
    copy.saved(Some(false), true);
    assert!(!copy.held());
    assert_eq!(copy.take_gone(), [key, key ^ 1]);
}

// DOC-37 (issue #72): a save that starts while the copy is still asked names that copy: the copy
// runs before the save in the ordered lane, and the runtime reads it only while it holds the base.
#[test]
fn a_save_before_the_copy_answers_names_the_asked_copy() {
    let mut copy = Copy::default();
    let (ticket, key) = copy.ask(2).unwrap();
    let sent = copy.for_save().expect("the asked copy");
    assert_eq!(
        sent,
        large_draft::Copy {
            held: key,
            next: key ^ 1
        }
    );
    assert!(copy.answered(ticket, true));
    copy.saved(Some(true), true);
    assert_eq!(
        copy.for_save().map(|c| c.held),
        Some(key ^ 1),
        "the renewed copy"
    );
    assert_eq!(copy.take_gone(), [key], "the copy before the save goes");
}

// DOC-37, TICKET-1 (issue #72): a save over a copy that is still asked decides it: when the save
// wrote without a copy, both keys go, and a late answer of the ask is old.
#[test]
fn a_save_over_an_asked_copy_makes_its_late_answer_old() {
    let mut copy = Copy::default();
    let (ticket, key) = copy.ask(4).unwrap();
    copy.for_save();
    copy.saved(Some(false), true);
    assert_eq!(copy.take_gone(), [key, key ^ 1]);
    assert!(
        !copy.answered(ticket, true) && !copy.held(),
        "the late answer is old"
    );
}

// DOC-38, WRITE-18 (issue #72): a merge with keys typed during it whose renewal failed keeps the
// copy of the base, which still holds what the draft is over; only the part of the renewal goes.
#[test]
fn a_failed_renewal_of_a_merge_keeps_the_base_copy() {
    let mut copy = Copy::default();
    let (ticket, key) = copy.ask(5).unwrap();
    assert!(copy.answered(ticket, true));
    copy.for_save();
    copy.saved(Some(false), false);
    assert!(copy.held(), "the base copy stays");
    assert_eq!(copy.take_gone(), [key ^ 1]);
    assert_eq!(copy.for_save().map(|c| c.held), Some(key));
}
