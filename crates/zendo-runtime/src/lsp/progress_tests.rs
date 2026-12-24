//! The progress of a server: its title and its percentage while it reads the code (part of NAV-4).

use super::{Progress, Works};
use serde_json::json;

fn step(token: serde_json::Value, value: serde_json::Value) -> serde_json::Value {
    json!({"token": token, "value": value})
}

fn state(open: usize, title: Option<&str>, percent: Option<u32>) -> Option<Progress> {
    Some(Progress {
        open,
        title: title.map(String::from),
        percent,
    })
}

#[test]
fn begin_report_and_end_give_the_state_of_the_work() {
    let mut works = Works::default();
    assert!(!works.reading());
    assert_eq!(
        works.apply(&step(
            json!("a"),
            json!({"kind": "begin", "title": "Indexing"})
        )),
        state(1, Some("Indexing"), None)
    );
    assert!(works.reading());
    assert_eq!(
        works.apply(&step(
            json!("a"),
            json!({"kind": "report", "percentage": 42, "message": "1/3"})
        )),
        state(1, Some("Indexing"), Some(42))
    );
    let end = works.apply(&step(json!("a"), json!({"kind": "end"})));
    assert_eq!(end, state(0, None, None));
    assert!(!works.reading() && !end.unwrap().reading());
    assert!(state(1, None, None).unwrap().reading());
}

#[test]
fn the_newest_work_shows_while_two_are_open() {
    let mut works = Works::default();
    works.apply(&step(
        json!("a"),
        json!({"kind": "begin", "title": "Indexing", "percentage": 10}),
    ));
    assert_eq!(
        works.apply(&step(
            json!(7),
            json!({"kind": "begin", "title": "Building"})
        )),
        state(2, Some("Building"), None)
    );
    assert_eq!(
        works.apply(&step(
            json!("a"),
            json!({"kind": "report", "percentage": 20})
        )),
        state(2, Some("Indexing"), Some(20))
    );
    assert_eq!(
        works.apply(&step(json!("a"), json!({"kind": "end"}))),
        state(1, Some("Building"), None)
    );
}

#[test]
fn a_step_of_no_work_changes_nothing() {
    let mut works = Works::default();
    assert_eq!(
        works.apply(&step(
            json!("x"),
            json!({"kind": "report", "percentage": 5})
        )),
        None
    );
    assert_eq!(works.apply(&step(json!("x"), json!({"kind": "end"}))), None);
    assert_eq!(
        works.apply(&json!({"value": {"kind": "begin"}})),
        None,
        "a step without a token"
    );
    assert_eq!(
        works.apply(&step(json!("x"), json!("a partial result"))),
        None
    );
}

#[test]
fn a_token_of_text_and_a_token_of_a_number_are_two_works() {
    let mut works = Works::default();
    works.apply(&step(json!("1"), json!({"kind": "begin", "title": "A"})));
    assert_eq!(
        works.apply(&step(json!(1), json!({"kind": "begin", "title": "B"}))),
        state(2, Some("B"), None)
    );
    assert_eq!(
        works.apply(&step(json!("1"), json!({"kind": "end"}))),
        state(1, Some("B"), None)
    );
}
