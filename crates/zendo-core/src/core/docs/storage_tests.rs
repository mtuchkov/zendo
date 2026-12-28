//! The storage group alone (COMP-4): its model, its messages with the facts of the library and the
//! editors, and what it asks of them.
use super::{Loaded, Msg, Out, Storage, writes};
use crate::core::shared::Latest;
use crate::core::shared::file_op::Follow;
use crate::core::shared::library_io::Cmd as LibraryCmd;
use crate::core::shared::own_text::Kept;
use crate::core::shared::writes_io::{Cmd as WritesCmd, News};
use crate::core::times;
use crate::text::loglet::Loglet;
use crate::text::ot::Op;
use std::path::{Path, PathBuf};
use std::slice;

/// The path of a note of the tests.
fn note(name: &str) -> PathBuf {
    PathBuf::from("/r/docs/notes").join(name)
}

/// The save of `body` to `path`, with the text `known` that the library has.
fn save(path: &Path, body: &str, known: Option<&str>) -> Msg {
    Msg::SaveOn {
        path: path.to_path_buf(),
        body: body.into(),
        new: false,
        known: known.map(Into::into),
    }
}

// WRITE-13, DOC-1, COMP-7: a save asks the library to take the text and the read view to show it,
// and asks for the write of the text on the base that the library knew.
#[test]
fn a_save_asks_the_library_the_read_view_and_the_runtime() {
    let mut s = Storage::default();
    let a = note("a.md");
    let outs = s.update(save(&a, "new\n", Some("old\n")), times::now());
    assert!(
        matches!(
            &outs[..],
            [
                Out::HasText { path: has, body },
                Out::Rebase { path: shown, .. },
                Out::Write(WritesCmd::Write { path: written, .. }),
            ] if has == &a && shown == &a && written == &a && body.as_ref() == "new\n"
        ),
        "{outs:?}"
    );
    assert_eq!(s.writes_running(), [a]);
}

// S76-27, NOTE-35: while a move that the core asked for waits for its answer, the library has the
// text of a save under the new name first.
#[test]
fn a_save_under_a_waiting_move_takes_its_base_under_the_new_name() {
    let mut s = Storage::default();
    let (old, new) = (note("a.md"), note("b.md"));
    let moved = Msg::Moved {
        old: old.clone(),
        new: new.clone(),
        follow: Follow::Asked,
    };
    let outs = s.update(moved, times::now());
    assert!(
        matches!(&outs[..], [Out::MoveNow { old: o, target }] if o == &old && target == &new),
        "the move goes to the runtime now: {outs:?}"
    );
    assert!(s.moves_from(&old) && s.moves_wait());
    assert_eq!(s.save_names(&old, false).first(), Some(&new));
    assert_eq!(s.save_names(&old, true).first(), Some(&old));
}

// S76-35: a move from a name that a waiting move goes to waits for the answer of that move: the
// storage gives no command for it now.
#[test]
fn a_move_from_the_name_of_a_waiting_move_waits_for_it() {
    let mut s = Storage::default();
    let (a, b, c) = (note("a.md"), note("b.md"), note("c.md"));
    let asked = |old: &PathBuf, new: &PathBuf| Msg::Moved {
        old: old.clone(),
        new: new.clone(),
        follow: Follow::Asked,
    };
    let first = s.update(asked(&a, &b), times::now());
    assert!(matches!(&first[..], [Out::MoveNow { .. }]), "{first:?}");
    let second = s.update(asked(&b, &c), times::now());
    assert!(second.is_empty(), "the move waits: {second:?}");
    let other = s.update(asked(&c, &note("d.md")), times::now());
    assert!(
        other.is_empty(),
        "c is the name of a waiting move: {other:?}"
    );
}

// WRITE-19, WRITE-26: a text of zendo that meets the file goes beside it with the text that the
// library has of the file: the backups ask, and the writes of the file wait.
#[test]
fn a_kept_text_asks_the_backups_and_holds_the_writes() {
    let mut s = Storage::default();
    let a = note("a.md");
    let keep = Msg::Keep {
        path: a.clone(),
        own: "mine\n".into(),
        chosen: false,
        disk: Some("theirs\n".into()),
    };
    let outs = s.update(keep, times::now());
    assert!(matches!(&outs[..], [Out::Ask(_)]), "{outs:?}");
    let settled = s.update(Msg::Settle, times::now());
    assert!(
        matches!(&settled[..], [Out::Waiting(paths)] if *paths == [a.clone()]),
        "{settled:?}"
    );
    assert!(!s.settled(&a), "the writes of the file wait for the choice");
}

