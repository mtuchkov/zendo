//! What the names and the titles tell the root, without a runtime.
use super::*;

// NAMES-10, FLOAT-18, FLOAT-23: a question for a name or a title that goes counts as asked, so
// the tick asks one at a time; a name that comes, or a question that only waits, does not.
#[test]
fn a_question_that_goes_counts_as_asked() {
    use crate::core::{names, titles};
    let mut app = App::default();
    assert!(names_said(&mut app, names::Out::Ask { n: 0, id: "s".into() }));
    assert!(!names_said(&mut app, names::Out::Named { id: "s".into(), name: "parser".into() }));
    assert_eq!(app.state.names.get("s").map(String::as_str), Some("parser"));
    assert!(titles_said(&mut app, titles::Out::Gone), "the question of a gone float is taken");
    assert!(!titles_said(&mut app, titles::Out::Flash("x".into())));
}
