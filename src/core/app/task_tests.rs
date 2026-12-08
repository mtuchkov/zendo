//! The tasks of the requests with a ticket.
use super::*;

// TICKET-6: a cancel names the field and the ticket: the tickets of two fields can be equal.
#[test]
fn a_cancel_names_the_field_and_the_ticket() {
    let ticket = crate::core::app::Latest::<()>::default().start().0;
    let preview = Cmd::FindPreview { ticket, path: "a.md".into(), line: 0, width: 80, height: 20 };
    assert_eq!(preview.task(), Some((Task::Preview, ticket)));
    assert!(matches!(Cmd::cancel(Task::Preview, Some(ticket)), Some(Cmd::Cancel(Task::Preview, t)) if t == ticket));
    assert!(Cmd::cancel(Task::Peek, None).is_none());
    assert_eq!(Cmd::Ring.task(), None);
}
