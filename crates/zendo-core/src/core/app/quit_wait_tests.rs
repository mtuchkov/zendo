//! The quit that waits, through the root: the failures of the writes in order at the quit, which
//! the words after the exit name.
use crate::core::app::new::tests;
use crate::core::app::{App, FileOp, Msg, Own, Refusal, Setting, leaving_group, query, step};
use crate::core::screen::rekey::Msg as RekeyMsg;
use crate::core::times;
use std::path::PathBuf;

fn send(app: &mut App, msg: Msg) {
    drop(step::update(app, msg, times::now()));
}

/// The answers of four writes in order that failed: the config, the state of zendo, a delete of
/// a file and the keymap.
fn failures() -> Vec<Msg> {
    vec![
        Msg::ConfigSet {
            setting: Setting::TipsOff,
            failure: Some("the disk is full".into()),
        },
        Msg::Wrote {
            file: Own::State,
            failure: Some("read-only file system".into()),
        },
        Msg::FileDone {
            op: FileOp::Delete {
                path: PathBuf::from("/repo/old.md"),
            },
            result: Err(Refusal::Failed("the file is busy".into())),
        },
        Msg::Rekey(RekeyMsg::Written {
            word: "ask".into(),
            result: Err("no room".into()),
        }),
    ]
}

// WRITE-43, FAIL-6: a write in order that fails while the quit waits does not keep zendo open, and
// the screen is gone when zendo ends: the words after the exit name each such file and its error.
// A failure with no quit asked shows on the screen and is not named after the exit.
#[test]
fn a_failed_write_in_order_at_the_quit_is_named_after_the_exit() {
    let mut app = tests::app();
    failures().into_iter().for_each(|msg| send(&mut app, msg));
    assert_eq!(
        query::exit_words(&app),
        None,
        "no quit: the screen showed them"
    );
    send(&mut app, Msg::leaving(leaving_group::Msg::quit()));
    assert!(query::quit(&app), "the quit is asked");
    failures().into_iter().for_each(|msg| send(&mut app, msg));
    let words = query::exit_words(&app).unwrap_or_default();
    for part in [
        "the config (tips) is not saved: the disk is full",
        "the state of zendo is not saved: read-only file system",
        "/repo/old.md",
        "the file is busy",
        "the keymap (ask) is not saved: no room",
    ] {
        assert!(words.contains(part), "{part:?} in {words:?}");
    }
    assert!(query::quit(&app), "they do not keep zendo open");
}
