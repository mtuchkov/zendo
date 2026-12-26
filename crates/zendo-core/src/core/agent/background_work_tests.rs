//! The background work alone: a model and a message, and its model and its out-messages (COMP-4),
//! with no other component.
use super::background::{Bg, Msg as BgMsg};
use super::said::{job_started, title_asked};
use super::{BackgroundWork, Msg, Out, Processes, jobs, titles};
use crate::core::shared::agent::JobsOut;
use crate::core::shared::{At, LogFailure, RecapInput, TitleJob};
use crate::core::times;

fn at() -> At {
    times::now()
}

/// The background work with the background process `pgid` in the thread `key`.
fn running(pgid: u32, key: &str) -> BackgroundWork {
    let mut w = BackgroundWork::default();
    let found = Bg {
        pgid,
        label: format!("job {pgid}"),
        started: at().instant,
        key: key.into(),
        stopping: None,
    };
    let outs = w.update(BgMsg::Found(vec![found]).into(), at(), (&[], false));
    assert!(outs.is_empty(), "{outs:?}");
    w
}

/// The background work whose agent runs and told its name.
fn up() -> BackgroundWork {
    let mut w = BackgroundWork::default();
    let outs = w.update(Msg::agent_up(true), at(), (&[], false));
    assert!(matches!(&outs[..], [Out::TakesJob(true)]), "{outs:?}");
    w
}

fn took(outs: &[Out]) -> bool {
    outs.iter().any(|o| matches!(o, Out::Took))
}

// COMP-3, BG-3: `×` stops the group: the stop goes up as plain data, for the agent group to give the
// runtime as its own command.
#[test]
fn a_stop_goes_up_as_plain_data() {
    let mut w = running(7, "chat");
    let outs = w.update(Msg::stop_process(7), at(), (&[], false));
    assert!(
        matches!(&outs[..], [Out::Stop { pgid: 7, force: false, label }] if label == "job 7"),
        "{outs:?}"
    );
    assert_eq!(w.process_groups(), [7]);
}

// COMP-3, COMMAND-8, FAIL-1: the failure of the log of a stop goes up for the owner of the log file,
// as plain data.
#[test]
fn the_failure_of_the_log_of_a_stop_goes_up_for_its_owner() {
    let failure = LogFailure {
        file: "/repo/.zendo/agent.log".into(),
        error: "Not a directory".into(),
    };
    let mut w = BackgroundWork::default();
    let outs = w.update(
        Processes::log_failed(failure.clone()).into(),
        at(),
        (&[], false),
    );
    assert!(
        matches!(&outs[..], [Out::LogFailed(f)] if *f == failure),
        "{outs:?}"
    );
}

// COMP-3, BG-4: what only the root does goes up as plain data: the first quit with no process lets the
// quit go on.
#[test]
fn the_quit_with_no_process_goes_on() {
    let mut w = BackgroundWork::default();
    let outs = w.update(Msg::quit_processes(None), at(), (&[], false));
    assert!(matches!(&outs[..], [Out::MayQuit(true)]), "{outs:?}");
}

// COMP-3, NAMES-16, ADR 0008: a job of a throwaway session that ends gives its prompt to the agent
// group when it starts, and tells it to forget the session before the root hears the answer; the
// end itself stays in the pillar.
#[test]
fn a_job_of_a_throwaway_session_tells_its_prompt_and_its_end() {
    let mut w = up();
    let started = w.update(
        Msg::name_job("recap:name 1".into(), 0, "c".into()),
        at(),
        (&[], false),
    );
    assert!(
        matches!(&started[..], [Out::TakesJob(false)]),
        "the name job has its prompt already: {started:?}"
    );
    assert!(!w.takes_job(), "the job holds the agent");
    let ended = w.update(Msg::job_ended("recap:name 1".into()), at(), (&[], false));
    assert!(
        matches!(&ended[..], [Out::Forget(key), Out::Jobs(JobsOut::NameAnswered { n: 0, .. }), Out::TakesJob(true)]
            if key == "recap:name 1"),
        "{ended:?}"
    );
    assert!(w.takes_job(), "the job went");
}

// COMP-3, WORK-12: the read of the input of a recap goes up as plain data, and its answer starts
// the recap.
#[test]
fn the_read_of_a_recap_goes_up_and_its_answer_starts_it() {
    let mut w = up();
    w.update(Msg::recap_ask("a.md".into(), false), at(), (&[], false));
    let outs = w.update(Msg::next_recap(), at(), (&[], false));
    assert!(
        matches!(&outs[..], [Out::ReadRecap { candidates, auto: false }, Out::TakesJob(false)]
            if candidates[0].0 == "a.md"),
        "{outs:?}"
    );
    let input = RecapInput {
        rel: "a.md".into(),
        ..Default::default()
    };
    let read = w.update(Msg::recap_read(false, Some(input)), at(), (&[], false));
    let starts = |o: &Out| matches!(o, Out::Jobs(JobsOut::RecapStart { .. }));
    assert!(read.iter().any(starts), "{read:?}");
}

