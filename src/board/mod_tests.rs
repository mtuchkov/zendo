use super::{
    Beat, How, Journal, Kind, Msg, PathBuf, dir_of, journal, label, proc_alive, proc_start,
    repo_of, tagged, tools,
};
use crate::runtime::test_folder;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::time::Duration;
use std::{env, fs, process, thread};

/// A journal and a context of session `s` in a folder of the test; repository `/r`.
pub(crate) fn ctx(name: &str, s: usize) -> tools::Ctx {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-board-{name}-{}", test_folder::tag())),
    );
    tools::Ctx {
        journal: Journal::at(dir),
        repo: "/r".into(),
        session: s,
        exe: "zendo".into(),
        choose_for: Duration::from_millis(400),
    }
}

/// The same journal for another session.
pub(crate) fn other(c: &tools::Ctx, s: usize) -> tools::Ctx {
    tools::Ctx {
        journal: c.journal.clone(),
        repo: c.repo.clone(),
        session: s,
        exe: c.exe.clone(),
        choose_for: c.choose_for,
    }
}

/// A fresh folder for the test: an interrupted earlier run leaves nothing behind.
pub(crate) fn fresh(name: &str, s: usize) -> tools::Ctx {
    let c = ctx(name, s);
    let _ = fs::remove_dir_all(c.journal.dir());
    c
}

/// A time of the clock of a test: 2027-01-15, in milliseconds since the Unix epoch.
pub(crate) const T0: u64 = 1_800_000_000_000;

/// `fresh` with a clock that stands at `T0` until the test stores another time: a heartbeat or a
/// lease of the test does not expire while the test runs, however slow the machine.
pub(crate) fn stopped(name: &str, s: usize) -> (tools::Ctx, Arc<AtomicU64>) {
    let c = fresh(name, s);
    let time = Arc::new(AtomicU64::new(T0));
    (
        tools::Ctx {
            journal: c.journal.with_clock(journal::Clock::Set(Arc::clone(&time))),
            ..c
        },
        time,
    )
}

/// The heartbeat of this process for the repository of `c`, at the time of the clock of its journal.
pub(crate) fn beat(c: &tools::Ctx) {
    c.journal
        .beat(&Beat {
            pid: process::id(),
            repo: c.repo.clone(),
            at: c.journal.now(),
            sessions: Vec::new(),
        })
        .unwrap();
}

// BOARD-30, ADR 0021: the start time tells this process from another process with the same id,
// on each system that zendo runs on: with no start time, a post of a process that ended would
// live on in a new process with its id.
#[test]
fn this_process_is_alive_with_its_start_time() {
    let me = process::id();
    let start = proc_start(me).expect("the start time of this process");
    assert!(proc_alive(me, Some(start)));
    assert!(
        !proc_alive(me, Some(start + 1)),
        "another start time is another process"
    );
}

// ADR 0021: a folder outside git names itself.
#[test]
fn a_folder_outside_git_is_its_own_repository() {
    let d =
        test_folder::own(env::temp_dir().join(format!("zendo-board-nogit-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    let name = repo_of(&d);
    assert!(
        name.ends_with(&d.file_name().unwrap().to_string_lossy().into_owned()),
        "{name}"
    );
    let _ = fs::remove_dir_all(&d);
}

// BOARD-28: two writers that claim one delivery at once: one wins.
#[test]
fn one_of_two_claims_wins() {
    let c = fresh("claims", 3);
    let id = tools::call(
        &c,
        "ask",
        &serde_json::json!({ "to": "session:2", "text": "who owns feat/x?" }),
    )
    .unwrap()
    .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let wins: Vec<bool> = thread::scope(|s| {
        let hs: Vec<_> = (0..4)
            .map(|i| {
                s.spawn({
                    let j = c.journal.clone();
                    let id = id.clone();
                    move || {
                        j.claim(
                            &id,
                            2,
                            if i % 2 == 0 {
                                How::Delivered
                            } else {
                                How::Watched
                            },
                        )
                    }
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert_eq!(wins.iter().filter(|w| **w).count(), 1, "{wins:?}");
    let _ = fs::remove_dir_all(c.journal.dir());
}

// BOARD-11: the agent gets the message in a tag; the chat shows the sender.
#[test]
fn a_message_is_tagged_for_the_agent_and_labeled_for_the_chat() {
    let m = Msg {
        id: "m1".into(),
        repo: "/r".into(),
        from: 3,
        to: Some("session:2".into()),
        kind: Kind::Task,
        status: None,
        in_reply_to: None,
        reply_to: None,
        text: "rebase".into(),
    };
    let t = tagged(&m);
    assert!(
        t.starts_with("<zendo_message from=\"3\" id=\"m1\" kind=\"task\" reply_to=\"session:3\""),
        "{t}"
    );
    assert!(
        t.trim_end().ends_with("</zendo_message>") && t.contains("\nrebase\n"),
        "{t}"
    );
    assert_eq!(label(&m, "oci"), "from 3 · oci · task: rebase");
    assert_eq!(label(&m, ""), "from 3 · task: rebase");
}

// TRUST-11: the board is in a folder with a full path. With `HOME=.` or a relative
// `ZENDO_BOARD_DIR`, the board would be in the current folder, where a repository can write the
// messages of another session: then there is no board.
#[test]
fn the_board_folder_is_a_full_path() {
    let dir = |board: Option<&str>, home: Option<&str>| {
        dir_of(board.map(Into::into), home.map(Into::into))
    };
    assert_eq!(
        dir(None, Some("/h")),
        Some(PathBuf::from("/h/.zendo/board"))
    );
    assert_eq!(dir(Some("/b"), Some("/h")), Some(PathBuf::from("/b")));
    assert_eq!(
        dir(Some(""), Some("/h")),
        Some(PathBuf::from("/h/.zendo/board")),
        "an empty variable is not set"
    );
    for home in [None, Some(""), Some("."), Some("../x"), Some("~")] {
        assert_eq!(dir(None, home), None, "HOME={home:?}");
    }
    for board in ["bd", ".", "../b"] {
        assert_eq!(
            dir(Some(board), Some("/h")),
            None,
            "ZENDO_BOARD_DIR={board}: a relative folder is no fallback to the home folder"
        );
    }
}
