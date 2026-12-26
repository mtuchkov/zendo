//! The facts of the agent group about its background work, through messages only (COMP-4,
//! COMP-11): the reviews that the root shows and the job that runs.
use super::super::{Agent, Msg, Settle};
use crate::core::agent::connection::{self, link};
use crate::core::times;

/// The group whose agent runs and told its name: the jobs know that it is up.
fn up() -> Agent {
    let mut g = Agent::default();
    let start = Msg::start_agent(
        "agent".into(),
        Default::default(),
        "/r".into(),
        "/r/log".into(),
    );
    g.update(start, times::now());
    let ready = link::Msg::Ready {
        name: "claude".into(),
        images: true,
        fork: true,
    };
    g.update(Msg::Connection(connection::Msg::Link(ready)), times::now());
    g
}

// WORK-13, COMP-11: the agent reads a file for its review while the review waits for the agent,
// and while its job runs; the review of the open file shows until another file opens.
#[test]
fn the_group_tells_the_review_that_it_reads_and_shows() {
    let mut g = up();
    assert!(!g.reads_for_review("a.md") && g.takes_job());
    g.update(Msg::review_ask("a.md".into()), times::now());
    assert!(g.reads_for_review("a.md"), "the review waits");
    assert!(!g.reads_for_review("b.md"));
    g.update(Msg::Settle(Settle::default()), times::now());
    g.update(
        Msg::review_text("a.md".into(), "# A\n".into()),
        times::now(),
    );
    assert!(g.reads_for_review("a.md"), "its job runs");
    assert!(!g.takes_job(), "the job holds the agent");
    let answer = "SUMMARY: short.\nLINE 2: why".to_string();
    g.update(Msg::review_done("a.md".into(), answer, None), times::now());
    let review = g.review_of("a.md").expect("the review shows");
    assert_eq!(review.lines, vec![(1, "why".to_string())]);
    assert!(g.review_of("b.md").is_none());
    g.update(Msg::review_here(Some("b.md".into())), times::now());
    assert!(g.review_of("a.md").is_none(), "another file opened");
}

// WORK-18, WORK-19, WORK-2: the idle agent has a time for an automatic recap until the root turns
// the automatic recaps off.
#[test]
fn the_automatic_recaps_are_on_until_they_are_turned_off() {
    let mut g = up();
    let now = times::now().instant;
    assert!(g.recap_at(now).is_some(), "on by default");
    g.update(Msg::recap_auto_off(), times::now());
    assert_eq!(g.recap_at(now), None);
}

// WORK-13, WORK-9: the agent reads a file for its review only in a review: a recap of the same
// file runs, and the head of the file tells no review.
#[test]
fn a_recap_of_the_file_is_no_read_for_its_review() {
    let mut g = up();
    let recap = Msg::recap_job(
        "(recap) a.md".into(),
        "a.md".into(),
        "h".into(),
        "# A\n".into(),
        false,
    );
    g.update(recap, times::now());
    assert!(g.writes_recap_of("a.md"), "the recap of the file runs");
    assert!(!g.reads_for_review("a.md"));
}
