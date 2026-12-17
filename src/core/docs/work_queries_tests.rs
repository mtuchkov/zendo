//! The plain answers of the docs group about the work, with no root (COMP-4).
use super::Docs;
use crate::core::docs::Msg;
use crate::core::work::{self, ENGAGED};
use crate::testing::now;

fn work(d: &mut Docs, msg: work::Msg) {
    d.update(Msg::Work(msg), now());
}

// COMP-4, VIEW-1: the pane is open after its message, and closed after the next.
#[test]
fn the_group_says_whether_the_delta_is_open() {
    let mut d = Docs::default();
    assert!(!d.delta_open());
    work(&mut d, work::Msg::Toggle);
    assert!(d.delta_open());
    work(&mut d, work::Msg::Close);
    assert!(!d.delta_open());
}

// WORK-1: the group says that the visit counts after enough moves, and no earlier.
#[test]
fn the_group_says_whether_the_visit_counts() {
    let mut d = Docs::default();
    assert!(!d.visit_counts(), "no visit");
    work(&mut d, work::Msg::Follow(Some("a.md".into())));
    work(&mut d, work::Msg::Interact(ENGAGED - 1));
    assert!(!d.visit_counts());
    work(&mut d, work::Msg::Interact(1));
    assert!(d.visit_counts());
}
