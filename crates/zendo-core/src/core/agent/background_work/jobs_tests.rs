//! The jobs of the agent without an app (COMP-4, ADR 0008).
use super::{Cmd, Jobs, Msg, Out, RecapJob, meta, recaps, reviews};
use crate::core::shared::agent::JobsOut as Up;
use crate::core::shared::{RECAP_PREFIX, RecapInput};
use crate::core::times;

/// The ask of the user for the recap of `rel`.
fn ask(rel: &str) -> Msg {
    Msg::Recaps(recaps::Msg::Ask {
        rel: rel.into(),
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
    let (mut j, now) = (Jobs::default(), times::now());
    assert!(j.has_no_job());
    j.update(
        Msg::Start {
            key: "(recap) a.md".into(),
            job: Box::new(job("a.md")),
        },
        now,
    );
    assert!(!j.has_no_job());
    j.update(Msg::Text("re".into()), now);
    j.update(Msg::Text("cap".into()), now);
    j.update(Msg::Failed("late".into()), now);
    let out = j.update(Msg::Ended("(recap) a.md".into()), now);
    assert!(
        matches!(&out[..], [Out::Ended { key }, Out::Up(Up::RecapKeep { text, .. })] if key == "(recap) a.md" && text == "recap"),
        "{out:?}"
    );
    assert!(
        j.has_no_job() && j.update(Msg::Ended("k".into()), now).is_empty(),
        "once"
    );
    j.update(
        Msg::Start {
            key: "(recap) b.md".into(),
            job: Box::new(job("b.md")),
        },
        now,
    );
    j.update(Msg::Drop, now);
    assert!(j.has_no_job(), "the agent went down");
}

// WORK-2, WORK-9: while the runtime reads the input of a recap, no other job starts and the
// recap counts as waiting. A recap whose input came when the agent had no time goes first.
#[test]
fn the_input_of_a_recap_holds_the_work() {
    let (mut j, now) = (Jobs::default(), times::now());
    j.update(ask("a.md"), now);
    j.update(Msg::Recaps(recaps::Msg::Next), now);
    assert!(!j.has_no_job() && j.recaps.waits("a.md") && !j.recaps.waits("b.md"));
    j.update(ask("b.md"), now);
    let came = recaps::News::Input {
        auto: false,
        input: Some(Box::new(input("a.md"))),
    };
    let read = Msg::Recaps(recaps::Msg::Read {
        news: came,
        free: false,
    });
    assert!(j.update(read, now).is_empty());
    assert!(j.has_no_job());
    let next = j.update(Msg::Recaps(recaps::Msg::Next), now);
    assert!(
        matches!(&next[..], [Out::Do(Cmd::ReadRecap { candidates, auto: false })] if *candidates == [("a.md".to_string(), None)]),
        "it goes first"
    );
    let none = recaps::News::Input {
        auto: false,
        input: None,
    };
    let none = Msg::Recaps(recaps::Msg::Read {
        news: none,
        free: true,
    });
    j.update(none, now);
    let auto = vec![("c.md".into(), None)];
    j.update(Msg::Recaps(recaps::Msg::Auto(auto)), now);
    assert!(!j.has_no_job(), "the input of an automatic recap");
}

// WORK-2, WORK-9, COMP-6, ADR 0008: the jobs read the input of a recap with their own command, and
// the input that comes starts the recap only while the agent runs, has told its name and has no
// job; else the recap that the user asked for goes first again.
#[test]
fn the_input_of_a_recap_starts_it_while_the_agent_is_free() {
    let (mut j, now) = (Jobs::default(), times::now());
    let came = || {
        Msg::Read(recaps::News::Input {
            auto: false,
            input: Some(Box::new(input("a.md"))),
        })
    };
    let next = || Msg::Recaps(recaps::Msg::Next);
    j.update(ask("a.md"), now);
    let read = j.update(next(), now);
    assert!(
        matches!(&read[..], [Out::Do(Cmd::ReadRecap { candidates, auto: false })] if *candidates == [("a.md".to_string(), None)]),
        "{read:?}"
    );
    assert!(j.update(came(), now).is_empty(), "the agent is not up");
    assert!(
        j.has_no_job() && j.recaps.waits("a.md"),
        "it goes first again"
    );
    j.update(Msg::AgentUp(true), now);
    j.update(
        Msg::Start {
            key: "(recap) b.md".into(),
            job: Box::new(job("b.md")),
        },
        now,
    );
    j.update(next(), now);
    assert!(j.update(came(), now).is_empty(), "the agent has a job");
    j.update(Msg::Drop, now);
    j.update(next(), now);
    let start = j.update(came(), now);
    assert!(
        matches!(&start[..], [Out::Up(Up::RecapStart { input, auto: false })] if input.rel == "a.md"),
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
    assert!(j.recaps.waits("c.md"));
}

// COMP-3, COMP-5, NOTE-22, WORK-9, WORK-13 (#316): the jobs give the messages of the reviews and
// the metadata to them, and lift their outs into outs of their own, so the root names no child of
// the jobs.
#[test]
fn the_jobs_route_the_reviews_and_the_metadata() {
    let (mut j, now) = (Jobs::default(), times::now());
    let review = j.update(Msg::Reviews(reviews::Msg::Ask("a.md".into())), now);
    assert!(matches!(&review[..], [Out::Up(Up::Waits)]), "{review:?}");
    assert!(
        matches!(&j.update(Msg::Reviews(reviews::Msg::Next), now)[..], [Out::Up(Up::ReviewStart(rel))] if rel == "a.md")
    );
    assert!(matches!(
        &j.update(Msg::Reviews(reviews::Msg::Key), now)[..],
        [Out::Up(Up::ReviewHint)]
    ));
    assert!(matches!(
        &j.update(Msg::Reviews(reviews::Msg::Key), now)[..],
        [Out::Up(Up::ReviewNow)]
    ));
    assert!(matches!(
        &j.update(Msg::Meta(meta::Msg::Ask("b.md".into())), now)[..],
        [Out::Up(Up::Waits)]
    ));
    assert!(
        matches!(&j.update(Msg::Meta(meta::Msg::Next), now)[..], [Out::Up(Up::MetaAsk(rel))] if rel == "b.md")
    );
    // The job of the file runs, and its answer waits for the text of the file now.
    let start = Msg::MetaStart {
        rel: "b.md".into(),
        text: Some("text\n".into()),
        note: true,
    };
    let asked = j.update(start, now);
    let [Out::Prompt { key, .. }] = &asked[..] else {
        panic!("{asked:?}")
    };
    j.update(Msg::Text("TITLE: Bee\n".into()), now);
    let ended = j.update(Msg::Ended(key.clone()), now);
    assert!(
        matches!(&ended[..], [Out::Ended { .. }, Out::Up(Up::MetaAnswered { rel })] if rel == "b.md"),
        "{ended:?}"
    );
    let done = meta::Msg::Now {
        rel: "b.md".into(),
        now: Some("text\n".into()),
    };
    let write = j.update(Msg::Meta(done), now);
    assert!(
        matches!(&write[..], [Out::Up(Up::MetaWrite { rel, what, .. })] if rel == "b.md" && !what.is_empty()),
        "{write:?}"
    );
}

/// A job in the throwaway session `key`, with the answer `answer`, that ended.
fn ended(j: &mut Jobs, job: RecapJob, key: &str, answer: &str) -> Vec<Out> {
    let now = times::now();
    j.update(
        Msg::Start {
            key: key.into(),
            job: Box::new(job),
        },
        now,
    );
    j.update(Msg::Text(answer.into()), now);
    let mut out = j.update(Msg::Ended(key.into()), now);
    let first = matches!(out.first(), Some(Out::Ended { key: k }) if k == key);
    assert!(
        first,
        "the jobs give the job back with its key first: {out:?}"
    );
    out.split_off(1)
}

// COMP-3, COMP-7, WORK-9, WORK-13 (#316): the jobs give the answer of a job that ended to the child
// that asked, a recap or a review, and tell the root only the answers that are for the root.
#[test]
fn a_job_that_ended_answers_the_child_that_asked() {
    let mut j = Jobs::default();
    let recap = RecapJob {
        hash: "h".into(),
        text: "t".into(),
        auto: true,
        ..job("a.md")
    };
    let out = ended(&mut j, recap, "k1", " - one\n");
    assert!(
        matches!(&out[..], [Out::Up(Up::RecapKeep { rel, text, of_hash, of_text, auto: true })] if rel == "a.md" && text == "- one" && of_hash == "h" && of_text == "t"),
        "{out:?}"
    );
    let review = RecapJob {
        review: true,
        ..job("b.md")
    };
    let out = ended(&mut j, review, "k2", "SUMMARY: s\nLINE 2: why");
    assert!(
        matches!(&out[..], [Out::Up(Up::Flash(text))] if text == "review ready: 1 confusing line"),
        "{out:?}"
    );
    let name = RecapJob {
        name: Some((2, "id".into())),
        ..job("")
    };
    let out = ended(&mut j, name, "k3", "Nora");
    assert!(
        matches!(&out[..], [Out::Up(Up::NameAnswered { n: 2, id, answer })] if id == "id" && answer == "Nora"),
        "{out:?}"
    );
    assert!(j.has_no_job(), "no job is left");
}

// WORK-9, ADR 0008, COMP-4 (#316): the jobs alone know when the agent can take a job: it is up, it
// has no job, and no input of a recap is read.
#[test]
fn the_jobs_know_when_the_agent_can_take_a_job() {
    let (mut j, now) = (Jobs::default(), times::now());
    assert!(!j.takes_job(), "the agent is not up");
    j.update(Msg::AgentUp(true), now);
    assert!(j.takes_job());
    j.update(
        Msg::Start {
            key: "(recap) a.md".into(),
            job: Box::new(job("a.md")),
        },
        now,
    );
    assert!(!j.takes_job(), "a job runs");
    j.update(Msg::Drop, now);
    assert!(j.takes_job());
    j.update(ask("a.md"), now);
    j.update(Msg::Recaps(recaps::Msg::Next), now);
    assert!(!j.takes_job(), "the input of a recap is read");
    j.update(Msg::AgentUp(false), now);
    j.update(Msg::Drop, now);
    assert!(!j.takes_job(), "the agent went down");
}

// COMP-4, ADR 0008 (#316): the jobs give back the job only when the turn that ended is of its
// throwaway session: no job held gives nothing, and the end of an old session while another job
// of the same file runs gives nothing and keeps the job.
#[test]
fn only_the_end_of_the_session_of_the_job_gives_it_back() {
    let (mut j, now) = (Jobs::default(), times::now());
    assert!(
        j.update(Msg::Ended("(recap) a.md".into()), now).is_empty(),
        "no job held"
    );
    let review = RecapJob {
        review: true,
        ..job("a.md")
    };
    j.update(
        Msg::Start {
            key: "(recap) review a.md".into(),
            job: Box::new(review),
        },
        now,
    );
    j.update(
        Msg::Start {
            key: "(recap) a.md".into(),
            job: Box::new(job("a.md")),
        },
        now,
    );
    let old = j.update(Msg::Ended("(recap) review a.md".into()), now);
    assert!(old.is_empty(), "{old:?}");
    assert!(!j.has_no_job(), "the new job of the file goes on");
    let out = j.update(Msg::Ended("(recap) a.md".into()), now);
    assert!(
        matches!(&out[0], Out::Ended { key } if key == "(recap) a.md"),
        "{out:?}"
    );
    assert!(j.has_no_job());
}

// WORK-9, WORK-20, COMP-4: the jobs tell whether they write the recap of a file, which its head
// shows: none with no job, nor during another job of the file (a review), which writes no recap;
// the file of a recap job while it runs, and none after it went.
#[test]
fn the_jobs_tell_whether_they_write_the_recap_of_a_file() {
    let (mut j, now) = (Jobs::default(), times::now());
    assert_eq!(j.view().recap, None, "no job");
    let review = RecapJob {
        review: true,
        ..job("a.md")
    };
    j.update(
        Msg::Start {
            key: "(recap) review a.md".into(),
            job: Box::new(review),
        },
        now,
    );
    assert_eq!(j.view().recap, None, "a review writes no recap");
    j.update(Msg::Drop, now);
    j.update(
        Msg::Start {
            key: "(recap) a.md".into(),
            job: Box::new(job("a.md")),
        },
        now,
    );
    assert_eq!(j.view().recap, Some("a.md"));
    j.update(Msg::Drop, now);
    assert_eq!(j.view().recap, None, "the job went");
}

// WORK-9, COMP-4 (#316): the jobs tell the recaps which file their recap job is of, so an ask for
// the recap of that file hears that it is on its way, with no fact from the root.
#[test]
fn an_ask_for_the_recap_of_the_file_of_the_job_is_on_its_way() {
    let (mut j, now) = (Jobs::default(), times::now());
    j.update(
        Msg::Start {
            key: "(recap) a.md".into(),
            job: Box::new(job("a.md")),
        },
        now,
    );
    let out = j.update(ask("a.md"), now);
    assert!(
        matches!(&out[..], [Out::Up(Up::RecapFlash(text))] if text == "the recap is on its way"),
        "{out:?}"
    );
    assert!(!j.recaps.waits("a.md"));
    assert!(matches!(
        &j.update(ask("b.md"), now)[..],
        [Out::Up(Up::RecapAsked)]
    ));
}

// WORK-9, COMP-4: an ask for the recap of a file while another job of that file runs (a review, a
// title and front matter) is kept, and the recap starts when the agent is free: that job ends in
// no recap.
#[test]
fn an_ask_for_the_recap_during_another_job_of_the_file_is_kept() {
    let (mut j, now) = (Jobs::default(), times::now());
    j.update(Msg::AgentUp(true), now);
    let review = RecapJob {
        review: true,
        ..job("a.md")
    };
    j.update(
        Msg::Start {
            key: "(recap) review a.md".into(),
            job: Box::new(review),
        },
        now,
    );
    let out = j.update(ask("a.md"), now);
    assert!(matches!(&out[..], [Out::Up(Up::RecapAsked)]), "{out:?}");
    assert!(j.recaps.waits("a.md"));
    let again = j.update(ask("a.md"), now);
    assert!(
        matches!(&again[..], [Out::Up(Up::RecapFlash(text))] if text == "the recap is on its way"),
        "a second ask does not queue twice: {again:?}"
    );
    j.update(Msg::Drop, now);
    let next = j.update(Msg::Recaps(recaps::Msg::Next), now);
    assert!(
        matches!(
            &next[..],
            [Out::Do(Cmd::ReadRecap { candidates, auto: false })]
                if candidates[..] == [("a.md".to_string(), None)]
        ),
        "{next:?}"
    );
    let more = j.update(Msg::Recaps(recaps::Msg::Next), now);
    assert!(
        !more
            .iter()
            .any(|o| matches!(o, Out::Do(Cmd::ReadRecap { auto: false, .. }))),
        "one recap of the file on request: {more:?}"
    );
}

// WORK-13, COMP-4, seam 3: the text of a file for its review starts the job of the review in a
// throwaway session, and the jobs give its prompt, with the file in numbered lines; the answer
// ends the review.
#[test]
fn the_text_of_a_file_starts_its_review_with_the_prompt() {
    let (mut j, now) = (Jobs::default(), times::now());
    let review = Msg::Review {
        rel: "a.md".into(),
        text: "# A\nsoon\n".into(),
    };
    let out = j.update(review, now);
    let [Out::Prompt { key, text }] = &out[..] else {
        panic!("{out:?}");
    };
    assert_eq!(key, &format!("{RECAP_PREFIX}review a.md"));
    assert!(text.starts_with(reviews::REVIEW_PROMPT), "{text}");
    assert!(
        text.ends_with("File: a.md\n--- the file, with line numbers ---\n   1| # A\n   2| soon\n")
    );
    assert!(!j.has_no_job(), "the review is the job");
    j.update(Msg::Text("SUMMARY: s\nLINE 2: why".into()), now);
    let out = j.update(Msg::Ended(key.clone()), now);
    assert!(
        matches!(&out[..], [Out::Ended { .. }, Out::Up(Up::Flash(t))] if t == "review ready: 1 confusing line"),
        "{out:?}"
    );
}

// NOTE-22, NOTE-23, COMP-3, COMP-5 (step S6): a file waits for the agent only when it lacks a title
// or front matter; the jobs decide what it lacks from its text, ask the agent with the prompt of the
// metadata and the day of the message, and write the answer into the text that the file has when
// the answer comes; the root gives the facts of the documents and decides nothing.
#[test]
fn the_jobs_ask_for_what_a_file_lacks_and_answer_with_its_text_now() {
    let (mut j, now) = (Jobs::default(), times::now());
    let want = |lacks| {
        Msg::Meta(meta::Msg::Want {
            rel: "a.md".into(),
            lacks,
        })
    };
    assert!(j.update(want(false), now).is_empty(), "it lacks nothing");
    assert!(matches!(
        &j.update(want(true), now)[..],
        [Out::Up(Up::Waits)]
    ));
    let start = |rel: &str, text: Option<&str>| Msg::MetaStart {
        rel: rel.into(),
        text: text.map(str::to_string),
        note: false,
    };
    let asked = j.update(start("a.md", Some("Text\n")), now);
    let [Out::Prompt { key, text }] = &asked[..] else {
        panic!("{asked:?}")
    };
    assert_eq!(key, &format!("{RECAP_PREFIX}meta a.md"));
    let today = now.local.format("%Y-%m-%d").to_string();
    assert!(
        text.contains("TITLE: <the title>")
            && text.contains("FRONT MATTER:")
            && text.contains(&today)
            && text.contains("Text\n"),
        "{text}"
    );
    j.update(Msg::Text("TITLE: Limits\n".into()), now);
    let ended = j.update(Msg::Ended(key.clone()), now);
    assert!(
        matches!(&ended[..], [Out::Ended { .. }, Out::Up(Up::MetaAnswered { rel })] if rel == "a.md"),
        "{ended:?}"
    );
    let now_text = meta::Msg::Now {
        rel: "a.md".into(),
        now: Some("Text again\n".into()),
    };
    let write = j.update(Msg::Meta(now_text), now);
    assert!(
        matches!(&write[..], [Out::Up(Up::MetaWrite { rel, text, .. })] if rel == "a.md" && text == "# Limits\n\nText again\n"),
        "{write:?}"
    );
    assert!(j.update(start("b.md", None), now).is_empty(), "no text");
    assert!(
        j.update(start("b.md", Some("---\nx: y\n---\n# B\n")), now)
            .is_empty()
            && j.has_no_job(),
        "it lacks nothing"
    );
}

// WORK-9, WORK-13, VIEW-1: the view of the jobs gives what the screen draws of them: the file whose
// recap the agent writes, the file that the agent reads for its review, while the job runs or the
// review waits, and the review that shows.
#[test]
fn the_view_gives_the_recap_and_the_review_of_the_jobs() {
    let (mut j, now) = (Jobs::default(), times::now());
    let view = j.view();
    assert_eq!((view.recap, view.review), (None, None), "no job");
    j.update(
        Msg::Start {
            key: "(recap) review a.md".into(),
            job: Box::new(RecapJob::review("a.md".into(), "text".into())),
        },
        now,
    );
    let view = j.view();
    assert_eq!((view.recap, view.review), (None, Some("a.md")), "a review");
    assert_eq!(view.reviews.shown, None, "no answer yet");
    j.update(Msg::Drop, now);
    j.update(
        Msg::Start {
            key: "(recap) b.md".into(),
            job: Box::new(job("b.md")),
        },
        now,
    );
    let view = j.view();
    assert_eq!((view.recap, view.review), (Some("b.md"), None), "a recap");
}
