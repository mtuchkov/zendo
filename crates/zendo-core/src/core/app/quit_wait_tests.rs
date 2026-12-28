//! The quit that waits, through the root: the failures of the writes in order at the quit, which
//! the words after the exit name.
use crate::core::app::new::tests;
use crate::core::app::{App, Cmd, FileOp, Msg, Own, Refusal, Setting};
use crate::core::app::{leaving_group, query, quit_wait, step, testing};
use crate::core::docs;
use crate::core::screen::rekey::Msg as RekeyMsg;
use crate::core::shared::writes_io;
use crate::core::times;
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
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

/// The key `c` of the window of the quit.
fn key(c: char) -> Msg {
    Msg::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE))
}

// WRITE-43, WRITE-44, WRITE-45, WRITE-54, FAIL-6: a write in order that fails while the quit waits keeps
// zendo open with the window of the quit, a row for each file with its error; try again sends the
// state and the file operation again, and the config and the keymap, which the core cannot build
// again, stay; after a forced close the words after the exit name each file and its error. A
// failure with no quit asked shows on the screen only.
#[test]
fn a_failed_write_in_order_at_the_quit_opens_the_window() {
    let mut app = tests::app();
    failures().into_iter().for_each(|msg| send(&mut app, msg));
    assert_eq!(
        query::exit_words(&app),
        None,
        "no quit: the screen showed them"
    );
    send(&mut app, Msg::leaving(leaving_group::Msg::quit()));
    failures().into_iter().for_each(|msg| send(&mut app, msg));
    assert!(
        query::quit(&app) && query::exit_waits(&app),
        "zendo stays open"
    );
    let rows = quit_wait::window(&app).map(|w| w.rows).unwrap_or_default();
    let names: Vec<&str> = rows.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        ["config (tips)", "db.json", "old.md", "keymap (ask)"]
    );
    let again = step::update(&mut app, key('r'), times::now());
    assert!(
        again.iter().any(|cmd| matches!(
            cmd,
            Cmd::Write {
                file: Own::State,
                ..
            }
        )) && again
            .iter()
            .any(|cmd| matches!(cmd, Cmd::File(FileOp::Delete { .. }))),
        "the state and the delete go again: {again:?}"
    );
    let rows = quit_wait::window(&app).map(|w| w.rows).unwrap_or_default();
    assert_eq!(rows.len(), 2, "the config and the keymap stay: {rows:?}");
    send(&mut app, key('f'));
    assert!(!query::exit_waits(&app), "the forced close ends the wait");
    let words = query::exit_words(&app).unwrap_or_default();
    for part in [
        "config (tips) is not saved: the disk is full",
        "keymap (ask) is not saved: no room",
    ] {
        assert!(words.contains(part), "{part:?} in {words:?}");
    }
}

/// The writes of a document among `cmds`.
fn writes_of(cmds: &[Cmd]) -> usize {
    cmds.iter()
        .filter(|cmd| {
            matches!(
                cmd,
                Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { .. }))
            )
        })
        .count()
}

// WRITE-43, WRITE-45: the write of a note that fails while the quit waits opens the window; try
// again writes the text again, and the window goes while the write runs.
#[test]
fn try_again_writes_a_failed_note_again() {
    let mut app = tests::app();
    let path = PathBuf::from("/r/docs/a.md");
    drop(testing::write(
        &mut app,
        path.clone(),
        "a\n",
        false,
        times::now(),
    ));
    send(&mut app, Msg::leaving(leaving_group::Msg::quit()));
    let failed = writes_io::News::Written {
        path: path.clone(),
        result: Err("no room".into()),
    };
    send(&mut app, Msg::docs(failed));
    // The runtime ended the requests of the path: its text is failed (S76-21).
    send(
        &mut app,
        Msg::docs(writes_io::News::Ended { path, done: 1 }),
    );
    assert!(
        quit_wait::window(&app).is_some(),
        "the window shows the failure"
    );
    let again = step::update(&mut app, key('r'), times::now());
    assert_eq!(writes_of(&again), 1, "the text goes again: {again:?}");
    assert!(
        quit_wait::window(&app).is_none(),
        "the window goes while the write runs"
    );
    assert!(query::exit_waits(&app), "the quit waits for the write");
}

