//! The ending alone (COMP-4).
use super::{Again, Answer, Chosen, Decided, Ending, Failed, Follow, Msg, Out, Shown};
use crate::core::times;
use std::path::PathBuf;
use std::time::{Duration, Instant};

// WRITE-7, COMP-3: the loop leaves at an error of its draw; the ending asks its parent to quit, and
// keeps no state of its own for it.
#[test]
fn a_way_out_asks_for_the_quit() {
    let mut ending = Ending::default();
    assert_eq!(ending.update(Msg::WayOut), [Out::Quit { again: false }]);
    assert_eq!(ending, Ending::default(), "a way out changes no state");
}

// WRITE-7, CORE-3: the writes of the exit ended; the ending asks its parent for the steps of the
// quit, and shows what they decided, which the loop reads.
#[test]
fn the_ending_keeps_what_the_steps_of_the_quit_decided() {
    let mut ending = Ending::default();
    assert_eq!(ending.view(), Shown { ends: false });
    assert_eq!(ending.update(Msg::Settle), [Out::Settle]);
    assert!(ending.update(Msg::Settled(Decided(true))).is_empty());
    assert_eq!(ending.view(), Shown { ends: true });
}

// WRITE-7, SESSIONS-6: a new settle forgets the answer of the one before it, so a quit that the
// steps keep open does not read an older end.
#[test]
fn a_new_settle_forgets_the_end_before_it() {
    let mut ending = Ending::default();
    ending.update(Msg::Settled(Decided(true)));
    assert_eq!(ending.update(Msg::Settle), [Out::Settle]);
    assert_eq!(ending.view(), Shown { ends: false });
    ending.update(Msg::Settled(Decided(false)));
    assert_eq!(ending.view(), Shown { ends: false });
}

// CORE-3, COMP-3 (decision D3 of #188): the runtime asks for a quit as the quit key does, also
// when a quit is asked already, and for the end of the actions at the end of a run; the ending
// asks its parent for both, and keeps no state of its own for them.
#[test]
fn a_quit_and_the_end_of_the_actions_go_to_the_parent() {
    let mut ending = Ending::default();
    assert_eq!(ending.update(Msg::Quit), [Out::Quit { again: true }]);
    assert_eq!(ending.update(Msg::EndActions), [Out::EndActions]);
    assert_eq!(ending, Ending::default(), "neither changes the state");
}

/// The facts of a step: a quit asked or not, and the files that it waits for.
fn follow(quit: bool, files: &[&str], now: Instant) -> Msg {
    Msg::Follow(Follow {
        quit,
        files: files.iter().map(PathBuf::from).collect(),
        unsaved: Vec::new(),
        writes_done: true,
        ordered: false,
        now,
    })
}

/// The write of `file` failed with `error`; `again` says how it goes again.
fn failed(file: &str, error: &str, again: Again) -> Msg {
    Msg::Failed(Failed {
        file: PathBuf::from(file),
        error: error.into(),
        again,
    })
}

/// The rows of the window at `now`.
fn rows(ending: &Ending, now: Instant) -> Vec<(String, String)> {
    ending
        .window(now)
        .map(|window| window.rows)
        .unwrap_or_default()
}

// WRITE-43, WRITE-7, COMP-4: a write that fails while the quit waits shows in the window with its
// error, and holds the quit also when no write runs any more.
#[test]
fn a_failed_write_shows_in_the_window_and_holds_the_quit() {
    let t0 = times::now().instant;
    let mut ending = Ending::default();
    ending.update(follow(true, &["/r/a.md"], t0));
    ending.update(failed("/r/a.md", "No space left on device", Again::Text));
    ending.update(follow(true, &[], t0));
    assert!(ending.holds(true), "the failed write holds the quit");
    assert_eq!(
        rows(&ending, t0),
        [("a.md".to_string(), "No space left on device".to_string())]
    );
}