// WRITE-12, WRITE-18: a change outside that meets the text that waits asks the docs group for the
// text that the library has, to keep both.
#[test]
fn a_change_outside_that_meets_the_text_asks_to_keep_both() {
    let mut s = Storage::default();
    let a = note("a.md");
    s.update(save(&a, "a\nmine\n", Some("a\n")), times::now());
    let outside = Msg::News(News::Outside {
        path: a.clone(),
        disk: "a\ntheirs\n".into(),
    });
    let outs = s.update(outside, times::now());
    assert!(
        matches!(&outs[..], [Out::KeepBoth { path, chosen: false, .. }] if path == &a),
        "{outs:?}"
    );
}

// WRITE-3, WRITE-7 (S76-12): a failed write marks the text as not saved in the editors, and the
// quit gives it one more try through the docs group.
#[test]
fn a_failed_write_is_not_saved_and_the_quit_tries_it_again() {
    let mut s = Storage::default();
    let a = note("a.md");
    s.update(save(&a, "mine\n", Some("old\n")), times::now());
    let failed = Msg::News(News::Written {
        path: a.clone(),
        result: Err("no room".into()),
        request: 0,
    });
    let outs = s.update(failed, times::now());
    assert!(
        matches!(outs.last(), Some(Out::NotWritten(path)) if path == &a),
        "{outs:?}"
    );
    let ended = Msg::Writes(writes::Msg::News(News::Ended {
        path: a.clone(),
        done: 1,
    }));
    s.update(ended, times::now());
    assert_eq!(s.writes_failed(), slice::from_ref(&a));
    let outs = s.update(Msg::Retry, times::now());
    assert!(
        matches!(&outs[..], [Out::Retry { path, .. }] if path == &a),
        "{outs:?}"
    );
}

// UNDO-4: the history of a document goes to the history file, and comes back when the editor
// asks for it.
#[test]
fn a_kept_history_comes_back() {
    let mut s = Storage::default();
    let mut log = Loglet::default();
    log.record(Op::diff("a", "ab"));
    let kept = Kept {
        log,
        text: "ab".into(),
    };
    let outs = s.update(Msg::log_put("a.md".into(), kept.clone()), times::now());
    assert!(matches!(&outs[..], [Out::Logs(_)]), "{outs:?}");
    assert!(s.has_log("a.md"));
    let outs = s.update(Msg::log_resume("a.md".into()), times::now());
    assert!(
        matches!(&outs[..], [Out::Resume(k)] if *k == kept),
        "{outs:?}"
    );
}

// WRITE-31 (S75-4), COMP-3: a write asked while a load waits makes that load old, until the write
// ends or the load changes: the library tells each change of its load that waits
// (`Msg::LoadWaits`), so the group keeps no ticket of the library.
#[test]
fn a_write_asked_while_a_load_waits_makes_it_old() {
    let mut s = Storage::default();
    let a = note("a.md");
    let mut loads = Latest::new(());
    let (ticket, _) = loads.start();
    s.update(save(&a, "before\n", Some("old\n")), times::now());
    s.update(Msg::LoadWaits(Some(ticket)), times::now());
    s.update(save(&a, "mine\n", Some("old\n")), times::now());
    assert!(s.load_from_before(&a, &"mine\n".into()));
    assert!(
        !s.load_from_before(&a, &"before\n".into()),
        "no load waited at that write"
    );
    // The write is done while that load waits: the documents load again before the news goes on.
    let news = |text: &str| {
        Msg::News(News::Written {
            path: a.clone(),
            result: Ok(text.into()),
            request: 0,
        })
    };
    let outs = s.update(news("mine\n"), times::now());
    assert!(matches!(&outs[..], [Out::Old(_)]), "{outs:?}");
    assert_eq!(
        s.writes_running(),
        slice::from_ref(&a),
        "the news waits for the loads"
    );
    // A newer load replaces the one that waited: it reads after the write.
    let (newer, _) = loads.start();
    s.update(Msg::LoadWaits(Some(newer)), times::now());
    assert!(!s.load_from_before(&a, &"mine\n".into()));
    s.update(news("mine\n"), times::now());
    assert!(s.writes_running().is_empty(), "{:?}", s.writes_running());
}

// WRITE-13, S76-27: a save asks the docs group for the text that the library has under the names
// where the save takes its base, the new name of a waiting move first.
#[test]
fn a_save_asks_for_its_base_under_its_names() {
    let mut s = Storage::default();
    let (old, new) = (note("a.md"), note("b.md"));
    let moved = Msg::Moved {
        old: old.clone(),
        new: new.clone(),
        follow: Follow::Asked,
    };
    s.update(moved, times::now());
    let msg = Msg::Save {
        path: old.clone(),
        body: "mine\n".into(),
        new: false,
    };
    let outs = s.update(msg, times::now());
    assert!(
        matches!(&outs[..], [Out::Base { path, names, new: false, .. }] if *path == old && names.first() == Some(&new)),
        "{outs:?}"
    );
}

