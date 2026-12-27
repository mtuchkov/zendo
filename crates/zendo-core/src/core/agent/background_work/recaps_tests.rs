//! The recaps without an app (COMP-4).
use super::{AUTO_PER_HOUR, AUTO_REST, Cmd, Duration, IDLE, Msg, News, Out, RecapInput, Recaps};
use zendo_test_support::testing;

/// The input of a recap that the runtime read, or none.
fn news(auto: bool, input: Option<RecapInput>) -> News {
    News::Input {
        auto,
        input: input.map(Box::new),
    }
}

fn input(rel: &str) -> RecapInput {
    RecapInput {
        rel: rel.into(),
        text: "text".into(),
        ..RecapInput::default()
    }
}

// COMP-4, WORK-9: a recap on request waits once, also while it is the job of the agent, goes
// first, and its input starts it while the agent is free; else it goes back to the head of the
// queue.
#[test]
fn a_recap_on_request_waits_once_and_goes_first() {
    let (mut r, t0) = (Recaps::default(), testing::now());
    let ask = |rel: &str| Msg::Ask {
        rel: rel.into(),
        offline: false,
    };
    let read_a = |free| Msg::Read {
        news: news(false, Some(input("a.md"))),
        free,
    };
    assert_eq!(
        r.update(
            Msg::Ask {
                rel: "a.md".into(),
                offline: true
            },
            t0,
            None,
        ),
        [Out::Flash(
            "offline: start zendo without --offline to use {agent}".into()
        )]
    );
    assert_eq!(r.update(ask("a.md"), t0, None), [Out::Asked]);
    assert_eq!(
        r.update(ask("a.md"), t0, None),
        [Out::Flash("the recap is on its way".into())]
    );
    assert_eq!(
        r.update(ask("b.md"), t0, Some("b.md")),
        [Out::Flash("the recap is on its way".into())],
        "the job of the agent"
    );
    assert!(!r.waits("b.md"));
    assert_eq!(
        r.update(Msg::Next, t0, None),
        [Out::Do(Cmd::Input {
            candidates: vec![("a.md".into(), None)],
            auto: false
        })]
    );
    assert!(r.reads() && r.waits("a.md"));
    assert_eq!(r.update(read_a(false), t0, None), []);
    assert!(
        !r.reads() && r.waits("a.md"),
        "the agent had no time: it waits again"
    );
    r.update(Msg::Next, t0, None);
    assert_eq!(
        r.update(read_a(true), t0, None),
        [Out::Start {
            input: input("a.md"),
            auto: false
        }]
    );
}

// COMP-4, ADR 0008, WORK-2, WORK-10: an automatic recap waits until the user is idle, rests after
// "no file", and starts at most `AUTO_PER_HOUR` times an hour.
#[test]
fn automatic_recaps_wait_for_an_idle_user_and_the_hour() {
    let (mut r, t0) = (Recaps::default(), testing::now());
    r.update(Msg::Input, t0, None);
    assert_eq!(r.update(Msg::Next, t0, None), [], "the user is active");
    assert_eq!(r.auto_at(t0), Some(t0 + IDLE));
    let later = t0 + IDLE;
    assert_eq!(r.update(Msg::Next, later, None), [Out::Auto]);
    assert_eq!(r.update(Msg::Auto(vec![]), t0, None), [], "no file");
    assert_eq!(
        r.update(Msg::Auto(vec![("a.md".into(), None)]), t0, None),
        [Out::Do(Cmd::Input {
            candidates: vec![("a.md".into(), None)],
            auto: true
        })]
    );
    assert_eq!(
        r.update(
            Msg::Read {
                news: news(true, None),
                free: true,
            },
            later,
            None,
        ),
        [],
        "no file needs one"
    );
    assert_eq!(
        r.update(Msg::Next, later, None),
        [],
        "the rest after no file"
    );
    assert_eq!(
        r.update(Msg::Next, later + AUTO_REST, None),
        [Out::Auto],
        "the rest ends"
    );
    r.update(Msg::Stir, t0, None);
    for _ in 0..AUTO_PER_HOUR {
        r.update(Msg::Auto(vec![("a.md".into(), None)]), t0, None);
        r.update(
            Msg::Read {
                news: news(true, Some(input("a.md"))),
                free: true,
            },
            later,
            None,
        );
    }
    assert_eq!(r.update(Msg::Next, later, None), [], "the hour is full");
    assert_eq!(r.auto_at(later), Some(later + Duration::from_secs(3600)));
}

// COMP-4, WORK-2, WORK-9: the answer is the recap; an empty one tells the error of the turn.
#[test]
fn the_answer_is_the_recap() {
    let (mut r, t0) = (Recaps::default(), testing::now());
    let done = |answer: &str, failed: Option<&str>| Msg::Done {
        rel: "a.md".into(),
        answer: answer.into(),
        failed: failed.map(str::to_string),
        of_hash: "h".into(),
        of_text: "t".into(),
        auto: true,
    };
    assert_eq!(
        r.update(done(" - one\n", None), t0, None),
        [Out::Keep {
            rel: "a.md".into(),
            text: "- one".into(),
            of_hash: "h".into(),
            of_text: "t".into(),
            auto: true
        }]
    );
    assert_eq!(
        r.update(done("", Some("down\nmore")), t0, None),
        [Out::Flash("recap failed: down".into())]
    );
    assert_eq!(r.update(done("", None), t0, None), []);
}

// WORK-18, WORK-2, WORK-9: with the automatic recaps off, an idle user gets no recap and no time
// for one, and a recap on request still starts.
#[test]
fn auto_recaps_off_keep_the_recap_on_request() {
    let (mut r, t0) = (Recaps::default(), testing::now());
    assert_eq!(r.update(Msg::AutoOff, t0, None), []);
    assert_eq!(r.update(Msg::Next, t0 + IDLE, None), [], "idle, but off");
    assert_eq!(r.auto_at(t0), None);
    assert_eq!(
        r.update(
            Msg::Ask {
                rel: "a.md".into(),
                offline: false
            },
            t0,
            None,
        ),
        [Out::Asked]
    );
    assert_eq!(
        r.update(Msg::Next, t0, None),
        [Out::Do(Cmd::Input {
            candidates: vec![("a.md".into(), None)],
            auto: false
        })]
    );
    assert_eq!(
        r.update(
            Msg::Read {
                news: news(false, Some(input("a.md"))),
                free: true,
            },
            t0,
            None,
        ),
        [Out::Start {
            input: input("a.md"),
            auto: false
        }]
    );
}
