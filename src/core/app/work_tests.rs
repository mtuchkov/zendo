//! The work without an app (ADR 0008).
use super::*;

/// A text of a base, as the runtime reads it.
fn read(text: &str) -> crate::docs::tree::base::AtBase {
    crate::docs::tree::base::AtBase { text: Some(text.into()), said: Default::default() }
}

// ADR 0008: the delta opens at its top; the other base starts at the top too; the draw keeps the
// scroll in the text.
#[test]
fn the_delta_opens_at_the_top_and_stays_in_the_text() {
    let mut w = Work::default();
    assert!(w.toggle_delta() && w.delta_open());
    w.scroll_delta(false, 30);
    w.scroll_delta(true, 5);
    assert_eq!(w.delta_scroll(), 25);
    assert_eq!(w.fit_delta(10), 10, "the last first row");
    w.delta_bottom();
    assert_eq!(w.fit_delta(40), 40);
    assert_eq!(w.base(), Base::Worktree);
    w.switch_base();
    assert_eq!((w.base(), w.delta_scroll()), (Base::LastVisit, 0));
    w.scroll_delta(true, 3);
    assert_eq!(w.delta_scroll(), 0);
    w.scroll_delta(false, 3);
    assert!(!w.toggle_delta() && w.delta_scroll() == 0);
    w.toggle_delta();
    w.close_delta();
    assert!(!w.delta_open());
}

// ADR 0008: a visit counts as work after an edit, or after enough scrolls and clicks.
#[test]
fn a_visit_counts_after_an_edit_or_enough_moves() {
    let mut w = Work::default();
    w.interact(100);
    assert!(!w.visit_counts(), "no visit: nothing to count");
    w.start_visit(Some("a.md".into()));
    w.interact(ENGAGED - 1);
    assert!(!w.visit_counts());
    w.interact(1);
    assert!(w.visit_counts());
    w.start_visit(Some("b.md".into()));
    assert!(!w.visit_counts(), "a new visit starts from nothing");
    w.mark_edited();
    assert!(w.visit_counts());
    assert_eq!(w.take_visit().map(|v| v.path), Some("b.md".into()));
    assert!(w.visit().is_none());
}

// TICKET-4, TICKET-5: the model asks once for the file of the delta in git HEAD, again after a
// look at the disk, and takes only the answer to its last question.
#[test]
fn the_head_of_the_delta_is_asked_once_and_takes_the_last_answer() {
    let mut w = Work::default();
    let (first, _) = w.ask_head("a.md").expect("asked");
    assert!(w.ask_head("a.md").is_none() && w.head_of("a.md").is_none(), "one question for a document");
    w.head_again();
    let (second, replaced) = w.ask_head("a.md").expect("asked again after a look");
    assert_eq!(replaced, Some(first), "TICKET-6: the older question is cancelled");
    w.head_read(first, "a.md".into(), read("old"));
    assert!(w.head_of("a.md").is_none(), "the answer to an older question");
    w.head_read(second, "a.md".into(), read("new"));
    assert_eq!(w.head_of("a.md"), Some(&Some("new".to_string())));
    assert!(w.head_of("b.md").is_none(), "a different document");
    let (third, _) = w.ask_head("b.md").expect("a new document");
    w.head_read(third, "b.md".into(), Default::default());
    assert_eq!(w.head_of("b.md"), Some(&None), "not in git");
}


// TICKET-7 (B4A-2): the delta pane closes while the read of the text in git HEAD waits: the read
// is cancelled, and the pane asks again when it opens.
#[test]
fn the_close_of_the_delta_cancels_the_read_of_the_head() {
    use crate::core::app::{WorkMsg as Msg, WorkOut as Out};
    let mut w = Work::default();
    assert!(matches!(&w.update(Msg::Toggle)[..], [Out::Open(true)]));
    let [Out::Head { ticket, .. }] = &w.update(Msg::AskHead("a.md".into()))[..] else { panic!("the head is asked") };
    let ticket = *ticket;
    let out = w.update(Msg::Toggle);
    assert!(matches!(&out[..], [Out::Open(false), Out::Cancel(t)] if *t == ticket), "{out:?}");
    w.update(Msg::Toggle);
    assert!(matches!(&w.update(Msg::AskHead("a.md".into()))[..], [Out::Head { .. }]), "asked again");
}

// WORK-6, WORK-14: the base of the delta starts at the base of the worktree, and the action
// `delta.base` switches it in turn to the last visit, git HEAD, `main` and `origin/main`, each from
// the top of the delta; the text of one base does not stand for the text of another.
#[test]
fn the_base_goes_in_turn_to_head_and_main() {
    let mut w = Work::default();
    let mut bases = vec![w.base()];
    for _ in 0..5 {
        w.scroll_delta(false, 4);
        w.switch_base();
        assert_eq!(w.delta_scroll(), 0);
        bases.push(w.base());
    }
    assert_eq!(bases, [Base::Worktree, Base::LastVisit, Base::GitHead, Base::Main, Base::OriginMain, Base::Worktree]);
    w.switch_base();
    w.switch_base();
    let (ticket, _) = w.ask_head("a.md").expect("the text in git HEAD is asked");
    w.head_read(ticket, "a.md".into(), read("head"));
    assert_eq!(w.head_of("a.md"), Some(&Some("head".to_string())));
    w.switch_base();
    assert_eq!(w.head_of("a.md"), None, "the text of HEAD is not the text of main");
    let (ticket, _) = w.ask_head("a.md").expect("the text in main is asked");
    w.head_read(ticket, "a.md".into(), read("main"));
    assert_eq!(w.head_of("a.md"), Some(&Some("main".to_string())));
    w.switch_base();
    assert_eq!(w.head_of("a.md"), None, "the text of main is not the text of origin/main");
}

// WORK-16: when the user chooses another base of the worktree, the delta reads its base again:
// the text of the old base does not stand for the new one.
#[test]
fn a_new_worktree_base_reads_the_base_again() {
    let mut w = Work::default();
    assert_eq!(w.base(), Base::Worktree);
    let (ticket, _) = w.ask_head("a.md").expect("the text at the base is asked");
    w.head_read(ticket, "a.md".into(), read("old base"));
    assert_eq!(w.head_of("a.md"), Some(&Some("old base".to_string())));
    assert!(w.ask_head("a.md").is_none(), "asked once");
    w.base_moved();
    assert_eq!(w.head_of("a.md"), None, "the old text is not the new base");
    let (ticket, _) = w.ask_head("a.md").expect("asked again");
    w.head_read(ticket, "a.md".into(), read("new base"));
    assert_eq!(w.head_of("a.md"), Some(&Some("new base".to_string())));
}