// WRITE-12, WRITE-18: of the newest load, an editor takes the change of a file whose write does
// not wait; a change that meets the text that the editor did not save keeps both.
#[test]
fn the_newest_load_goes_into_the_editors_or_keeps_both() {
    let mut s = Storage::default();
    let (a, b) = (note("a.md"), note("b.md"));
    let loaded = vec![
        Loaded {
            path: a.clone(),
            text: "theirs".into(),
            unsaved: None,
            disk: Some("theirs\n".into()),
        },
        Loaded {
            path: b.clone(),
            text: "x\ntheirs".into(),
            unsaved: Some(("x".into(), "x\nmine".into())),
            disk: Some("x\ntheirs\n".into()),
        },
    ];
    let outs = s.update(Msg::Loaded(loaded), times::now());
    assert!(
        matches!(&outs[..], [Out::External { path, .. }, Out::Ask(_)] if *path == a),
        "{outs:?}"
    );
    assert!(!s.settled(&b), "the writes of b.md wait for the choice");
}

// WRITE-7 (S76-22), COMP-8: a load that the library asks also looks whether the files of failed
// writes are there: the storage group adds each that the load does not read yet, so that the docs
// group reads nothing of the storage.
#[test]
fn a_load_looks_at_the_files_of_failed_writes() {
    let mut s = Storage::default();
    let (failed, read) = (note("a.md"), note("b.md"));
    s.update(save(&failed, "mine\n", Some("old\n")), times::now());
    let written = Msg::News(News::Written {
        path: failed.clone(),
        result: Err("no room".into()),
        request: 0,
    });
    s.update(written, times::now());
    let ended = Msg::Writes(writes::Msg::News(News::Ended {
        path: failed.clone(),
        done: 1,
    }));
    s.update(ended, times::now());
    let (ticket, _) = Latest::new(()).start();
    let load = |extra: Vec<PathBuf>| Msg::Load((ticket, None, note(""), extra, None));
    let extra_of = |outs: Vec<Out>| match &outs[..] {
        [
            Out::Load {
                load: LibraryCmd::LoadNotes { extra, .. },
                replaces: None,
            },
        ] => extra.clone(),
        outs => panic!("one load: {outs:?}"),
    };
    let outs = s.update(load(vec![read.clone()]), times::now());
    assert_eq!(extra_of(outs), [read, failed.clone()]);
    let outs = s.update(load(vec![failed.clone()]), times::now());
    assert_eq!(
        extra_of(outs),
        [failed],
        "a file that the load reads is read once"
    );
}

// WRITE-13, COMP-3, COMP-7: the group tells the paths whose write waits when the docs group
// settles it, after the outs of a message and of each update that they started, and only when
// they changed since it told them last, so the library keeps them with no read of the storage
// group.
#[test]
fn the_group_tells_the_paths_whose_write_waits() {
    let mut s = Storage::default();
    let a = note("a.md");
    let outs = s.update(save(&a, "mine\n", Some("old\n")), times::now());
    assert!(
        !outs.iter().any(|o| matches!(o, Out::Waiting(_))),
        "the paths go up only on the settle: {outs:?}"
    );
    let settled = s.update(Msg::Settle, times::now());
    assert!(
        matches!(&settled[..], [Out::Waiting(paths)] if *paths == [a.clone()]),
        "{settled:?}"
    );
    s.update(save(&a, "more\n", Some("old\n")), times::now());
    let settled = s.update(Msg::Settle, times::now());
    assert!(settled.is_empty(), "no change: {settled:?}");
    let written = Msg::News(News::Written {
        path: a.clone(),
        result: Ok("more\n".into()),
        request: 0,
    });
    s.update(written, times::now());
    let settled = s.update(Msg::Settle, times::now());
    assert!(
        matches!(&settled[..], [Out::Waiting(paths)] if paths.is_empty()),
        "{settled:?}"
    );
}

// WRITE-3, NOTE-53: while the move of a note waits for its answer, a write of the old name that
// failed counts for the new name, so write mode on the new name writes the text again.
#[test]
fn a_failed_write_counts_for_the_new_name_of_a_waiting_move() {
    let mut s = Storage::default();
    let (old, new) = (note("a.md"), note("b.md"));
    s.update(save(&old, "mine\n", Some("old\n")), times::now());
    let failed = News::Written {
        path: old.clone(),
        result: Err("no room".into()),
        request: 0,
    };
    s.update(Msg::News(failed), times::now());
    let ended = News::Ended {
        path: old.clone(),
        done: 1,
    };
    s.update(Msg::News(ended), times::now());
    assert!(s.write_failed(&old), "the write of a.md failed");
    let moved = Msg::Moved {
        old,
        new: new.clone(),
        follow: Follow::Asked,
    };
    s.update(moved, times::now());
    assert!(s.write_failed(&new), "the failure of a.md counts for b.md");
}
