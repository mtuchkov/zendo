//! The jobs of the agent without an app (COMP-4, ADR 0008).
use super::{Cmd, Jobs, Msg, Out, RecapInput, RecapJob, meta, recaps, reviews};
use std::time::Instant;

/// The ask of the user for the recap of `rel`.
fn ask(rel: &str) -> Msg {
    Msg::Recaps(recaps::Msg::Ask {
        rel: rel.into(),
        in_work: false,
        offline: false,
    })
}

/// The input of a recap of `rel`.
fn input(rel: &str) -> RecapInput {
    RecapInput {
        rel: rel.into(),
        ..Default::default()
    }
}

fn job(rel: &str) -> RecapJob {
    RecapJob {
        rel: rel.into(),
        ..RecapJob::default()
    }
}

// COMP-4, ADR 0008: the agent has one job in the background; its answer comes in parts, an error
// stays with it, and its end gives it back once.
#[test]
fn the_agent_has_one_job_in_the_background() {
    let (mut j, now) = (Jobs::default(), Instant::now());
    assert!(j.free());
    j.update(Msg::Start(Box::new(job("a.md"))), now);
    assert!(!j.free());
    j.update(Msg::Text("re".into()), now);
    j.update(Msg::Text("cap".into()), now);
    j.update(Msg::Failed("late".into()), now);
    let out = j.update(Msg::Ended("(recap) a.md".into()), now);
    assert!(
        matches!(&out[..], [Out::Ended { key, job }] if key == "(recap) a.md" && job.buf == "recap" && job.failed.as_deref() == Some("late"))
    );
    assert!(
        j.free() && j.update(Msg::Ended("k".into()), now).is_empty(),
        "once"
    );
    j.update(Msg::Start(Box::new(job("b.md"))), now);
    j.update(Msg::Drop, now);
    assert!(j.free(), "the agent went down");
}

// WORK-2, WORK-9: while the runtime reads the input of a recap, no other job starts and the
// recap counts as waiting. A recap whose input came when the agent had no time goes first.
#[test]
fn the_input_of_a_recap_holds_the_work() {
    let (mut j, now) = (Jobs::default(), Instant::now());
    j.update(ask("a.md"), now);
    j.update(Msg::Recaps(recaps::Msg::Next(now)), now);
    assert!(!j.free() && j.recaps().waits("a.md") && !j.recaps().waits("b.md"));
    j.update(ask("b.md"), now);
    let came = recaps::News::Input {
        auto: false,
        input: Some(Box::new(input("a.md"))),
    };
    let read = Msg::Recaps(recaps::Msg::Read {
        news: came,
        free: false,
        now,
    });
    assert!(j.update(read, now).is_empty());
    assert!(j.free());
    let next = j.update(Msg::Recaps(recaps::Msg::Next(now)), now);
    assert!(
        matches!(&next[..], [Out::Do(Cmd::Recaps(recaps::Cmd::Input { candidates, auto: false }))] if *candidates == [("a.md".to_string(), None)]),
        "it goes first"
    );
    let none = recaps::News::Input {
        auto: false,
        input: None,
    };
    let none = Msg::Recaps(recaps::Msg::Read {
        news: none,
        free: true,
        now,
    });
    j.update(none, now);
    let auto = vec![("c.md".into(), None)];
    j.update(Msg::Recaps(recaps::Msg::Auto(auto)), now);
    assert!(!j.free(), "the input of an automatic recap");
}

// WORK-2, WORK-9, COMP-6, ADR 0008: the jobs read the input of a recap with their own command, and
// the input that comes starts the recap only while the agent runs, has told its name and has no
// job; else the recap that the user asked for goes first again.
#[test]
fn the_input_of_a_recap_starts_it_while_the_agent_is_free() {
    let (mut j, now) = (Jobs::default(), Instant::now());
    let came = || {
        Msg::Read(recaps::News::Input {
            auto: false,
            input: Some(Box::new(input("a.md"))),
        })
    };
    let next = || Msg::Recaps(recaps::Msg::Next(now));
    j.update(ask("a.md"), now);
    let read = j.update(next(), now);
    assert!(
        matches!(&read[..], [Out::Do(Cmd::Recaps(recaps::Cmd::Input { candidates, auto: false }))] if *candidates == [("a.md".to_string(), None)]),
        "{read:?}"
    );
    assert!(j.update(came(), now).is_empty(), "the agent is not up");
    assert!(j.free() && j.recaps().waits("a.md"), "it goes first again");
    j.update(Msg::AgentUp(true), now);
    j.update(Msg::Start(Box::new(job("b.md"))), now);
    j.update(next(), now);
    assert!(j.update(came(), now).is_empty(), "the agent has a job");
    j.update(Msg::Drop, now);
    j.update(next(), now);
    let start = j.update(came(), now);
    assert!(
        matches!(&start[..], [Out::RecapStart { input, auto: false }] if input.rel == "a.md"),
        "{start:?}"
    );
    j.update(ask("c.md"), now);
    j.update(Msg::AgentUp(false), now);
    j.update(next(), now);
    let gone = Msg::Read(recaps::News::Input {
        auto: false,
        input: Some(Box::new(input("c.md"))),
    });
    assert!(j.update(gone, now).is_empty(), "the agent went down");
    assert!(j.recaps().waits("c.md"));
}

// COMP-5, NOTE-22, WORK-9: the jobs give the messages of the reviews and the metadata to them, and
// their outs back.
#[test]
fn the_jobs_route_the_reviews_and_the_metadata() {
    let (mut j, now) = (Jobs::default(), Instant::now());
    let review = j.update(Msg::Reviews(reviews::Msg::Ask("a.md".into())), now);
    assert!(
        matches!(&review[..], [Out::Reviews(reviews::Out::Asked)]),
        "{review:?}"
    );
    assert!(
        matches!(&j.update(Msg::Reviews(reviews::Msg::Next), now)[..], [Out::Reviews(reviews::Out::Start(rel))] if rel == "a.md")
    );
    assert!(matches!(
        &j.update(Msg::Meta(meta::Msg::Ask("b.md".into())), now)[..],
        [Out::Meta(meta::Out::Waits)]
    ));
    assert!(
        matches!(&j.update(Msg::Meta(meta::Msg::Next), now)[..], [Out::Meta(meta::Out::Ask(rel))] if rel == "b.md")
    );
}
