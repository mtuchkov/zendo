//! The delete of a folder in the library alone (COMP-4): the first question, the count, the
//! second question and its time, and the command.
use crate::core::docs::fake_disk;
use crate::core::docs::navigation::library::{FilePrompt, Library, Msg, Out};
use crate::core::shared::library_io::Cmd;
use crate::core::shared::{At, FileOp, FolderCount, Keep, Refusal};
use crate::keys::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, Keymap, QuestionAct};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use zendo_test_support::testing;

/// The wait of `y` in the second question: 2 s, the choice of the user (FILES-133).
const WAIT: Duration = Duration::from_secs(2);

const FULL: FolderCount = FolderCount {
    files: 3,
    folders: 1,
    hidden: 1,
    print: 7,
};

/// A library of the repository `/zendo-folder-<name>` with no documents.
fn library(name: &str) -> (PathBuf, Library) {
    let root = PathBuf::from(format!("/zendo-folder-{name}"));
    fake_disk::remove_dir_all(&root);
    fake_disk::create_dir_all(root.join("docs/inner")).unwrap();
    let f = Library::blank(root.clone(), root.join("docs"), at(testing::now()));
    (root, f)
}

fn at(instant: Instant) -> At {
    At {
        instant,
        local: testing::clock().1,
    }
}

/// The key `code` as it goes down, or with `kind`, at `when`, on the open question.
fn key_at(
    f: &mut Library,
    root: &Path,
    (code, kind): (KeyCode, KeyEventKind),
    when: Instant,
) -> Vec<Out> {
    let key = KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind);
    let act = Keymap::defaults().get::<QuestionAct>(&key);
    let msg = Msg::Prompt {
        key,
        act,
        root: root.to_path_buf(),
    };
    f.update(msg, at(when))
}

fn down(c: char) -> (KeyCode, KeyEventKind) {
    (KeyCode::Char(c), KeyEventKind::Press)
}

/// What the runtime finds of the trash in these tests: it cannot keep the folder, so that each
/// delete is for good, as before the trash (FILES-139).
const NOT_KEPT: Keep = Keep::OtherDisk;

/// The first question on the folder `docs` and its `y` at `t0`: the runtime looks whether the
/// trash keeps the folder, then counts it.
fn asked_and_counting(f: &mut Library, root: &Path, t0: Instant) -> Vec<Out> {
    let act = Msg::FileAct {
        rel: Some("docs".into()),
        what: 'D',
        works: false,
        at: String::new(),
    };
    let check = Cmd::CheckKeep {
        root: root.to_path_buf(),
        path: root.join("docs"),
    };
    assert_eq!(
        f.update(act, at(t0)),
        [Out::Do(check)],
        "the first question opens"
    );
    let asks = |keep| FilePrompt::DeleteFolder {
        rel: "docs".into(),
        keep,
    };
    assert_eq!(f.prompt(), Some(&asks(None)));
    let path = root.join("docs");
    let found = Msg::KeepChecked {
        path,
        keep: NOT_KEPT,
    };
    assert!(f.update(found, at(t0)).is_empty());
    assert_eq!(f.prompt(), Some(&asks(Some(NOT_KEPT))));
    key_at(f, root, down('y'), t0)
}

fn counted(
    f: &mut Library,
    root: &Path,
    count: Result<FolderCount, String>,
    when: Instant,
) -> Vec<Out> {
    let path = root.join("docs");
    let keep = NOT_KEPT;
    let ticket = f.count_ticket();
    let msg = Msg::FolderCounted {
        ticket,
        path,
        count,
        keep,
    };
    f.update(msg, at(when))
}

