//! The jobs of the agent without an app (COMP-4, ADR 0008).
use super::{Jobs, Msg, Out, RecapJob, meta, recaps, reviews};
use crate::docs::disk::RecapInput;
use std::time::Instant;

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
    let mut j = Jobs::default();
    assert!(j.free());
    j.update(Msg::Start(Box::new(job("a.md"))));
    assert!(!j.free());
    j.update(Msg::Text("re".into()));
    j.update(Msg::Text("cap".into()));
    j.update(Msg::Failed("late".into()));
    let out = j.update(Msg::Ended("(recap) a.md".into()));
    assert!(
        matches!(&out[..], [Out::Ended { key, job }] if key == "(recap) a.md" && job.buf == "recap" && job.failed.as_deref() == Some("late"))
    );
    assert!(
        j.free() && j.update(Msg::Ended("k".into())).is_empty(),
        "once"
    );
    j.update(Msg::Start(Box::new(job("b.md"))));
    j.update(Msg::Drop);
    assert!(j.free(), "the agent went down");
}

// WORK-2, WORK-9: while the runtime reads the input of a recap, no other job starts and the
// recap counts as waiting. A recap whose input came when the agent had no time goes first.
#[test]
fn the_input_of_a_recap_holds_the_work() {
    let (mut j, now) = (Jobs::default(), Instant::now());
    let ask = |rel: &str| {
        Msg::Recaps(recaps::Msg::Ask {
            rel: rel.into(),
            in_work: false,
            offline: false,
        })
    };
    j.update(ask("a.md"));
    j.update(Msg::Recaps(recaps::Msg::Next(now)));
    assert!(!j.free() && j.recaps().waits("a.md") && !j.recaps().waits("b.md"));
    j.update(ask("b.md"));
    let input = RecapInput {
        rel: "a.md".into(),
        ..Default::default()
    };
    assert!(
        j.update(Msg::Recaps(recaps::Msg::Read {
            auto: false,
            input: Some(input),
            free: false,
            now
        }))
        .is_empty()
    );
    assert!(j.free());
    let next = j.update(Msg::Recaps(recaps::Msg::Next(now)));
    assert!(
        matches!(&next[..], [Out::Recaps(recaps::Out::Read { candidates, auto: false })] if *candidates == [("a.md".to_string(), None)]),
        "it goes first"
    );
    j.update(Msg::Recaps(recaps::Msg::Read {
        auto: false,
        input: None,
        free: true,
        now,
    }));
    j.update(Msg::Recaps(recaps::Msg::Auto(vec![("c.md".into(), None)])));
    assert!(!j.free(), "the input of an automatic recap");
}

// COMP-5, NOTE-22, WORK-9: the jobs give the messages of the reviews and the metadata to them, and
// their outs back.
#[test]
fn the_jobs_route_the_reviews_and_the_metadata() {
    let mut j = Jobs::default();
    let review = j.update(Msg::Reviews(reviews::Msg::Ask("a.md".into())));
    assert!(
        matches!(&review[..], [Out::Reviews(reviews::Out::Asked)]),
        "{review:?}"
    );
    assert!(
        matches!(&j.update(Msg::Reviews(reviews::Msg::Next))[..], [Out::Reviews(reviews::Out::Start(rel))] if rel == "a.md")
    );
    assert!(matches!(
        &j.update(Msg::Meta(meta::Msg::Ask("b.md".into())))[..],
        [Out::Meta(meta::Out::Waits)]
    ));
    assert!(
        matches!(&j.update(Msg::Meta(meta::Msg::Next))[..], [Out::Meta(meta::Out::Ask(rel))] if rel == "b.md")
    );
}
