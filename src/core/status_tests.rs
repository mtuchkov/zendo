//! The status bar alone (COMP-4).
use super::{Duration, FLASH, Instant, Msg, Shown, Status};
use std::path::PathBuf;

/// The message that shows.
fn said(s: &Status) -> Option<String> {
    s.view().said
}

// COMP-4, ENV-7: messages that come together show one after another, each for its time.
#[test]
fn the_status_runs_alone() {
    let (mut s, at) = (Status::default(), Instant::now());
    s.update(Msg::SayEach(vec!["one".into(), "two".into()]), at);
    assert_eq!(said(&s).as_deref(), Some("one"));
    s.update(Msg::Tick, at + FLASH / 2);
    assert_eq!(said(&s).as_deref(), Some("one"), "its time is not over");
    let later = at + FLASH + Duration::from_millis(1);
    s.update(Msg::Tick, later);
    assert_eq!(said(&s).as_deref(), Some("two"));
    assert_eq!(s.ends_at(), Some(later + FLASH));
    s.update(Msg::Tick, later + FLASH + Duration::from_millis(1));
    assert_eq!(said(&s), None);
}

// COMP-4, ENV-7, A6W-120: words that are no longer true go only when they show, and the next
// message that waits shows in their place.
#[test]
fn words_that_are_no_longer_true_go() {
    let (mut s, at) = (Status::default(), Instant::now());
    s.update(Msg::SayEach(vec!["one".into(), "two".into()]), at);
    s.update(Msg::Unsay("two".into()), at);
    assert_eq!(said(&s).as_deref(), Some("one"), "another message shows");
    s.update(Msg::Unsay("one".into()), at + FLASH / 2);
    assert_eq!(s.flash, Some(("two".into(), at + FLASH / 2)));
    s.update(Msg::Unsay("two".into()), at + FLASH);
    assert_eq!(said(&s), None);
}

// MSG-3, COMP-4: the parent gives `update` the time that its own message brought, and the time
// of a message of the status bar counts from there.
#[test]
fn the_time_comes_from_the_parent() {
    let (mut s, at) = (Status::default(), Instant::now());
    let later = at + Duration::from_secs(10);
    s.update(Msg::Say("one".into()), later);
    assert_eq!(s.ends_at(), Some(later + FLASH));
    s.update(Msg::Tick, later + FLASH / 2);
    assert_eq!(
        said(&s).as_deref(),
        Some("one"),
        "its time counts from the message"
    );
}

// FAIL-1, COMMAND-2, COMMAND-5, COMP-4: a command that ended by a defect of zendo shows its
// failure, with the kind of the command and the error.
#[test]
fn a_command_that_failed_shows_its_failure() {
    let (mut s, at) = (Status::default(), Instant::now());
    let failed = Msg::CommandFailed {
        command: "Tips".into(),
        error: "a defect in zendo: no file".into(),
    };
    s.update(failed, at);
    let shown = "zendo: Tips failed: a defect in zendo: no file";
    assert_eq!(s.flash, Some((shown.to_string(), at)));
}

// FAIL-1, COMP-4: a watch of the folders of the documents that did not start shows its failure,
// and that the changes still show: the look of each second goes on.
#[test]
fn a_watch_that_did_not_start_shows_its_failure() {
    let (mut s, at) = (Status::default(), Instant::now());
    s.update(Msg::WatchFailed("docs".into()), at);
    let shown = "the watch of docs did not start: changes show within a second";
    assert_eq!(s.flash, Some((shown.to_string(), at)));
}

// FAIL-1, COMP-4: a watch of the folders of the tree that did not start shows its failure, and
// that the changes still show: the tree walks at its interval.
#[test]
fn a_watch_of_the_tree_that_did_not_start_shows_its_failure() {
    let (mut s, at) = (Status::default(), Instant::now());
    s.update(Msg::TreeWatchFailed("no room".into()), at);
    let shown = "the watch of the folders of the tree did not start (no room): changes show within 5 seconds";
    assert_eq!(s.flash, Some((shown.to_string(), at)));
}

// WRITE-7, COMP-4: words that come after the message that shows keep it in front of them, and
// show for a time of their own; with no message, they show alone after the mark.
#[test]
fn words_after_the_message_keep_it() {
    let (mut s, at) = (Status::default(), Instant::now());
    s.update(Msg::Append("zendo stays open".into()), at);
    assert_eq!(said(&s).as_deref(), Some(" · zendo stays open"));
    s.update(Msg::Say("the write failed".into()), at);
    let later = at + FLASH / 2;
    s.update(Msg::Append("zendo stays open".into()), later);
    let shown = "the write failed · zendo stays open";
    assert_eq!(s.flash, Some((shown.to_string(), later)));
}

// VIEW-1, COMP-4: the view gives the message that shows and changes nothing.
#[test]
fn the_view_gives_the_message_that_shows() {
    let (mut s, at) = (Status::default(), Instant::now());
    assert_eq!(s.view(), Shown::default());
    s.update(Msg::Say("one".into()), at);
    let before = s.clone();
    assert_eq!(
        s.view(),
        Shown {
            said: Some("one".into())
        }
    );
    assert_eq!(s, before, "the view changes nothing");
}

// COMMAND-8, FAIL-1, FAIL-6, #354: a failure of a command whose success tells nothing shows once
// in a run, with the dependency that it names: the log file, or the tools of the clipboard and
// the copy that went only to the terminal. A second failure of the same kind shows nothing new.
#[test]
fn a_failure_of_each_kind_shows_once() {
    let (mut s, at) = (Status::default(), Instant::now());
    let log = || Msg::LogFailed {
        file: PathBuf::from("/repo/.zendo/agent.log"),
        error: "Not a directory".into(),
    };
    s.update(log(), at);
    let text = "zendo cannot write its log /repo/.zendo/agent.log: Not a directory";
    assert_eq!(said(&s).as_deref(), Some(text));
    let copy = || Msg::CopyFailed {
        tools: vec!["pbcopy".into(), "xsel".into()],
    };
    s.update(copy(), at);
    let text = "the copy went only to the terminal: no clipboard tool took it (pbcopy, xsel)";
    assert_eq!(said(&s).as_deref(), Some(text));
    s.update(Msg::Say("one".into()), at);
    s.update(copy(), at);
    s.update(log(), at);
    assert_eq!(said(&s).as_deref(), Some("one"), "nothing new shows");
    assert!(s.later.is_empty(), "and nothing waits");
}