// COMP-4, FILES-127: `y` on the first question asks the runtime to count the folder, and the
// question waits for the count.
#[test]
fn the_first_yes_asks_the_runtime_to_count_the_folder() {
    let (root, mut f) = library("count");
    let out = asked_and_counting(&mut f, &root, testing::now());
    let count = Cmd::CountFolder {
        ticket: 1,
        root: root.clone(),
        path: root.join("docs"),
        text: true,
    };
    assert_eq!(out, [Out::Do(count)]);
    let waits = FilePrompt::DeleteAll {
        rel: "docs".into(),
        count: None,
        ready: None,
        keep: NOT_KEPT,
        changed: false,
    };
    assert_eq!(f.prompt(), Some(&waits));
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-126: an empty folder goes after its count, with no second question.
#[test]
fn an_empty_folder_goes_after_its_count() {
    let (root, mut f) = library("empty");
    let t0 = testing::now();
    asked_and_counting(&mut f, &root, t0);
    let out = counted(&mut f, &root, Ok(FolderCount::default()), t0);
    let path = root.join("docs");
    let trash = None;
    assert_eq!(out, [Out::File(FileOp::DeleteFolder { path, trash })]);
    assert_eq!(f.prompt(), None);
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-127, FILES-133: the second question shows the count; `y` counts only from
// `WAIT` on, and only as a key that goes down. An early `y`, or the repeat of a held key,
// starts the wait again.
#[test]
fn the_second_question_takes_y_only_after_its_time() {
    let (root, mut f) = library("ready");
    let t0 = testing::now();
    asked_and_counting(&mut f, &root, t0);
    assert!(counted(&mut f, &root, Ok(FULL), t0).is_empty());
    let asks = |ready| FilePrompt::DeleteAll {
        rel: "docs".into(),
        count: Some(FULL),
        ready: Some(ready),
        keep: NOT_KEPT,
        changed: false,
    };
    assert_eq!(f.prompt(), Some(&asks(t0 + WAIT)));
    let early = t0 + WAIT - Duration::from_millis(1);
    assert!(
        key_at(&mut f, &root, down('y'), early).is_empty(),
        "a y before the time"
    );
    assert_eq!(
        f.prompt(),
        Some(&asks(early + WAIT)),
        "the wait starts again"
    );
    let late = early + WAIT;
    let held = (KeyCode::Char('y'), KeyEventKind::Repeat);
    assert!(key_at(&mut f, &root, held, late).is_empty(), "a held y");
    assert_eq!(
        f.prompt(),
        Some(&asks(late + WAIT)),
        "the wait starts again"
    );
    let out = key_at(&mut f, &root, down('y'), late + WAIT);
    let path = root.join("docs");
    assert_eq!(
        out,
        [Out::File(FileOp::DeleteAll {
            path,
            count: FULL,
            trash: None,
            unsaved: Vec::new(),
        })]
    );
    assert_eq!(f.prompt(), None);
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-133: a held `y` that the terminal sends as presses every 30 ms never answers; a
// `y` after a pause of `WAIT` does.
#[test]
fn a_held_yes_never_answers() {
    let (root, mut f) = library("held");
    let t0 = testing::now();
    asked_and_counting(&mut f, &root, t0);
    counted(&mut f, &root, Ok(FULL), t0);
    let presses = (0..100).map(|n| t0 + Duration::from_millis(30 * n));
    let last = presses
        .inspect(|at| {
            assert!(
                key_at(&mut f, &root, down('y'), *at).is_empty(),
                "a held y at {at:?}"
            );
        })
        .last()
        .unwrap();
    assert!(
        matches!(f.prompt(), Some(FilePrompt::DeleteAll { .. })),
        "the question stays"
    );
    let out = key_at(&mut f, &root, down('y'), last + WAIT);
    let path = root.join("docs");
    assert_eq!(
        out,
        [Out::File(FileOp::DeleteAll {
            path,
            count: FULL,
            trash: None,
            unsaved: Vec::new(),
        })]
    );
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-133: the first repeat of the `y` that answered the first question, sent as a press
// after a repeat delay of 1 s (the longest of Windows), does not answer the second question.
#[test]
fn a_long_repeat_delay_does_not_answer() {
    let (root, mut f) = library("delay");
    let t0 = testing::now();
    asked_and_counting(&mut f, &root, t0);
    counted(&mut f, &root, Ok(FULL), t0 + Duration::from_millis(5));
    let repeat = t0 + Duration::from_secs(1);
    assert!(
        key_at(&mut f, &root, down('y'), repeat).is_empty(),
        "the first repeat of the held y"
    );
    assert!(
        matches!(f.prompt(), Some(FilePrompt::DeleteAll { ready: Some(r), .. }) if *r == repeat + WAIT),
        "the wait starts again: {:?}",
        f.prompt()
    );
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-133: a `y` that comes before the second question shows is dropped, not kept for
// later: a double `y` does not delete a full folder.
#[test]
fn a_yes_before_the_second_question_is_dropped() {
    let (root, mut f) = library("double");
    let t0 = testing::now();
    asked_and_counting(&mut f, &root, t0);
    assert!(key_at(&mut f, &root, down('y'), t0).is_empty());
    assert!(matches!(
        f.prompt(),
        Some(FilePrompt::DeleteAll { count: None, .. })
    ));
    let shown = t0 + Duration::from_millis(5);
    assert!(counted(&mut f, &root, Ok(FULL), shown).is_empty());
    assert!(
        matches!(f.prompt(), Some(FilePrompt::DeleteAll { count: Some(_), ready: Some(r), .. }) if *r == shown + WAIT),
        "the second question asks, with its time from when it shows: {:?}",
        f.prompt()
    );
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-133: `n` and `esc` answer the second question at once, also before its time.
#[test]
fn no_answers_the_second_question_at_once() {
    let (root, mut f) = library("no");
    let t0 = testing::now();
    for key in [down('n'), (KeyCode::Esc, KeyEventKind::Press)] {
        asked_and_counting(&mut f, &root, t0);
        counted(&mut f, &root, Ok(FULL), t0);
        assert!(key_at(&mut f, &root, key, t0).is_empty());
        assert_eq!(f.prompt(), None, "{key:?} closes the question");
    }
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-130: a folder that changed after the count is counted again, and the question
// says why: a flash would hide behind the question.
#[test]
fn a_changed_folder_is_counted_again() {
    let (root, mut f) = library("changed");
    let path = root.join("docs");
    let op = FileOp::DeleteAll {
        path: path.clone(),
        count: FULL,
        trash: None,
        unsaved: Vec::new(),
    };
    let done = Msg::Done {
        op,
        result: Err(Refusal::Changed),
    };
    let out = f.update(done, at(testing::now()));
    let count = Out::Do(Cmd::CountFolder {
        ticket: 1,
        root: root.clone(),
        path,
        text: true,
    });
    assert_eq!(out, [count]);
    assert!(matches!(
        f.prompt(),
        Some(FilePrompt::DeleteAll {
            count: None,
            changed: true,
            ..
        })
    ));
    let t0 = testing::now();
    assert!(counted(&mut f, &root, Ok(FULL), t0).is_empty());
    assert!(
        matches!(
            f.prompt(),
            Some(FilePrompt::DeleteAll {
                count: Some(_),
                changed: true,
                ..
            })
        ),
        "the new count still says why: {:?}",
        f.prompt()
    );
    fake_disk::remove_dir_all(&root);
}

// COMP-4, TICKET-1, FILES-127: a count that no question waits for changes nothing; a count that
// failed closes the question with its reason.
#[test]
fn a_count_with_no_question_is_dropped() {
    let (root, mut f) = library("late");
    let t0 = testing::now();
    assert!(counted(&mut f, &root, Ok(FULL), t0).is_empty());
    assert_eq!(f.prompt(), None);
    asked_and_counting(&mut f, &root, t0);
    let out = counted(&mut f, &root, Err("no access".into()), t0);
    assert_eq!(out, [Out::Flash("delete failed: no access".into())]);
    assert_eq!(f.prompt(), None);
    fake_disk::remove_dir_all(&root);
}

// COMP-4, TICKET-1, COMP-6: the count of a question that closed does not answer a new question of
// the same folder: its error does not close the new question, and only the count that the new
// question waits for opens the second question.
#[test]
fn the_count_of_a_closed_question_does_not_answer_a_new_one() {
    let (root, mut f) = library("ticket");
    let t0 = testing::now();
    asked_and_counting(&mut f, &root, t0);
    let old = f.count_ticket();
    let esc = (KeyCode::Esc, KeyEventKind::Press);
    assert!(key_at(&mut f, &root, esc, t0).is_empty());
    asked_and_counting(&mut f, &root, t0);
    let late = Msg::FolderCounted {
        ticket: old,
        path: root.join("docs"),
        count: Err("no access".into()),
        keep: NOT_KEPT,
    };
    assert!(
        f.update(late, at(t0)).is_empty(),
        "the old error says nothing"
    );
    assert!(
        matches!(f.prompt(), Some(FilePrompt::DeleteAll { count: None, .. })),
        "the new question still waits: {:?}",
        f.prompt()
    );
    assert!(counted(&mut f, &root, Ok(FULL), t0).is_empty());
    assert!(matches!(
        f.prompt(),
        Some(FilePrompt::DeleteAll { count: Some(_), .. })
    ));
    fake_disk::remove_dir_all(&root);
}

/// The second question of the delete of `docs`, with its count, at `t0`.
fn second_question(name: &str, t0: Instant) -> (PathBuf, Library) {
    let (root, mut f) = library(name);
    asked_and_counting(&mut f, &root, t0);
    assert!(counted(&mut f, &root, Ok(FULL), t0).is_empty());
    (root, f)
}

// COMP-4, B4B-245, FILES-127, FILES-133: when the answered delete waits for a move, the question
// that opens again is the second question with its count, not the first one, and its `y` waits
// again.
#[test]
fn a_delete_that_waits_asks_the_second_question_again() {
    let t0 = testing::now();
    let (root, mut f) = second_question("again", t0);
    let out = key_at(&mut f, &root, down('y'), t0 + WAIT);
    assert!(
        matches!(out[..], [Out::File(FileOp::DeleteAll { .. })]),
        "{out:?}"
    );
    let again = Msg::AskAgain(root.join("docs/old"));
    assert!(f.update(again, at(t0 + WAIT)).is_empty());
    assert!(
        matches!(f.prompt(), Some(FilePrompt::DeleteAll { count: Some(c), .. }) if *c == FULL),
        "{:?}",
        f.prompt()
    );
    // FILES-133: the question that opens again waits 2 s again before a `y` counts.
    let out = key_at(&mut f, &root, down('y'), t0 + WAIT);
    assert!(out.is_empty(), "a y at once: {out:?}");
    assert!(
        matches!(f.prompt(), Some(FilePrompt::DeleteAll { .. })),
        "the question stays"
    );
    fake_disk::remove_dir_all(&root);
}

// COMP-4, TICKET-1, B4B-281: a move of the folder while its count runs counts it again under its
// new name; the count of the new name opens the second question.
#[test]
fn a_moved_folder_is_counted_again_under_its_new_name() {
    let (root, mut f) = library("moved");
    let t0 = testing::now();
    asked_and_counting(&mut f, &root, t0);
    let moved = Msg::PromptMoved {
        old: "docs".into(),
        new: "papers".into(),
    };
    let out = f.update(moved, at(t0));
    let count = Cmd::CountFolder {
        ticket: 2,
        root: root.clone(),
        path: root.join("papers"),
        text: true,
    };
    assert_eq!(out, [Out::Do(count)]);
    let msg = Msg::FolderCounted {
        ticket: f.count_ticket(),
        path: root.join("papers"),
        count: Ok(FULL),
        keep: NOT_KEPT,
    };
    assert!(f.update(msg, at(t0)).is_empty());
    assert!(matches!(
        f.prompt(),
        Some(FilePrompt::DeleteAll { count: Some(_), rel, .. }) if rel == Path::new("papers")
    ));
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-130: a late refusal of a changed folder keeps a question that opened while the
// delete ran, with its typed name, and says why nothing went.
#[test]
fn a_late_refusal_keeps_a_newer_question() {
    let (root, mut f) = library("newer");
    let t0 = testing::now();
    let rename = Msg::FileAct {
        rel: Some("docs/inner".into()),
        what: 'r',
        works: false,
        at: String::new(),
    };
    f.update(rename, at(t0));
    let asked = f.prompt().cloned();
    assert!(matches!(asked, Some(FilePrompt::Rename(..))), "{asked:?}");
    let done = Msg::Done {
        op: FileOp::DeleteAll {
            path: root.join("docs"),
            count: FULL,
            trash: None,
            unsaved: Vec::new(),
        },
        result: Err(Refusal::Changed),
    };
    let out = f.update(done, at(t0));
    assert_eq!(f.prompt().cloned(), asked, "the newer question stays");
    assert_eq!(
        out,
        [Out::Flash(
            "delete failed: docs/ changed since the question".into()
        )]
    );
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-133: a key that another overlay takes over the second question, such as a held
// `y` that closes the help, starts the wait of `y` again.
#[test]
fn a_key_of_another_overlay_starts_the_wait_again() {
    let t0 = testing::now();
    let (root, mut f) = second_question("covered", t0);
    let later = t0 + WAIT + WAIT;
    assert!(f.update(Msg::Covered, at(later)).is_empty());
    assert!(
        key_at(&mut f, &root, down('y'), later).is_empty(),
        "the next press of the held y"
    );
    assert!(
        matches!(f.prompt(), Some(FilePrompt::DeleteAll { .. })),
        "the question stays"
    );
    fake_disk::remove_dir_all(&root);
}
