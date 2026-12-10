//! The search of a link that waits, without an app.
use super::*;

// TICKET-6, TICKET-1 (B4A-2): a new search gives the ticket of the one that it replaces, which is
// cancelled, and only the answer of the new one counts.
#[test]
fn a_new_search_of_a_link_cancels_the_one_that_waits() {
    let mut wait = LinkWait::default();
    let here: Here = (0, None);
    let WaitOut::Ticket(first, None) = wait.update(WaitMsg::Ask(here.clone())) else { panic!("a first search") };
    let WaitOut::Ticket(second, replaced) = wait.update(WaitMsg::Ask(here.clone())) else { panic!("a second search") };
    assert_eq!(replaced, Some(first));
    assert_eq!(wait.update(WaitMsg::Answer(first, here.clone())), WaitOut::Counts(false));
    assert_eq!(wait.update(WaitMsg::Answer(second, here)), WaitOut::Counts(true));
}