// WRITE-42, COMP-4: a write with no answer for 10 s opens the window with its seconds; before, no
// window shows, and its answers do nothing.
#[test]
fn the_window_opens_after_10_s_with_no_answer() {
    let t0 = times::now().instant;
    let secs = |n: u64| t0 + Duration::from_secs(n);
    let mut ending = Ending::default();
    ending.update(follow(true, &["/r/big50.md"], t0));
    assert_eq!(ending.window(secs(9)), None, "no window before 10 s");
    assert!(
        ending
            .update(Msg::Chosen(Chosen(Answer::Back, secs(9))))
            .is_empty()
    );
    assert_eq!(
        rows(&ending, secs(12)),
        [("big50.md".to_string(), "no answer for 12 s".to_string())]
    );
}

// WRITE-44, WRITE-54, COMP-4: the forced close ends the wait at once, also for a failed write, and the
// words after the exit name the failed file once: an error that starts with the name of its file,
// as the runtime gives it, does not say the name again.
#[test]
fn a_forced_close_ends_the_wait() {
    let t0 = times::now().instant;
    let mut ending = Ending::default();
    ending.update(follow(true, &[], t0));
    ending.update(failed("/r/a.md", "a.md: read-only", Again::Text));
    assert!(
        ending
            .update(Msg::Chosen(Chosen(Answer::Force, t0)))
            .is_empty()
    );
    assert!(!ending.holds(false), "the quit waits no more");
    assert_eq!(ending.window(t0), None, "the window goes");
    assert_eq!(ending.failed_words(), ["/r/a.md is not saved: read-only"]);
}

// WRITE-45, WRITE-49, COMP-4: try again sends each failed write that the core can build again, and
// the wait for an answer starts again; a write that it cannot build stays in the window. Back ends
// the quit.
#[test]
fn try_again_sends_what_can_go_again_and_back_ends_the_quit() {
    let t0 = times::now().instant;
    let secs = |n: u64| t0 + Duration::from_secs(n);
    let mut ending = Ending::default();
    ending.update(follow(true, &["/r/b.md"], t0));
    ending.update(failed("/r/a.md", "busy", Again::Text));
    ending.update(failed("config (tips)", "full", Again::Cannot));
    assert_eq!(
        ending.update(Msg::Chosen(Chosen(Answer::Again, secs(11)))),
        [Out::Again(vec![Again::Text])]
    );
    assert_eq!(
        rows(&ending, secs(11)),
        [("config (tips)".to_string(), "full".to_string())],
        "the write that cannot go again stays; b.md waits 10 s again"
    );
    assert_eq!(
        ending.update(Msg::Chosen(Chosen(Answer::Back, secs(11)))),
        [Out::Back]
    );
}

// WRITE-51, WRITE-52, COMP-4: a quit that waits only for programs and works that stop after the
// notice, with no answer for 10 s, shows them as a row of the window, so that the user can force
// the close. Try again and back do not go: the services ended at the notice, so the window offers
// only the forced close, and the other answers do nothing.
#[test]
fn a_work_that_does_not_stop_shows_in_the_window_with_only_the_forced_close() {
    let t0 = times::now().instant;
    let secs = |n: u64| t0 + Duration::from_secs(n);
    let mut ending = Ending::default();
    ending.update(follow(true, &[], t0));
    ending.update(Msg::Settled(Decided(true)));
    ending.update(Msg::InOrder(false));
    assert_eq!(ending.update(follow(true, &[], t0)), [Out::Notice]);
    ending.update(Msg::Stopping(2));
    assert_eq!(ending.window(secs(9)), None, "no window before 10 s");
    ending.update(follow(true, &[], secs(600)));
    assert!(ending.holds(true), "the quit still holds");
    let window = ending.window(secs(600)).expect("a window after 10 s");
    assert_eq!(
        window.rows,
        [("2 programs".to_string(), "no answer for 600 s".to_string())]
    );
    assert_eq!(window.answers(), [Answer::Force]);
    for answer in [Answer::Again, Answer::Back] {
        assert!(
            ending
                .update(Msg::Chosen(Chosen(answer, secs(600))))
                .is_empty(),
            "{answer:?} does nothing"
        );
    }
    assert!(ending.window(secs(600)).is_some(), "the window stays");
    ending.update(Msg::Chosen(Chosen(Answer::Force, secs(600))));
    assert!(!ending.holds(true), "the forced close ends the wait");
}

