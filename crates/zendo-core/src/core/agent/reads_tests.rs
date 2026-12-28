//! The facts of the agent group about its background work, through messages only (COMP-4,
//! COMP-11): the reviews that the root shows and the job that runs.
use super::super::{Agent, Msg, Settle};
use crate::core::agent::background_work::{self as work, jobs};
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
        instructions: true,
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

/// The message that the agent tells its name, with whether it copies a session.
fn ready(fork: bool) -> Msg {
    let ready = link::Msg::Ready {
        name: "claude".into(),
        images: true,
        fork,
        instructions: true,
    };
    Msg::Connection(connection::Msg::Link(ready))
}

// ASIDE-6, COMP-3, COMP-7: the group reads whether the agent copies a session only from what it
// kept of the outs of the connection, and the kept fact follows each change that the connection
// tells.
#[test]
fn the_group_keeps_whether_the_agent_copies_a_session() {
    let mut g = Agent {
        cannot_fork: true,
        ..Agent::default()
    };
    assert!(g.cannot_fork(), "the group reads the fact that it keeps");
    g.update(ready(true), times::now());
    assert!(!g.cannot_fork(), "the agent copies a session");
    g.update(ready(false), times::now());
    assert!(g.cannot_fork(), "the agent told again: it copies none");
    g.update(ready(true), times::now());
    assert!(!g.cannot_fork());
}

// WORK-2, WORK-9, COMP-3, COMP-7: the group reads whether the agent can take a job, and so whether
// it is idle and when an automatic recap starts, only from what it kept of the outs of the work,
// and the kept fact follows each change that the work tells: up, a job, its end, down.
#[test]
fn the_group_keeps_whether_the_agent_takes_a_job() {
    let now = times::now();
    let g = Agent {
        takes_job: true,
        ..Agent::default()
    };
    assert!(
        g.takes_job() && g.idle(),
        "the group reads the fact that it keeps"
    );
    assert!(g.recap_at(now.instant).is_some());
    let mut g = up();
    assert!(g.takes_job() && g.idle());
    let start = jobs::Msg::Start {
        key: "(recap) a.md".into(),
        job: Box::default(),
    };
    g.update(Msg::Work(work::Msg::Jobs(start)), now);
    assert!(
        !g.takes_job() && g.recap_at(now.instant).is_none(),
        "a job runs"
    );
    g.update(Msg::Work(work::Msg::Jobs(jobs::Msg::Drop)), now);
    assert!(
        g.takes_job() && g.recap_at(now.instant).is_some(),
        "the job went"
    );
    let down = link::Msg::Down("gone".into());
    g.update(Msg::Connection(connection::Msg::Link(down)), now);
    assert!(!g.takes_job() && !g.idle(), "the agent went down");
}
