//! The settle of the agent group after a message, without the root (COMP-4): the light model, the
//! order of the jobs of the agent, and what waits while the agent is busy or down.
use super::super::{Agent, Msg, Out, Settle};
use crate::core::agent::connection::link;
use crate::core::agent::{
    News as AgentNews, connection, jobs, meta, names, recaps, reviews, titles, transcript,
};
use crate::core::shared::agent::api::Api;
use crate::core::shared::agent::session_key;
use crate::core::shared::{At, Item, Outgoing};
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

/// A light model of the machine answers.
fn light(g: &mut Agent) {
    let api = Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    g.update(Msg::from(AgentNews::light_checked(Some(api))), times::now());
}

/// The thread of agent session `n` has a question and an answer: its name is due (NAMES-1).
fn talked(g: &mut Agent, n: usize) {
    for item in [Item::User("why?".into()), Item::Agent("because".into())] {
        let key = session_key(n);
        g.update(Msg::Transcript(transcript::Msg::Item { key, item }), at());
    }
}

/// The thread of agent session `n` answers a question.
fn busy(g: &mut Agent, n: usize) {
    let send = transcript::Msg::Send {
        key: session_key(n),
        out: Outgoing {
            question: "q".into(),
            text: String::new(),
            attach: Vec::new(),
            reads: Vec::new(),
            sent: None,
            command: false,
            n: 1,
            fresh: false,
        },
        known: None,
    };
    g.update(Msg::Transcript(send), at());
}

fn at() -> At {
    times::now()
}

/// What the root knows: agent session 0 has no name and the Claude session `c`; the float, when
/// `float`, has three lines and no title.
fn settle(float: bool) -> Msg {
    let text = "One.\nTwo.\nThree.".to_string();
    Msg::Settle(Settle {
        float: float.then(|| (at().local, text)),
        unnamed: vec![(0, "c".into())],
        offline: false,
    })
}

fn asks_name(outs: &[Out]) -> bool {
    outs.iter()
        .any(|o| matches!(o, Out::Names(names::Out::Ask { n: 0, .. })))
}

fn asks_title(outs: &[Out]) -> bool {
    outs.iter()
        .any(|o| matches!(o, Out::Titles(titles::Out::AskFloat(_))))
}

fn starts_review(outs: &[Out]) -> bool {
    outs.iter()
        .any(|o| matches!(o, Out::Jobs(jobs::Out::ReviewStart(rel)) if rel == "a.md"))
}

fn reads_recap(outs: &[Out]) -> bool {
    outs.iter()
        .any(|o| matches!(o, Out::Jobs(jobs::Out::Do(_))))
}

/// The user asked for the recap and the review of `a.md`: both wait for the agent.
fn asked_jobs(g: &mut Agent) {
    let recap = recaps::Msg::Ask {
        rel: "a.md".into(),
        offline: false,
    };
    g.update(Msg::Jobs(jobs::Msg::Recaps(recap)), at());
    let review = reviews::Msg::Ask("a.md".into());
    g.update(Msg::Jobs(jobs::Msg::Reviews(review)), at());
}

// ADR 0010, NAMES-15, NAMES-1, COMP-3 (#314): a question through the light model waits neither for
// the agent nor for the recaps: with a light model, a due name is asked while the agent is down;
// with none, nothing is asked.
#[test]
fn the_light_model_asks_a_due_name_while_the_agent_is_down() {
    let mut g = Agent::default();
    talked(&mut g, 0);
    assert!(!asks_name(&g.update(settle(false), at())), "no way to ask");
    light(&mut g);
    assert!(asks_name(&g.update(settle(false), at())));
}

// WORK-2, WORK-9, NAMES-1, FLOAT-18, COMP-3 (#314): while the agent is free and idle, a review that
// waits goes before a due title, a due name and a recap.
#[test]
fn a_review_goes_before_a_title_a_name_and_a_recap() {
    let mut g = up();
    talked(&mut g, 0);
    asked_jobs(&mut g);
    let outs = g.update(settle(true), at());
    assert!(starts_review(&outs), "{outs:?}");
    assert!(!asks_title(&outs) && !asks_name(&outs) && !reads_recap(&outs));
}

// FLOAT-18, NAMES-1, WORK-9, COMP-3 (#314): with no review and no metadata waiting, a due title goes
// first, a due name next, and a recap only when neither is due.
#[test]
fn a_title_goes_before_a_name_and_a_name_before_a_recap() {
    let mut g = up();
    talked(&mut g, 0);
    let recap = recaps::Msg::Ask {
        rel: "a.md".into(),
        offline: false,
    };
    g.update(Msg::Jobs(jobs::Msg::Recaps(recap)), at());
    let first = g.update(settle(true), at());
    assert!(asks_title(&first) && !asks_name(&first) && !reads_recap(&first));
    let second = g.update(settle(false), at());
    assert!(asks_name(&second) && !reads_recap(&second), "{second:?}");
    let third = g.update(settle(false), at());
    assert!(!asks_name(&third) && reads_recap(&third), "{third:?}");
}

