use super::{Then, WaitMsg, WaitOut, Waiting, Waits};

/// An action that waits for the look at the checkout of the fork `0-1`.
fn close() -> Waiting {
    Waiting::Dirty(Then::CloseFork("(fork 0-1)".into()))
}

/// The ticket of the question for which `waiting` waits.
fn ask(waits: &mut Waits, waiting: Waiting) -> u64 {
    match waits.update(WaitMsg::Wait(waiting)) {
        Some(WaitOut::Asked(ticket)) => ticket,
        other => panic!("no ticket: {other:?}"),
    }
}

// TICKET-1: each question gets a ticket that no question had before, also after an answer.
#[test]
fn the_tickets_only_grow() {
    let mut waits = Waits::default();
    let first = ask(&mut waits, close());
    let second = ask(&mut waits, close());
    assert!(second > first);
    waits.update(WaitMsg::Answered(second));
    assert!(
        ask(&mut waits, close()) > second,
        "an answered ticket is not given again"
    );
}

// TICKET-1: the answer to a question gives the action that waits for it once; an answer whose
// ticket does not wait gives none.
#[test]
fn an_answer_gives_its_action_once() {
    let mut waits = Waits::default();
    let ticket = ask(&mut waits, close());
    assert!(
        waits.update(WaitMsg::Answered(ticket + 1)).is_none(),
        "an unknown ticket"
    );
    let answered = waits.update(WaitMsg::Answered(ticket));
    assert!(
        matches!(answered, Some(WaitOut::Answered(Waiting::Dirty(Then::CloseFork(ref k)))) if k == "(fork 0-1)"),
        "{answered:?}"
    );
    assert!(
        waits.update(WaitMsg::Answered(ticket)).is_none(),
        "the action goes once"
    );
}
