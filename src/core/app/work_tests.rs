//! The work without an app (ADR 0008).
use super::*;
use std::time::Instant;

fn job(rel: &str) -> RecapJob {
    RecapJob { rel: rel.into(), ..RecapJob::default() }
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
    assert_eq!(w.base(), Base::LastVisit);
    w.switch_base();
    assert_eq!((w.base(), w.delta_scroll()), (Base::GitHead, 0));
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

// ADR 0008: the agent has one job in the background.
#[test]
fn the_agent_has_one_job_in_the_background() {
    let mut w = Work::default();
    assert!(w.free());
    w.start(job("a.md"));
    assert!(!w.free());
    w.job_mut().unwrap().buf.push_str("text");
    assert_eq!(w.job().map(|j| j.buf.as_str()), Some("text"));
    assert_eq!(w.take_job().map(|j| j.rel), Some("a.md".into()));
    assert!(w.free());
}

// TICKET-4, TICKET-5: the model asks once for the file of the delta in git HEAD, again after a
// look at the disk, and takes only the answer to its last question.
#[test]
fn the_head_of_the_delta_is_asked_once_and_takes_the_last_answer() {
    let mut w = Work::default();
    let first = w.ask_head("a.md").expect("asked");
    assert!(w.ask_head("a.md").is_none() && w.head_of("a.md").is_none(), "one question for a document");
    w.head_again();
    let second = w.ask_head("a.md").expect("asked again after a look");
    w.head_read(first, "a.md".into(), Some("old".into()));
    assert!(w.head_of("a.md").is_none(), "the answer to an older question");
    w.head_read(second, "a.md".into(), Some("new".into()));
    assert_eq!(w.head_of("a.md"), Some(&Some("new".to_string())));
    assert!(w.head_of("b.md").is_none(), "a different document");
    let third = w.ask_head("b.md").expect("a new document");
    w.head_read(third, "b.md".into(), None);
    assert_eq!(w.head_of("b.md"), Some(&None), "not in git");
}

// WORK-2, WORK-9: while the runtime reads the input of a recap, no other job starts and the
// recap counts as waiting. A recap whose input came when the agent had no time goes first.
#[test]
fn the_input_of_a_recap_holds_the_work() {
    use crate::core::recaps::{Msg, Out};
    let (mut w, now) = (Work::default(), Instant::now());
    let ask = |rel: &str| Msg::Ask { rel: rel.into(), in_work: false, offline: false };
    w.recaps_msg(ask("a.md"));
    w.recaps_msg(Msg::Next(now));
    assert!(!w.free() && w.recaps().waits("a.md") && !w.recaps().waits("b.md"));
    w.recaps_msg(ask("b.md"));
    let input = crate::docs::disk::RecapInput { rel: "a.md".into(), ..Default::default() };
    assert_eq!(w.recaps_msg(Msg::Read { auto: false, input: Some(input), free: false, now }), []);
    assert!(w.free());
    assert_eq!(w.recaps_msg(Msg::Next(now)), [Out::Read { candidates: vec![("a.md".into(), None)], auto: false }], "it goes first");
    w.recaps_msg(Msg::Read { auto: false, input: None, free: true, now });
    w.recaps_msg(Msg::Auto(vec![("c.md".into(), None)]));
    assert!(!w.free(), "the input of an automatic recap");
}
