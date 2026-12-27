use super::{Answer, Ask, GRACE, Instant, Msg, Out, Shown, WatchLimit, new_limit};
use crate::core::shared::watches::WatchStop;
use std::sync::OnceLock;
use zendo_test_support::testing;

/// The time of the messages of a test: the question opened at `T0`, and the answers come after
/// its grace.
fn t0() -> Instant {
    static T0: OnceLock<Instant> = OnceLock::new();
    *T0.get_or_init(testing::now)
}

/// The question hears at `T0` that the limit stopped the watch.
fn heard(q: &mut WatchLimit, folders: usize, limit: u64) -> Vec<Out> {
    q.update(
        Msg::Heard(WatchStop {
            folders,
            limit: Some(limit),
        }),
        t0(),
    )
}

/// An answer after the grace of the question.
fn answer(q: &mut WatchLimit, answer: Answer) -> Vec<Out> {
    q.update(Msg::Answer(answer), t0() + GRACE)
}

// FILES-105, FILES-110: the question names the folders, the limit and the new limit: the least power
// of two that is at least the limit plus twice the folders.
#[test]
fn the_question_names_the_limit_and_the_folders() {
    let mut q = WatchLimit::default();
    heard(&mut q, 10_474, 8_192);
    let ask = q.asking().unwrap().clone();
    assert_eq!(
        ask,
        Ask {
            folders: 10_474,
            limit: 8_192,
            new: 32_768,
            since: t0()
        }
    );
    assert_eq!(
        ask.text(),
        "The file tree watches 10,474 folders, and the limit of the watches of the computer is 8,192. Raise it to 32,768?"
    );
    assert_eq!(new_limit(65_536, 10), 131_072, "65,556 rounds up");
    assert_eq!(new_limit(0, 0), 1);
    assert_eq!(
        new_limit(u64::MAX - 1, 10),
        u64::MAX,
        "no overflow to a limit of 0"
    );
}

// FILES-106, FILES-107: an answer types its command in the F5 terminal, not run; the question
// closes.
#[test]
fn an_answer_types_the_command_in_f5() {
    let mut q = WatchLimit::default();
    heard(&mut q, 10, 100);
    assert_eq!(
        answer(&mut q, Answer::UntilRestart),
        [Out::Type(
            "sudo sysctl -w fs.inotify.max_user_watches=128".to_string()
        )]
    );
    assert!(q.asking().is_none());
    let mut q = WatchLimit::default();
    heard(&mut q, 10, 100);
    let permanent = "echo fs.inotify.max_user_watches=128 | sudo tee /etc/sysctl.d/90-zendo-inotify.conf && sudo sysctl -p /etc/sysctl.d/90-zendo-inotify.conf";
    assert_eq!(
        answer(&mut q, Answer::Permanent),
        [Out::Type(permanent.to_string())]
    );
}

// FILES-104, FILES-108: the question comes once in a run; not now asks no more, also when the limit
// stops the watch again.
#[test]
fn not_now_asks_no_more() {
    let mut q = WatchLimit::default();
    heard(&mut q, 10, 100);
    assert!(answer(&mut q, Answer::NotNow).is_empty());
    assert!(q.asking().is_none());
    heard(&mut q, 10, 100);
    assert!(q.asking().is_none(), "no second question");
    let mut q = WatchLimit::default();
    heard(&mut q, 10, 100);
    heard(&mut q, 20, 100);
    assert_eq!(
        q.asking().map(|a| a.folders),
        Some(10),
        "the open question stays"
    );
}

// FILES-104: where the system tells no limit, there is no question; the walk at the interval is
// told once (FAIL-1).
#[test]
fn no_limit_no_question() {
    let mut q = WatchLimit::default();
    let told = q.update(
        Msg::Heard(WatchStop {
            folders: 10,
            limit: None,
        }),
        t0(),
    );
    assert!(q.asking().is_none());
    assert!(
        matches!(told.as_slice(), [Out::Tell(text)] if text.contains("within 5 seconds")),
        "{told:?}"
    );
    assert!(
        q.update(
            Msg::Heard(WatchStop {
                folders: 10,
                limit: None
            }),
            t0()
        )
        .is_empty(),
        "once"
    );
}

// FILES-105: a key in the first second of the question answers nothing: it was typed for the text
// under the question.
#[test]
fn an_answer_in_the_first_second_counts_not() {
    let mut q = WatchLimit::default();
    heard(&mut q, 10, 100);
    assert!(
        q.update(Msg::Answer(Answer::NotNow), t0() + GRACE / 2)
            .is_empty()
    );
    assert!(q.asking().is_some(), "the question stays");
    assert!(!answer(&mut q, Answer::UntilRestart).is_empty());
}

// FILES-105, VIEW-1: the view gives the words of the open question, and nothing once it is
// answered.
#[test]
fn the_view_shows_the_words_of_the_open_question() {
    let mut q = WatchLimit::default();
    assert_eq!(q.view(), Shown { question: None });
    heard(&mut q, 10_474, 8_192);
    let words = "The file tree watches 10,474 folders, and the limit of the watches of the computer is 8,192. Raise it to 32,768?";
    assert_eq!(
        q.view(),
        Shown {
            question: Some(words.to_string())
        }
    );
    answer(&mut q, Answer::NotNow);
    assert_eq!(q.view(), Shown { question: None });
}
