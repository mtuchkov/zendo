//! The quit as the docs group decides it (seam 7, WRITE-7).
use crate::core::docs::held_texts::in_no_file;
use crate::core::docs::storage::{self, writes};
use crate::core::docs::{Docs, Msg, Out};
use crate::core::times;
use std::path::PathBuf;

// WRITE-7, WRITE-3 (S76-12), seam 7: the quit writes each text whose write failed once more.
#[test]
fn a_quit_writes_each_failed_text_again() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    let write = Msg::Write {
        path: path.clone(),
        body: "mine\n".into(),
        new: false,
    };
    d.update(write, times::now());
    let failed = writes::News::Written {
        path: path.clone(),
        result: Err("no room".into()),
        request: 0,
    };
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(failed))),
        times::now(),
    );
    let ended = writes::News::Ended {
        path: path.clone(),
        done: 1,
    };
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(ended))),
        times::now(),
    );
    assert_eq!(d.writes_failed().len(), 1, "the write failed");
    let outs = d.update(Msg::Quit, times::now());
    let again = |o: &Out| matches!(o, Out::Write(_));
    assert_eq!(outs.iter().filter(|o| again(o)).count(), 1, "{outs:?}");
    assert!(!outs.iter().any(|o| matches!(o, Out::Stays)), "{outs:?}");
}

// WRITE-7, WRITE-34, FAIL-4 (S74-20, S74-6, B4B-94), seam 7: a text of zendo in no file keeps the
// quit open once, and the words name it; the second quit goes.
#[test]
fn a_text_in_no_file_keeps_the_quit_once() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    in_no_file(&mut d, &path);
    assert_eq!(d.quit_warning(), None, "no quit stayed yet");
    let outs = d.update(Msg::Quit, times::now());
    let words = d.quit_warning().expect("words");
    assert!(
        words.starts_with("a.md: the text of zendo is in no file"),
        "{words}"
    );
    assert!(
        matches!(&outs[..], [Out::Flash(w), Out::Stays] if *w == words),
        "{outs:?}"
    );
    let outs = d.update(Msg::Quit, times::now());
    assert!(outs.is_empty(), "the second quit goes: {outs:?}");
}
