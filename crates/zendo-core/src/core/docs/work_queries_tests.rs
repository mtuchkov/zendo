//! The plain answers of the docs group about the work, with no root (COMP-4).
use super::Docs;
use crate::core::docs::Msg;
use crate::core::docs::editing;
use crate::core::docs::editing::work::{self, ENGAGED};
use crate::core::shared::ink;
use crate::core::shared::theme::THEMES;
use crate::core::times::now;
use std::path::Path;

fn work(d: &mut Docs, msg: work::Msg) {
    d.update(Msg::Editing(editing::Msg::Work(msg)), now());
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

// WORK-6, WORK-15, COMP-2: the group names the base of the delta from the facts that the root gives,
// the last visit and the name of the base of the worktree, and gives the text of the base as a fact;
// with no base chosen for the checkout, the tree names none.
#[test]
fn the_group_names_the_base_of_the_delta() {
    let mut d = Docs::default();
    assert_eq!(d.base_name(Path::new(".worktrees/1")), None);
    let visit = || {
        Some((
            "since your last visit · Tue 1 Dec 10:30".to_string(),
            5,
            "kept\n",
        ))
    };
    assert_eq!(
        d.delta_base_label("a.md", visit(), Some("main".into())),
        ("vs worktree base main".to_string(), 0)
    );
    work(&mut d, work::Msg::SwitchBase);
    assert_eq!(
        d.delta_base_text("a.md", visit(), None),
        (
            "since your last visit · Tue 1 Dec 10:30".to_string(),
            Some("kept\n".to_string())
        )
    );
}

// VIEW-4 (S81-121), BUDGET-1: the group says how many recaps the work laid so far, and the same
// recap again lays none.
#[test]
fn the_group_says_how_many_recaps_the_work_laid() {
    let mut d = Docs::default();
    assert_eq!(d.recaps_laid(), 0);
    work(&mut d, work::Msg::LayRecaps(vec![("- one".into(), 40)]));
    work(&mut d, work::Msg::LayRecaps(vec![("- one".into(), 40)]));
    assert_eq!(d.recaps_laid(), 1);
}

// VIEW-4 (S81-121), COMP-4: the group gives the rows of a recap at a width that the work laid, for
// the head of a note; none before the work lays them, and none at another width.
#[test]
fn the_group_gives_the_rows_of_a_recap_that_the_work_laid() {
    let mut d = Docs::default();
    assert!(d.recap_rows("- one", 40).is_none(), "not laid yet");
    work(&mut d, work::Msg::LayRecaps(vec![("- one".into(), 40)]));
    assert!(
        d.recap_rows("- one", 40)
            .is_some_and(|rows| !rows.is_empty())
    );
    assert!(d.recap_rows("- one", 30).is_none(), "another width");
}

// VIEW-4 (S81-121), VIEW-1: the group draws the rows of a recap that the work laid as lines in the
// colors of the theme, for the head of a note; no lines before the work lays them, and none at
// another width.
#[test]
fn the_group_draws_the_rows_of_a_recap_that_the_work_laid() {
    let mut d = Docs::default();
    let t = THEMES[0];
    assert!(d.recap_lines("- one", 40, &t).is_empty(), "not laid yet");
    work(&mut d, work::Msg::LayRecaps(vec![("- one".into(), 40)]));
    let lines = d.recap_lines("- one", 40, &t);
    let laid = d.recap_rows("- one", 40).expect("the rows are laid");
    assert_eq!(
        lines,
        ink::lines(laid, &t),
        "the rows in the colors of the theme"
    );
    assert!(!lines.is_empty());
    assert!(d.recap_lines("- one", 30, &t).is_empty(), "another width");
}