// WRITE-52, COMP-4: once the core gave the notice of the quit, a write that fails
// after it shows in the window with only the forced close: the services ended, so back cannot
// return to a working zendo, and try again and back do nothing.
#[test]
fn after_the_notice_a_failed_write_offers_only_the_forced_close() {
    let t0 = times::now().instant;
    let mut ending = Ending::default();
    ending.update(follow(true, &[], t0));
    ending.update(Msg::Settled(Decided(true)));
    ending.update(Msg::InOrder(false));
    assert_eq!(ending.update(follow(true, &[], t0)), [Out::Notice]);
    ending.update(Msg::Stopping(0));
    ending.update(failed("/r/db.json", "read-only", Again::State));
    let window = ending.window(t0).expect("the window of the failed write");
    assert_eq!(window.answers(), [Answer::Force]);
    for answer in [Answer::Again, Answer::Back] {
        assert!(
            ending.update(Msg::Chosen(Chosen(answer, t0))).is_empty(),
            "{answer:?} does nothing"
        );
    }
    ending.update(Msg::Chosen(Chosen(Answer::Force, t0)));
    assert!(!ending.holds(true), "the forced close ends the wait");
}

// WRITE-43, WRITE-44, COMP-4: a text whose write failed, as the documents tell it at a step, is a
// row of the window of the ending, so each button that the window shows is one that the ending
// takes: the forced close ends the wait.
#[test]
fn a_text_not_saved_is_a_row_whose_buttons_the_ending_takes() {
    let t0 = times::now().instant;
    let mut ending = Ending::default();
    ending.update(Msg::Follow(Follow {
        quit: true,
        files: Vec::new(),
        unsaved: vec![PathBuf::from("/r/a.md")],
        writes_done: true,
        ordered: false,
        now: t0,
    }));
    assert!(ending.holds(true), "the text not saved holds the quit");
    assert_eq!(
        rows(&ending, t0),
        [("a.md".to_string(), "not saved".to_string())]
    );
    ending.update(Msg::Chosen(Chosen(Answer::Force, t0)));
    assert!(!ending.holds(true), "the forced close ends the wait");
}

// WRITE-46, WRITE-47, WRITE-50, CORE-3, COMP-4: the ending decides the notice of the quit once the
// steps decided it and no write waits, and the kill of what still stops 2 s after it, each once.
#[test]
fn the_ending_decides_the_notice_and_the_kill() {
    let t0 = times::now().instant;
    let secs = |n: u64| t0 + Duration::from_secs(n);
    let step = |quit, writes_done, now| {
        Msg::Follow(Follow {
            quit,
            files: Vec::new(),
            unsaved: Vec::new(),
            writes_done,
            ordered: false,
            now,
        })
    };
    let mut ending = Ending::default();
    assert!(
        ending.update(step(true, false, t0)).is_empty(),
        "the steps did not decide"
    );
    ending.update(Msg::Settled(Decided(true)));
    ending.update(Msg::InOrder(false));
    assert!(
        ending.update(step(true, false, t0)).is_empty(),
        "a write waits"
    );
    assert_eq!(ending.update(step(true, true, secs(1))), [Out::Notice]);
    assert!(
        ending.update(step(true, true, secs(2))).is_empty(),
        "the notice goes once"
    );
    assert_eq!(ending.update(step(true, true, secs(3))), [Out::Kill]);
    assert!(
        ending.update(step(true, true, secs(4))).is_empty(),
        "the kill goes once"
    );
}

// WRITE-46, CORE-3, COMP-4: the notice needs a fact of the changes in order that came after the
// steps of the quit: a fact from before them, which the steps can have made old with writes of
// their own, does not count.
#[test]
fn the_notice_waits_for_a_fact_after_the_steps_of_the_quit() {
    let t0 = times::now().instant;
    let mut ending = Ending::default();
    ending.update(follow(true, &[], t0));
    ending.update(Msg::InOrder(false));
    assert_eq!(ending.update(Msg::Settle), [Out::Settle]);
    ending.update(Msg::Settled(Decided(true)));
    assert!(
        ending.update(follow(true, &[], t0)).is_empty(),
        "the fact from before the steps is old"
    );
    ending.update(Msg::InOrder(false));
    assert_eq!(ending.update(follow(true, &[], t0)), [Out::Notice]);
}
