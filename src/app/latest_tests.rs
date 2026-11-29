use super::Latest;

#[test]
fn latest_keeps_only_the_newest() {
    // TICKET-1, TICKET-5: the answer to an old request does not overwrite the newer one.
    let mut field = Latest::new("");
    let (first, _) = field.start();
    let (second, _) = field.start();
    assert!(field.resolve(second, "abc"));
    assert!(!field.resolve(first, "ab"));
    assert_eq!(*field.value(), "abc");
    assert!(!field.is_waiting());
}

#[test]
fn start_cancels_the_waiting_ticket() {
    // TICKET-4, TICKET-6: a new request names the old one to cancel.
    let mut field = Latest::new(0);
    let (first, none) = field.start();
    let (second, cancel) = field.start();
    assert_eq!(none, None);
    assert_eq!(cancel, Some(first));
    assert_ne!(first, second);
}

#[test]
fn an_answer_after_a_newer_request_is_discarded() {
    // TICKET-3: the ticket, not the cancellation, keeps the value right. A value from a second
    // source takes a ticket of its own, so the request that waited is old.
    let mut field = Latest::new(1);
    let (asked, _) = field.start();
    let (second_source, cancel) = field.start();
    assert_eq!(cancel, Some(asked));
    assert!(field.resolve(second_source, 2));
    assert!(!field.resolve(asked, 3));
    assert_eq!(*field.value(), 2);
}

#[test]
fn an_edit_changes_the_value_and_no_request() {
    // TICKET-12, TICKET-5: an event edits the value in place. A request that waits still waits,
    // and its answer takes the place of the edited value; an old answer still does not.
    let mut field = Latest::new(vec![1]);
    let (old, _) = field.start();
    let (latest, _) = field.start();
    field.edit().push(2);
    assert_eq!((field.value(), field.is_waiting()), (&vec![1, 2], true));
    assert!(!field.resolve(old, vec![9]));
    assert_eq!(field.value(), &vec![1, 2]);
    assert!(field.resolve(latest, vec![3]));
    assert_eq!(field.value(), &vec![3]);
}
