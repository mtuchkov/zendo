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

// NOTE-22, WORK-9: a review that starts, and a file that takes its question for its metadata,
// count as the job of the tick; a hint or a flash does not.
#[test]
fn a_job_that_starts_counts_as_asked() {
    use crate::core::{meta, reviews};
    let mut app = App::default();
    assert!(!reviews_said(&mut app, reviews::Out::Flash("x".into())));
    assert!(meta_said(&mut app, meta::Out::Ask("a.md".into())), "the file took its question");
    assert!(!meta_said(&mut app, meta::Out::Flash("x".into())));
    assert!(reviews_said(&mut app, reviews::Out::Start("missing.md".into())), "the review of a file that is gone is taken");
}

// WORK-9, COMP-3: a review that waits starts on the tick of the jobs, and the tick counts it.
#[test]
fn a_review_that_waits_starts_on_the_tick() {
    use crate::core::agent::Msg as Group;
    use crate::core::{jobs, reviews};
    let mut app = App::default();
    app.agent_msg(Group::Jobs(jobs::Msg::Reviews(reviews::Msg::Ask("a.md".into()))));
    assert!(crate::core::app::agent_step(&mut app, Group::Jobs(jobs::Msg::Reviews(reviews::Msg::Next))));
    assert!(!crate::core::app::agent_step(&mut app, Group::Jobs(jobs::Msg::Reviews(reviews::Msg::Next))), "none waits");
}

// NOTE-22, COMP-3: a file that waits for its title takes its question on the tick of the jobs, and
// the tick counts it.
#[test]
fn a_file_that_waits_for_its_metadata_takes_the_tick() {
    use crate::core::agent::Msg as Group;
    use crate::core::{jobs, meta};
    let mut app = App::default();
    app.agent_msg(Group::Jobs(jobs::Msg::Meta(meta::Msg::Ask("a.md".into()))));
    assert!(crate::core::app::agent_step(&mut app, Group::Jobs(jobs::Msg::Meta(meta::Msg::Next))));
    assert!(!crate::core::app::agent_step(&mut app, Group::Jobs(jobs::Msg::Meta(meta::Msg::Next))), "none waits");
}
