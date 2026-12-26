use super::{Asked, Msg, Names, Out, STEP_TIME, due, pick};
use std::time::Duration;
use zendo_test_support::testing;

fn taken(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

// NAMES-1, NAMES-2: the first free word of one to 12 letters, in lower case.
#[test]
fn pick_takes_the_first_free_word() {
    assert_eq!(
        pick("Parser, lexer, tokens", &[]).as_deref(),
        Some("parser")
    );
    assert_eq!(
        pick("parser lexer tokens", &taken(&["parser"])).as_deref(),
        Some("lexer")
    );
    assert_eq!(
        pick("Here are the names:\nhooks, x, layout", &[]).as_deref(),
        Some("hooks"),
        "the last line"
    );
    assert_eq!(
        pick("averyveryverylongword short", &[]).as_deref(),
        Some("short")
    );
    assert_eq!(pick("mock", &taken(&["mock"])), None, "no free word");
    assert_eq!(pick("", &[]), None);
}

// NAMES-1, NAMES-10: the first question comes at once; the next one after 200 more characters or
// 30 s more of a running turn with something new.
#[test]
fn due_after_200_characters_or_30_seconds() {
    let t0 = testing::now();
    let s = |n| Duration::from_secs(n);
    assert!(due(10, None, None, t0), "first question");
    let last = Asked { size: 100, at: t0 };
    assert!(
        !due(299, None, Some(&last), t0 + s(99)),
        "199 more characters, no turn"
    );
    assert!(due(300, None, Some(&last), t0), "200 more characters");
    assert!(
        !due(101, Some(t0), Some(&last), t0 + s(29)),
        "29 s of the turn"
    );
    assert!(
        due(101, Some(t0), Some(&last), t0 + s(30)),
        "30 s of the turn"
    );
    assert!(!due(100, Some(t0), Some(&last), t0 + s(60)), "nothing new");
    assert!(
        !due(101, Some(t0 + s(20)), Some(&last), t0 + s(40)),
        "the turn runs 20 s only"
    );
}

// COMP-4, NAMES-10: the component alone asks once for a conversation, and again only when it is
// due; the time of the next question follows the last one.
#[test]
fn the_names_ask_when_a_question_is_due() {
    let (t0, mut names) = (testing::now(), Names::default());
    let check = |size, now| Msg::Check {
        n: 1,
        id: "s".into(),
        size,
        busy: Some(t0),
        now,
    };
    assert_eq!(names.next_at("s", t0), None, "no question yet");
    assert_eq!(
        names.update(check(50, t0)),
        [Out::Ask {
            n: 1,
            id: "s".into()
        }]
    );
    assert_eq!(
        names.asked_size("s"),
        Some(50),
        "the size of the conversation at the question is kept; `next_at` tells its time"
    );
    assert_eq!(names.next_at("s", t0), Some(t0 + STEP_TIME));
    assert_eq!(
        names.update(check(60, t0 + Duration::from_secs(10))),
        [],
        "not due yet"
    );
    assert_eq!(
        names.update(check(60, t0 + STEP_TIME)),
        [Out::Ask {
            n: 1,
            id: "s".into()
        }],
        "the turn ran 30 s"
    );
}

// COMP-4, NAMES-2, NAMES-17: an answer names the session with its first free word, and only while
// the session is still open for a name.
#[test]
fn an_answer_names_the_session_while_it_is_open() {
    let mut names = Names::default();
    let answer = |open| Msg::Answer {
        id: "s".into(),
        open,
        taken: taken(&["parser"]),
        answer: "parser lexer".into(),
    };
    assert_eq!(
        names.update(answer(true)),
        [Out::Named {
            id: "s".into(),
            name: "lexer".into()
        }]
    );
    assert_eq!(
        names.update(answer(false)),
        [],
        "the session changed or has a name"
    );
}