// OVERLAY-2, OVERLAY-5, WRITE-49, WRITE-55: while the quit waits, the keys go to the top overlay of the one
// stack: a question of a backup that opens over the window of the quit takes `esc`, and the window
// under it does not go back.
#[test]
fn a_question_over_the_window_of_the_quit_takes_its_keys() {
    use crate::core::app::Overlay;
    use crate::core::shared::backup::{Found, Version, Versions};
    use crate::core::shared::backup_io;
    let mut app = tests::app();
    send(&mut app, Msg::leaving(leaving_group::Msg::quit()));
    failures().into_iter().for_each(|msg| send(&mut app, msg));
    send(&mut app, Msg::Tick);
    assert_eq!(app.overlays.top(), Some(Overlay::QuitWindow));
    let versions = Versions {
        file: Version::Text("# theirs\n".into()),
        backup: Version::Text("# mine\n".into()),
    };
    let path = app.cfg.root.join("docs/notes/2026-11-20-a.md");
    let found = backup_io::News::Found {
        path,
        found: Found::Both(versions),
    };
    send(&mut app, Msg::docs(found));
    send(&mut app, Msg::Tick);
    assert_eq!(
        app.overlays.top(),
        Some(Overlay::Conflict),
        "the question is on top"
    );
    send(
        &mut app,
        Msg::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
    );
    assert!(
        query::quit(&app) && quit_wait::window(&app).is_some(),
        "the window under the question does not go back"
    );
}

// WRITE-55, OVERLAY-2: while the quit waits, a key goes on only to a question on top of the
// overlays, also when no window of the quit shows; a paste is dropped, and so is a key with no
// question on top.
#[test]
fn while_the_quit_waits_only_a_question_on_top_takes_keys() {
    use crate::core::app::Overlay;
    use crate::core::shared::backup::{Found, Version, Versions};
    use crate::core::shared::backup_io;
    let mut app = tests::app();
    send(&mut app, Msg::leaving(leaving_group::Msg::quit()));
    send(&mut app, Msg::Tick);
    assert_eq!(app.overlays.top(), None);
    assert!(
        quit_wait::drops(&app, &key('x')),
        "no question: the key is dropped"
    );
    let versions = Versions {
        file: Version::Text("# theirs\n".into()),
        backup: Version::Text("# mine\n".into()),
    };
    let path = app.cfg.root.join("docs/notes/2026-11-20-a.md");
    let found = backup_io::News::Found {
        path,
        found: Found::Both(versions),
    };
    send(&mut app, Msg::docs(found));
    send(&mut app, Msg::Tick);
    assert_eq!(app.overlays.top(), Some(Overlay::Conflict));
    assert!(quit_wait::window(&app).is_none(), "no window of the quit");
    assert!(
        !quit_wait::drops(&app, &key('x')),
        "the question takes the key"
    );
    assert!(
        quit_wait::drops(&app, &Msg::Paste("y".into())),
        "a paste is dropped"
    );
}

// WRITE-46, WRITE-45, WRITE-49, CORE-3: a step of the wait that returns a change in order, as try
// again does for a failed write of the state of zendo, makes the fact of the changes in order old:
// the core gives no notice in that step, and when the write fails again the window still offers
// try again and back.
#[test]
fn try_again_of_a_change_in_order_gives_no_notice() {
    use crate::core::app::leaving_group::{Answer, QuitCmd};
    let state_failed = || Msg::Wrote {
        file: Own::State,
        failure: Some("read-only file system".into()),
    };
    let mut app = tests::app();
    send(&mut app, Msg::leaving(leaving_group::Msg::quit()));
    send(&mut app, Msg::leaving(leaving_group::Msg::settle()));
    send(&mut app, state_failed());
    send(&mut app, Msg::leaving(leaving_group::Msg::in_order(false)));
    assert!(!app.leaving.noticed(), "the failed write holds the notice");
    let again = step::update(&mut app, key('r'), times::now());
    assert!(
        !again
            .iter()
            .any(|cmd| matches!(cmd, Cmd::Quit(QuitCmd::Notice))),
        "no notice in the step of try again: {again:?}"
    );
    send(&mut app, state_failed());
    let answers = quit_wait::window(&app).map(|w| w.answers().to_vec());
    assert_eq!(
        answers,
        Some(vec![Answer::Again, Answer::Force, Answer::Back])
    );
}