// WORK-2, NAMES-1, COMP-3 (#314): while the agent answers in a chat thread, a due name is asked, and
// no review and no recap starts.
#[test]
fn a_busy_agent_asks_a_name_but_starts_no_review_and_no_recap() {
    let mut g = up();
    talked(&mut g, 0);
    asked_jobs(&mut g);
    busy(&mut g, 1);
    let outs = g.update(settle(false), at());
    assert!(asks_name(&outs), "{outs:?}");
    assert!(!starts_review(&outs) && !reads_recap(&outs));
}

// WORK-9, ADR 0008, COMP-3 (#314): while the agent is down and no light model answers, the settle
// asks nothing and starts no job.
#[test]
fn a_down_agent_takes_no_job() {
    let mut g = Agent::default();
    talked(&mut g, 0);
    asked_jobs(&mut g);
    let outs = g.update(settle(true), at());
    assert!(
        !asks_title(&outs) && !asks_name(&outs) && !starts_review(&outs) && !reads_recap(&outs)
    );
}

// NOTE-22, WORK-9, COMP-3 (#314): a file that waits for its metadata takes the free agent before a
// due title; once it went, none waits.
#[test]
fn a_file_that_waits_for_its_metadata_goes_before_a_title() {
    let mut g = up();
    let ask = meta::Msg::Ask("a.md".into());
    g.update(Msg::Jobs(jobs::Msg::Meta(ask)), at());
    let asks_meta = |outs: &[Out]| {
        outs.iter()
            .any(|o| matches!(o, Out::Jobs(jobs::Out::MetaAsk(rel)) if rel == "a.md"))
    };
    let first = g.update(settle(true), at());
    assert!(asks_meta(&first) && !asks_title(&first), "{first:?}");
    let second = g.update(settle(true), at());
    assert!(!asks_meta(&second) && asks_title(&second), "{second:?}");
}

// NAMES-10, FLOAT-18, FLOAT-23, NOTE-22, WORK-9 (#314): a question for a name or a title that goes,
// a question of a float that is gone, a review that starts and a file that takes its question for
// its metadata count as asked, so a settle asks one at a time; a name that comes, a question that
// only waits, a hint or a flash does not.
#[test]
fn only_a_question_that_goes_counts_as_asked() {
    use super::{job_started, name_asked, title_asked};
    let ask = Out::Names(names::Out::Ask {
        n: 0,
        id: "s".into(),
    });
    let named = Out::Names(names::Out::Named {
        id: "s".into(),
        name: "parser".into(),
    });
    assert!(name_asked(&ask) && !name_asked(&named));
    assert!(title_asked(&Out::Titles(titles::Out::Gone)));
    assert!(!title_asked(&Out::Titles(titles::Out::Waits)));
    assert!(!title_asked(&Out::Titles(titles::Out::Flash("x".into()))));
    assert!(job_started(&Out::Jobs(jobs::Out::ReviewStart(
        "a.md".into()
    ))));
    assert!(job_started(&Out::Jobs(jobs::Out::MetaAsk("a.md".into()))));
    assert!(!job_started(&Out::Jobs(jobs::Out::ReviewHint)));
    assert!(!job_started(&Out::Jobs(jobs::Out::Flash("x".into()))));
}

// WORK-2, WORK-9, COMP-3 (#314): while the agent answers in a chat thread and no title or name is
// due, an asked recap waits for the idle agent; the same group with an idle agent starts it.
#[test]
fn a_recap_waits_while_the_agent_answers() {
    let asked = || {
        let mut g = up();
        let recap = recaps::Msg::Ask {
            rel: "a.md".into(),
            offline: false,
        };
        g.update(Msg::Jobs(jobs::Msg::Recaps(recap)), at());
        g
    };
    let nothing_due = || Msg::Settle(Settle::default());
    let mut idle = asked();
    assert!(
        reads_recap(&idle.update(nothing_due(), at())),
        "the agent is idle"
    );
    let mut answers = asked();
    busy(&mut answers, 1);
    assert!(
        !reads_recap(&answers.update(nothing_due(), at())),
        "the chat answers"
    );
}

// ADR 0010, FLOAT-18, NAMES-1, COMP-3 (#314): through the light model too, a due title goes before a
// due name, one question at a time: the name goes with the next settle.
#[test]
fn the_light_model_asks_a_title_before_a_name() {
    let mut g = Agent::default();
    light(&mut g);
    talked(&mut g, 0);
    let opened = at().local;
    let float = || {
        Msg::Settle(Settle {
            float: Some((opened, "One.\nTwo.\nThree.".into())),
            unnamed: vec![(0, "c".into())],
            offline: false,
        })
    };
    let first = g.update(float(), at());
    assert!(asks_title(&first) && !asks_name(&first), "{first:?}");
    let second = g.update(float(), at());
    assert!(!asks_title(&second) && asks_name(&second), "{second:?}");
}