// FLOAT-18, FLOAT-19, COMP-7: the turn of the titles takes its turn only where a question goes: with
// no float and no closed float nothing goes; a closed float takes the turn with its question.
#[test]
fn a_title_turn_takes_its_turn_only_with_a_question() {
    let mut w = BackgroundWork::default();
    let none = w.update(Msg::TitleTurn(None), at(), (&[], false));
    assert!(!took(&none), "{none:?}");
    let opened = at().local;
    let closed = Msg::title_closed(opened, "/r/a.md".into(), "One.\nTwo.\nThree.".into(), false);
    w.update(closed, at(), (&[], false));
    let turn = w.update(Msg::TitleTurn(None), at(), (&[], false));
    assert!(took(&turn), "{turn:?}");
    let asks =
        |o: &Out| matches!(o, Out::Titles(titles::Out::Ask { job, .. }) if job.opened == opened);
    assert!(turn.iter().any(asks), "{turn:?}");
}

// WORK-2, NOTE-22, COMP-7: the turn of the jobs starts a review that waits, and takes its turn; with
// nothing that waits it takes none.
#[test]
fn a_job_turn_starts_a_review_that_waits() {
    let mut w = up();
    let none = w.update(Msg::JobTurn, at(), (&[], false));
    assert!(!took(&none), "{none:?}");
    w.update(Msg::review_ask("a.md".into()), at(), (&[], false));
    let turn = w.update(Msg::JobTurn, at(), (&[], false));
    assert!(took(&turn), "{turn:?}");
    let starts = |o: &Out| matches!(o, Out::Jobs(JobsOut::ReviewStart(rel)) if rel == "a.md");
    assert!(turn.iter().any(starts), "{turn:?}");
}

// WORK-2, NOTE-22, COMP-7: with a review and a file without metadata that wait, the turn of the jobs
// starts the review first; the question for the metadata waits for a later turn.
#[test]
fn a_job_turn_starts_the_review_before_the_metadata() {
    let mut w = up();
    w.update(Msg::meta_ask("b.md".into(), true), at(), (&[], false));
    w.update(Msg::review_ask("a.md".into()), at(), (&[], false));
    let turn = w.update(Msg::JobTurn, at(), (&[], false));
    let review = |o: &Out| matches!(o, Out::Jobs(JobsOut::ReviewStart(rel)) if rel == "a.md");
    let meta = |o: &Out| matches!(o, Out::Jobs(JobsOut::MetaAsk(_)));
    assert!(turn.iter().any(review), "{turn:?}");
    assert!(!turn.iter().any(meta), "the metadata waits: {turn:?}");
}

// NAMES-10, FLOAT-18, FLOAT-23, NOTE-22, WORK-9 (#314): a question for a title that goes, a question
// of a float that is gone, a review that starts and a file that takes its question for its metadata
// count as asked, so a settle asks one at a time; a question that only waits, a hint or a flash
// does not.
#[test]
fn only_a_title_or_a_job_that_goes_counts_as_asked() {
    let titles = Out::Titles;
    assert!(title_asked(&titles(titles::Out::Gone)));
    assert!(title_asked(&titles(titles::Out::Ask {
        job: TitleJob {
            opened: at().local,
            old: None
        },
        path: "/r/a.md".into()
    })));
    assert!(!title_asked(&titles(titles::Out::Waits)));
    assert!(!title_asked(&titles(titles::Out::Flash("x".into()))));
    assert!(job_started(&jobs::Out::Up(JobsOut::ReviewStart(
        "a.md".into()
    ))));
    assert!(job_started(&jobs::Out::Up(JobsOut::MetaAsk("a.md".into()))));
    assert!(!job_started(&jobs::Out::Up(JobsOut::ReviewHint)));
    assert!(!job_started(&jobs::Out::Up(JobsOut::Flash("x".into()))));
}

// PROFILE-14, FLOAT-19, COMP-3: while the naming is off, as the parent tells, no question for a title
// goes: a turn of the titles takes none, also for a closed float that waits.
#[test]
fn with_the_naming_off_a_title_turn_asks_nothing() {
    let mut w = BackgroundWork::default();
    let closed = Msg::title_closed(
        at().local,
        "/r/a.md".into(),
        "One.\nTwo.\nThree.".into(),
        false,
    );
    w.update(closed, at(), (&[], true));
    let turn = w.update(Msg::TitleTurn(None), at(), (&[], true));
    assert!(turn.is_empty(), "{turn:?}");
    let on = w.update(Msg::TitleTurn(None), at(), (&[], false));
    assert!(took(&on), "{on:?}");
}

// WORK-9, NAMES-16, COMP-3: the background work tells when the agent starts or stops taking a job,
// so the group decides its turns with no query of the work; a message that changes nothing tells
// nothing.
#[test]
fn the_work_tells_when_the_agent_can_take_a_job() {
    let mut w = BackgroundWork::default();
    let mut takes = |msg: Msg| {
        let outs = w.update(msg, at(), (&[], false)).into_iter();
        outs.filter_map(|o| {
            if let Out::TakesJob(t) = o {
                Some(t)
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
    };
    assert_eq!(takes(Msg::agent_up(true)), [true], "the agent came up");
    assert_eq!(takes(Msg::agent_up(true)), [false; 0], "no change");
    let job = TitleJob {
        opened: at().local,
        old: None,
    };
    assert_eq!(takes(Msg::title_job("t".into(), job)), [false], "a job");
    assert_eq!(takes(Msg::agent_up(false)), [false; 0], "a job still runs");
}
