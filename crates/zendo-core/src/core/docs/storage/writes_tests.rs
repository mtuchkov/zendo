//! The waiting writes alone (COMP-4).
use super::{Base, Msg, News, Out, Writes};
use crate::core::shared::AfterWrite;
use crate::text::shared::Shared;
use std::path::{Path, PathBuf};

const PATH: &str = "/r/docs/a.md";

/// A write of `text` that goes to the runtime: asked, and counted as the docs group counts it.
fn go(writes: &mut Writes, text: &str, known: Option<&str>) -> Base {
    let base = writes.ask(path(), text.into(), known.map(Shared::from));
    writes.sent(path());
    base
}

fn path() -> &'static Path {
    Path::new(PATH)
}

#[test]
fn a_write_holds_the_text_that_the_file_has() {
    // WRITE-13: the base of the first write is the file as the model knows it; the base of the
    // next one is the text before it, which the runtime writes first.
    let mut writes = Writes::default();
    assert_eq!(
        writes.ask(path(), "one".into(), Some("zero".into())),
        Base {
            text: Some("zero".into()),
            queued: false,
            new: false
        }
    );
    assert_eq!(
        writes.ask(path(), "two".into(), Some("zero".into())),
        Base {
            text: Some("one".into()),
            queued: true,
            new: false
        }
    );
    assert_eq!(
        writes.written(path(), &"one".into()),
        vec![],
        "one more write waits"
    );
    assert_eq!(writes.written(path(), &"two".into()), vec![]);
    assert!(writes.is_empty());
    assert_eq!(
        writes.ask(Path::new("/r/new.md"), "text".into(), None),
        Base {
            text: None,
            queued: false,
            new: false
        },
        "a new file has no base"
    );
}

#[test]
fn a_change_from_outside_is_merged_and_not_written_over() {
    // WRITE-10, WRITE-12: the file got a line from outside; the text to write has both changes.
    let mut writes = Writes::default();
    // The texts of files end with a new line (S74-29).
    writes.ask(path(), "a\nb mine\nc\n".into(), Some("a\nb\nc\n".into()));
    let merged = writes
        .outside(path(), "a\nb\nc\nd outside\n")
        .expect("a text to write")
        .expect("a merge");
    assert_eq!(merged, "a\nb mine\nc\nd outside\n");
    assert_eq!(writes.written(path(), &merged.as_str().into()), vec![]);
    assert!(writes.is_empty());
}

#[test]
fn a_change_from_outside_is_merged_once() {
    // Two writes waited when the file changed: the runtime refuses both, and the second answer
    // tells nothing new. The merge has the text of the last request.
    let mut writes = Writes::default();
    writes.ask(path(), "a one\n\nb".into(), Some("a\n\nb".into()));
    writes.ask(path(), "a one two\n\nb".into(), Some("a\n\nb".into()));
    let merged = writes
        .outside(path(), "a\n\nb\noutside")
        .expect("a text to write")
        .expect("a merge");
    assert_eq!(merged, "a one two\n\nb\noutside");
    assert_eq!(writes.outside(path(), "a\n\nb\noutside"), None);
    assert_eq!(
        writes
            .outside(path(), "a\n\nb\noutside\nagain")
            .and_then(Result::ok)
            .as_deref(),
        Some("a one two\n\nb\noutside\nagain"),
        "a second change is new"
    );
}

#[test]
fn a_step_goes_on_after_the_last_write() {
    // UNDO-12: the undo waits for the save before it, also when the save met a change.
    let mut writes = Writes::default();
    assert!(
        !writes.then(path(), AfterWrite::Undo),
        "no write waits: the caller goes on at once"
    );
    go(&mut writes, "mine\n\nend", Some("base\n\nend"));
    assert!(writes.then(path(), AfterWrite::Undo));
    let merged = writes
        .outside(path(), "base\n\nend\noutside")
        .expect("a text to write")
        .expect("a merge");
    writes.sent(path());
    assert_eq!(
        writes.written(path(), &merged.as_str().into()),
        vec![AfterWrite::Undo]
    );
    go(&mut writes, "x", Some("y"));
    writes.then(path(), AfterWrite::Redo);
    writes.failed(path(), 0);
    writes.ended(path(), 3);
    assert!(writes.none_runs(), "a failed write drops its steps");
    assert!(
        !writes.then(path(), AfterWrite::Undo),
        "S76-14: no write runs after a failure: the step goes at once"
    );
    assert_eq!(
        writes
            .unsaved()
            .map(|(_, text, _)| text.as_str())
            .collect::<Vec<_>>(),
        ["x"],
        "the failed text waits for one more try"
    );
    go(&mut writes, "x", Some("y"));
    assert_eq!(
        writes.written(path(), &"x".into()),
        vec![],
        "S76-20 (M11): the step before the failure went with it"
    );
}

#[test]
fn a_change_that_meets_the_text_that_waits_is_no_merge() {
    // WRITE-18: the file changed the line that the text of zendo changed: no merge, and the text
    // of zendo stays for the backup.
    let mut writes = Writes::default();
    go(&mut writes, "a\nb mine\nc", Some("a\nb\nc"));
    assert_eq!(
        writes.update(Msg::News(News::Outside {
            path: path().into(),
            disk: "a\nb theirs\nc".into()
        })),
        vec![Out::Meets("a\nb mine\nc".into())]
    );
    assert!(writes.waits(path()), "the text of zendo still waits");
}

#[test]
fn a_held_write_waits_for_the_choice() {
    // WRITE-26: while a backup waits, a write asks nothing of the runtime; after the choice of
    // the text of zendo, the last text goes on the chosen file; after the choice of the file, it
    // goes.
    let mut writes = Writes::default();
    writes.update(Msg::Hold {
        path: path().into(),
        text: Some("mine\n".into()),
        disk: Some("theirs\n".into()),
    });
    let outs = writes.update(Msg::Ask {
        path: path().into(),
        text: "mine more\n".into(),
        known: Some("theirs\n".into()),
    });
    assert!(outs.contains(&Out::Held), "{outs:?}");
    let outs = writes.update(Msg::Release {
        path: path().into(),
        disk: Some("mine\n".into()),
        write: true,
        text: None,
    });
    assert_eq!(
        outs,
        vec![Out::Again {
            body: "mine more\n".into(),
            base: Some("mine\n".into())
        }]
    );
    assert!(writes.waits(path()), "the write goes as a new request");
    let outs = writes.update(Msg::Ask {
        path: path().into(),
        text: "next\n".into(),
        known: None,
    });
    assert!(!outs.contains(&Out::Held), "no backup waits any more");
    writes.update(Msg::Hold {
        path: path().into(),
        text: None,
        disk: None,
    });
    // The released writes run no more: the writes tell it (S75-12).
    assert_eq!(
        writes.update(Msg::Release {
            path: path().into(),
            disk: Some("theirs\n".into()),
            write: false,
            text: None
        }),
        [Out::Settled(path().into())]
    );
    assert!(
        writes.is_empty(),
        "the choice of the file drops the text of zendo"
    );
}

#[test]
fn a_write_that_waits_for_a_choice_holds_no_exit() {
    // WRITE-34, WRITE-7 (S74-20): the exit waits for the writes that the runtime answers, not for
    // one that waits for the choice of a version.
    let mut writes = Writes::default();
    writes.update(Msg::Hold {
        path: path().into(),
        text: Some("mine\n".into()),
        disk: Some("theirs\n".into()),
    });
    assert!(writes.none_runs());
    writes.ask(Path::new("/r/docs/b.md"), "b".into(), None);
    assert!(!writes.none_runs());
}

#[test]
fn the_stop_of_a_text_in_no_file_is_for_its_document() {
    // WRITE-7 (S74-27): the quit stayed for the text of zendo of `a.md`, which no file holds. A
    // write of another document that fails at the next quit stops the exit too, and a write of
    // another document that ends keeps the stop of `a.md`.
    let mut writes = Writes::default();
    go(&mut writes, "mine", Some("base"));
    writes.stop_exit(path().to_path_buf());
    let (b, c) = (Path::new("/r/docs/b.md"), Path::new("/r/docs/c.md"));
    writes.ask(b, "b text".into(), None);
    writes.ask(c, "c text".into(), None);
    assert!(
        !writes.stopped_for(b),
        "a failed write of b.md keeps zendo open"
    );
    writes.written(c, &"c text".into());
    assert!(
        writes.stopped_for(path()),
        "the write of c.md clears no stop of a.md"
    );
}

#[test]
fn a_failure_while_a_request_is_out_marks_nothing() {
    // WRITE-2, WRITE-3 (S76-19): write 1 runs and write 2 waits on it; write 1 fails, so write 2
    // runs. A save then waits on write 2, not on the file before the failure, and the path ends
    // with no write that waits.
    let mut writes = Writes::default();
    go(&mut writes, "F1", None);
    go(&mut writes, "F2", None);
    writes.failed(path(), 0);
    assert!(writes.unsaved().next().is_none(), "write 2 still runs");
    assert_eq!(
        go(&mut writes, "F3", None),
        Base {
            text: Some("F2".into()),
            queued: true,
            new: false
        }
    );
    assert_eq!(writes.written(path(), &"F2".into()), vec![]);
    assert_eq!(writes.written(path(), &"F3".into()), vec![]);
    assert!(writes.is_empty());
}

#[test]
fn an_answer_that_the_model_knows_writes_the_text_that_waits() {
    // WRITE-10, WRITE-2 (S76-19, S76-21): write 1 fails and write 2, queued on it, finds the file
    // that the model knows: when the runtime has ended both, the text that waits goes on that
    // file, so the path does not wait forever.
    let mut writes = Writes::default();
    go(&mut writes, "F1", Some("O"));
    go(&mut writes, "F2", Some("O"));
    writes.failed(path(), 0);
    assert_eq!(writes.ended(path(), 1), vec![], "write 2 is out");
    assert_eq!(writes.outside(path(), "O"), None);
    assert_eq!(
        writes.ended(path(), 2),
        vec![Out::Resend {
            path: path().to_path_buf(),
            body: "F2".into(),
            base: Some("O".into())
        }]
    );
    writes.sent(path());
    assert_eq!(writes.written(path(), &"F2".into()), vec![]);
    assert!(writes.is_empty());
}

#[test]
fn a_write_that_starts_on_a_failed_path_runs() {
    // WRITE-7, UNDO-12 (S76-19): the write of a released backup and the write on no known base
    // start on a path whose write failed: it runs, and a step waits for it.
    for start in [true, false] {
        let mut writes = Writes::default();
        go(&mut writes, "F1", Some("old"));
        writes.failed(path(), 0);
        writes.ended(path(), 1);
        assert!(writes.none_runs(), "the path is failed");
        writes.hold(path().to_path_buf(), None, Some("old".into()));
        let again = if start {
            writes.release(path(), None, true, None)
        } else {
            writes.unknown(path())
        };
        assert!(again.is_some(), "a write starts");
        writes.sent(path());
        assert!(!writes.none_runs(), "it runs");
        assert!(writes.then(path(), AfterWrite::Undo), "a step waits for it");
    }
}

#[test]
fn no_write_starts_while_a_backup_waits() {
    // WRITE-26 (S76-23): write 1 meets a change from outside and the model keeps both; write 2,
    // queued on it, finds the same file: no write starts while the backup waits.
    let mut writes = Writes::default();
    go(&mut writes, "F1\n", Some("O\n"));
    go(&mut writes, "F2\n", Some("O\n"));
    assert_eq!(writes.outside(path(), "D\n"), Some(Err("F2\n".into())));
    writes.hold(path().to_path_buf(), None, Some("D\n".into()));
    assert_eq!(writes.outside(path(), "D\n"), None);
    assert_eq!(
        writes.ended(path(), 2),
        vec![],
        "no write when the requests end"
    );
}

#[test]
fn a_held_write_is_no_request_of_the_runtime() {
    // WRITE-26, WRITE-7 (S76-21, O10): a write asked while a backup waits goes to no runtime: after
    // the choice, the write of the text that waited fails, and the path is failed.
    let mut writes = Writes::default();
    go(&mut writes, "F1\n", Some("O\n"));
    assert_eq!(writes.outside(path(), "D\n"), Some(Err("F1\n".into())));
    writes.hold(path().to_path_buf(), None, Some("D\n".into()));
    writes.ended(path(), 1);
    writes.ask(path(), "F2\n".into(), Some("D\n".into()));
    assert!(
        writes.release(path(), None, true, None).is_some(),
        "the text that waited goes"
    );
    writes.sent(path());
    writes.failed(path(), 0);
    writes.ended(path(), 2);
    assert_eq!(
        writes
            .unsaved()
            .map(|(_, text, _)| text.as_str())
            .collect::<Vec<_>>(),
        ["F2\n"]
    );
}

#[test]
fn a_failure_before_a_backup_waits_is_no_failed_path() {
    // WRITE-26 (S76-21): write 1 fails and write 2 meets a backup that waits: the text waits for
    // the choice of the user, not for one more try at the quit.
    let mut writes = Writes::default();
    go(&mut writes, "F1\n", Some("O\n"));
    go(&mut writes, "F2\n", Some("O\n"));
    writes.failed(path(), 0);
    writes.hold(path().to_path_buf(), None, None);
    writes.ended(path(), 2);
    assert!(writes.unsaved().next().is_none());
}

#[test]
fn no_write_starts_on_a_held_path_at_any_answer() {
    // WRITE-26 (S76-23): while a backup waits, an answer with a change that merges starts no write,
    // and neither does the end of the requests after an answer that told a known file.
    let mut writes = Writes::default();
    go(&mut writes, "a mine\nb\nc\n", Some("a\nb\nc\n"));
    writes.hold(path().to_path_buf(), None, None);
    assert_eq!(writes.outside(path(), "a\nb\nc theirs\n"), None);
    let mut writes = Writes::default();
    go(&mut writes, "F1\n", Some("O\n"));
    go(&mut writes, "F2\n", Some("O\n"));
    assert_eq!(
        writes.outside(path(), "O\n"),
        None,
        "write 1 found the file that the model knows"
    );
    writes.hold(path().to_path_buf(), None, None);
    assert_eq!(writes.ended(path(), 2), vec![]);
}

#[test]
fn a_renamed_text_settles_under_its_old_name() {
    // WRITE-2, FILES-13, NOTE-35 (S76-25): a request sent under the old name of a file ends under
    // that name; the text, under its new name, settles when it ends: here a failure marks it.
    let mut writes = Writes::default();
    go(&mut writes, "F1\n", Some("O\n"));
    let new = Path::new("/r/docs/b.md");
    writes.renamed(path(), new);
    writes.failed(new, 0);
    assert!(
        writes.unsaved().next().is_none(),
        "the request is still out"
    );
    writes.ended(path(), 1);
    assert_eq!(
        writes
            .unsaved()
            .map(|(path, ..)| path.clone())
            .collect::<Vec<_>>(),
        [new.to_path_buf()]
    );
}

#[test]
fn a_file_written_again_follows_its_rename_and_its_delete() {
    // WRITE-7 (S76-24 nit): the words of a file written again after another program deleted it
    // name the file as it is at the exit: a rename takes the name, a delete in zendo takes it out.
    let mut writes = Writes::default();
    let new = Path::new("/r/docs/b.md");
    go(&mut writes, "mine\n", Some("old\n"));
    writes.failed(path(), 0);
    writes.ended(path(), 1);
    writes.seen(path(), false);
    go(&mut writes, "mine\n", None);
    writes.written(path(), &"mine\n".into());
    assert_eq!(writes.view().again, [path()]);
    writes.renamed(path(), new);
    assert_eq!(writes.view().again, [new], "the rename takes the name");
    writes.deleted(new);
    assert!(
        writes.view().again.is_empty(),
        "a delete in zendo takes it out"
    );
}

#[test]
fn the_writes_ask_the_runtime_for_each_write() {
    // WRITE-13, WRITE-2 (S76-25): the writes ask for each write that starts, with the hash of the
    // text under it and whether that text is the body of the write before it; each command is a
    // request of its path.
    use crate::core::shared::BaseHash;
    use crate::core::shared::writes_io::Cmd;
    let mut writes = Writes::default();
    writes.ask(path(), "one\n".into(), Some("zero\n".into()));
    let send = Msg::Send {
        path: path().into(),
        body: "one\n".into(),
        base: Some("zero\n".into()),
        queued: false,
        new: false,
    };
    let asked = Cmd::Write {
        path: path().into(),
        body: "one\n".into(),
        base: Some(BaseHash::of("zero\n")),
        queued: false,
        new: false,
    };
    assert_eq!(writes.update(send), vec![Out::Do(asked)]);
    assert_eq!(writes.sent_of(path()), 1);
}

#[test]
fn the_view_names_the_writes_of_the_words_of_the_exit() {
    // WRITE-7 (S76-24): the view gives what the words of the exit name of the writes: the files
    // whose write runs, the files whose last write failed, and the files that a write of zendo
    // made again after another program deleted them.
    let (b, c) = (Path::new("/r/docs/b.md"), Path::new("/r/docs/c.md"));
    let mut writes = Writes::default();
    go(&mut writes, "mine\n", Some("old\n"));
    writes.failed(path(), 0);
    writes.ended(path(), 1);
    writes.seen(path(), false);
    go(&mut writes, "mine\n", None);
    writes.written(path(), &"mine\n".into());
    writes.ask(b, "b\n".into(), None);
    writes.sent(b);
    writes.failed(b, 0);
    writes.ended(b, 1);
    writes.ask(c, "c\n".into(), None);
    writes.sent(c);
    let view = writes.view();
    assert_eq!(
        (view.running, view.failed, view.again),
        (
            vec![c.to_path_buf()],
            vec![b.to_path_buf()],
            vec![path().to_path_buf()]
        )
    );
}

// COMP-4: a write starts with the text that the model knew; a step waits for
// it and goes on when the write is done; a change outside merges with the text that waits.
#[test]
fn the_writes_change_by_their_messages() {
    let (mut w, path) = (Writes::default(), PathBuf::from("/r/a.md"));
    let ask = Msg::Ask {
        path: path.clone(),
        text: "mine".into(),
        known: Some("old".into()),
    };
    assert!(
        matches!(&w.update(ask)[..], [Out::Base(Base { text: Some(b), queued: false, .. })] if b == "old")
    );
    assert!(matches!(
        &w.update(Msg::Then {
            path: path.clone(),
            step: AfterWrite::Undo
        })[..],
        [Out::Waits]
    ));
    assert!(
        matches!(&w.update(Msg::News(News::Written { path: path.clone(), result: Ok("mine".into()), request: 0 }))[..], [Out::Go(steps), Out::Settled(_)] if steps == &[AfterWrite::Undo])
    );
    assert!(!w.waits(&path));
    // The texts of files end with a new line (S74-29).
    w.update(Msg::Ask {
        path: path.clone(),
        text: "mine\nmore\n".into(),
        known: Some("mine\n".into()),
    });
    assert!(matches!(
        &w.update(Msg::News(News::Outside {
            path: path.clone(),
            disk: "theirs\nmine\n".into()
        }))[..],
        [Out::Merged(_)]
    ));
}

#[test]
fn a_failed_write_tells_its_failure() {
    // WRITE-3, FAIL-1: the runtime could not write: the writes tell the failure to their parent,
    // which tells the user, and the text waits for one more try when the requests of its path end.
    let mut writes = Writes::default();
    go(&mut writes, "mine\n", Some("old\n"));
    let failed = News::Written {
        path: path().into(),
        result: Err("a.md: no room".into()),
        request: 0,
    };
    assert_eq!(
        writes.update(Msg::News(failed)),
        vec![Out::Failed {
            path: path().into(),
            error: "a.md: no room".into(),
            stopped: false
        }]
    );
    // The failed write ends its requests: the writes of the path run no more (S75-12).
    assert_eq!(
        writes.update(Msg::News(News::Ended {
            path: path().into(),
            done: 1
        })),
        [Out::Settled(path().into())]
    );
    assert_eq!(
        writes
            .unsaved()
            .map(|(_, text, _)| text.as_str())
            .collect::<Vec<_>>(),
        ["mine\n"]
    );
}

#[test]
fn a_failure_tells_whether_the_exit_stopped_for_its_text() {
    // WRITE-7 (S76-3): the failure tells whether an exit stopped once for the text that waits, so
    // that the parent keeps zendo open only once for it; a new text is not stopped for.
    let mut writes = Writes::default();
    let failure = |stopped| Out::Failed {
        path: path().into(),
        error: "no room".into(),
        stopped,
    };
    let failed = || {
        Msg::News(News::Written {
            path: path().into(),
            result: Err("no room".into()),
            request: 0,
        })
    };
    go(&mut writes, "mine\n", Some("old\n"));
    writes.update(Msg::ExitStopped(path().into()));
    assert_eq!(writes.update(failed()), vec![failure(true)]);
    go(&mut writes, "mine more\n", Some("old\n"));
    assert_eq!(writes.update(failed()), vec![failure(false)]);
}

// COMP-6, NOTE-35: the runtime tells the writes that a new note took the next free name; the
// writes tell their parent, which makes the document follow the file.
#[test]
fn a_placed_note_goes_up_from_the_writes() {
    let mut writes = Writes::default();
    let at = PathBuf::from("/r/docs/a-2.md");
    let outs = writes.update(Msg::News(News::Placed {
        asked: path().to_path_buf(),
        at: at.clone(),
    }));
    assert_eq!(
        outs,
        vec![Out::Placed {
            asked: path().to_path_buf(),
            at
        }]
    );
}

// COMP-6, WRITE-26: the runtime tells the writes that a write met a backup that waits; the writes
// tell their parent, which gives it to the backups.
#[test]
fn a_write_over_a_backup_that_waits_goes_up_from_the_writes() {
    let mut writes = Writes::default();
    go(&mut writes, "mine", Some("old"));
    let outs = writes.update(Msg::News(News::Waits {
        path: path().to_path_buf(),
    }));
    assert_eq!(outs, vec![Out::BackupWaits(path().to_path_buf())]);
}

#[test]
fn a_load_marks_the_files_of_failed_writes_that_it_saw() {
    // S76-17, S76-22, S76-28, COMP-8: the writes take the whole newest load and mark only their
    // failed texts: a file that the load saw is there, a file that it names as gone is not, and a
    // file that it could not look at keeps its mark; a path with no failed write gets nothing.
    let mut writes = Writes::default();
    go(&mut writes, "F1\n", Some("O\n"));
    writes.failed(path(), 0);
    writes.ended(path(), 1);
    let gone = |w: &Writes| w.unsaved().map(|(_, _, gone)| gone).collect::<Vec<_>>();
    let other = PathBuf::from("/r/docs/b.md");
    let saw = |there: &[&Path], gone: &[&Path]| Msg::Saw {
        there: there.iter().map(|p| p.to_path_buf()).collect(),
        gone: gone.iter().map(|p| p.to_path_buf()).collect(),
    };
    assert_eq!(writes.update(saw(&[], &[path(), &other])), []);
    assert_eq!(gone(&writes), [true]);
    writes.update(saw(&[], &[]));
    assert_eq!(gone(&writes), [true], "not looked at: the mark stays");
    writes.update(saw(&[path()], &[]));
    assert_eq!(gone(&writes), [false]);
    assert!(!writes.waits(&other));
}

#[test]
fn the_write_of_a_new_note_whose_write_failed_is_new_again() {
    // S76-18, COMP-8: a new note whose write failed still has no file, so the next write of its
    // text is of a new note, as its base tells; a text on a file is not.
    let mut writes = Writes::default();
    let first = writes.ask(path(), "N1\n".into(), None);
    writes.sent(path());
    writes.failed(path(), 0);
    writes.ended(path(), 1);
    assert!(!first.new, "the first write");
    assert!(writes.ask(path(), "N2\n".into(), None).new, "no file yet");
    let mut writes = Writes::default();
    go(&mut writes, "F1\n", Some("O\n"));
    writes.failed(path(), 0);
    writes.ended(path(), 1);
    assert!(
        !writes.ask(path(), "F2\n".into(), None).new,
        "the file is there"
    );
}

#[test]
fn a_text_apart_from_the_chosen_version_waits_for_a_new_backup() {
    // S74-14, COMP-8: after the choice of a backup that was there, the writes decide on their own
    // text: a text that the chosen file does not hold waits for a new backup, held; the chosen
    // text itself releases the path.
    let mut writes = Writes::default();
    go(&mut writes, "mine\n", Some("O\n"));
    let apart = |chosen: &str| Msg::Apart {
        path: path().to_path_buf(),
        chosen: Some(chosen.into()),
    };
    assert_eq!(
        writes.update(apart("theirs\n")),
        [Out::Apart("mine\n".into())]
    );
    assert_eq!(writes.held_paths().count(), 1, "held for the new backup");
    let mut writes = Writes::default();
    go(&mut writes, "mine\n", Some("O\n"));
    assert_eq!(
        writes.update(apart("mine\n")),
        [Out::Settled(path().to_path_buf())],
        "the path is free"
    );
    assert_eq!(writes.held_paths().count(), 0);
}

// WRITE-13, COMP-3, COMP-7: at the end of each step of the group, the writes tell the paths whose
// write waits, sorted, when they changed since the writes told them last: a write that starts, a
// failed one that still waits, and a write that ends.
#[test]
fn the_writes_tell_each_change_of_the_paths_that_wait() {
    let mut writes = Writes::default();
    assert_eq!(writes.update(Msg::Settle), [], "none waits, as told");
    let b = PathBuf::from("/r/docs/b.md");
    go(&mut writes, "one", None);
    writes.ask(&b, "two".into(), None);
    assert_eq!(
        writes.update(Msg::Settle),
        [Out::Waiting(vec![path().to_path_buf(), b.clone()])]
    );
    assert_eq!(writes.update(Msg::Settle), [], "no change since");
    let failed = News::Written {
        path: b.clone(),
        result: Err("no room".into()),
        request: 0,
    };
    writes.update(Msg::News(failed));
    assert_eq!(writes.update(Msg::Settle), [], "a failed write still waits");
    let written = News::Written {
        path: path().to_path_buf(),
        result: Ok("one".into()),
        request: 0,
    };
    writes.update(Msg::News(written));
    assert_eq!(writes.update(Msg::Settle), [Out::Waiting(vec![b])]);
}

// WRITE-3, S74-20, COMP-3: a backup that holds the writes of a file tells the text of zendo that it
// holds; the writes hold the file, and mark the text that waits as not saved when the backup does
// not hold it.
#[test]
fn a_held_text_that_the_backup_does_not_hold_is_not_saved() {
    let held = |zendo: Option<&str>| Msg::Held {
        path: path().to_path_buf(),
        zendo: zendo.map(str::to_string),
    };
    let lost = [Out::NotWritten(path().to_path_buf())];
    let mut writes = Writes::default();
    assert_eq!(writes.update(held(None)), [], "no text waits");
    assert!(writes.held_paths().any(|held| held == path()));
    let mut writes = Writes::default();
    go(&mut writes, "mine", Some("old"));
    assert_eq!(writes.update(held(Some("mine"))), [], "the backup holds it");
    assert!(writes.held_paths().any(|held| held == path()));
    assert_eq!(writes.update(held(None)), lost, "a backup not of zendo");
    assert_eq!(writes.update(held(Some("other"))), lost);
}

// WRITE-7, S74-26, COMP-3: a command of a backup failed, which tells the text of zendo that the
// backup holds: the writes tell the failure on only for a held text in no file that kept a quit
// once.
#[test]
fn a_failed_backup_is_told_for_a_held_text_in_no_file_that_kept_a_quit() {
    let failed = |zendo: Option<&str>| Msg::BackupFailed {
        path: path().to_path_buf(),
        zendo: zendo.map(str::to_string),
    };
    let told = [Out::BackupFailed(path().to_path_buf())];
    let mut writes = Writes::default();
    go(&mut writes, "mine", Some("old"));
    writes.update(Msg::ExitStopped(path().to_path_buf()));
    assert_eq!(writes.update(failed(None)), [], "the writes are not held");
    let held = Msg::Held {
        path: path().to_path_buf(),
        zendo: None,
    };
    writes.update(held);
    assert_eq!(
        writes.update(failed(Some("mine"))),
        [],
        "the backup holds it"
    );
    assert_eq!(writes.update(failed(None)), told);
    let mut writes = Writes::default();
    go(&mut writes, "mine", Some("old"));
    writes.update(Msg::Held {
        path: path().to_path_buf(),
        zendo: None,
    });
    assert_eq!(writes.update(failed(None)), [], "no quit stayed for it");
}

// WRITE-31, S75-12, COMP-3: the writes tell when the writes of a path stop running after a message
// that can end them, so the loads of its writes go: the last write that ends, and the end of the
// requests of a failed one;
// a message that leaves no running write behind it, or a write that still runs, tells nothing.
#[test]
fn the_writes_tell_when_the_writes_of_a_path_stop_running() {
    let settled = Out::Settled(path().to_path_buf());
    let written = |text: &str| {
        Msg::News(News::Written {
            path: path().to_path_buf(),
            result: Ok(text.into()),
            request: 0,
        })
    };
    let mut writes = Writes::default();
    let hold = Msg::Hold {
        path: path().to_path_buf(),
        text: None,
        disk: None,
    };
    assert_eq!(writes.update(hold), [], "no write ran");
    let mut writes = Writes::default();
    go(&mut writes, "one", None);
    go(&mut writes, "two", None);
    let outs = writes.update(written("one"));
    assert!(!outs.contains(&settled), "the second write runs: {outs:?}");
    let outs = writes.update(written("two"));
    assert_eq!(outs.last(), Some(&settled), "{outs:?}");
    go(&mut writes, "three", None);
    let failed = Msg::News(News::Written {
        path: path().to_path_buf(),
        result: Err("no room".into()),
        request: 0,
    });
    let outs = writes.update(failed);
    assert!(!outs.contains(&settled), "a request is out: {outs:?}");
    let ended = Msg::News(News::Ended {
        path: path().to_path_buf(),
        done: 3,
    });
    let outs = writes.update(ended);
    assert_eq!(
        outs.last(),
        Some(&settled),
        "the failed write ended: {outs:?}"
    );
}

// S74-3, S74-17, COMP-3, COMP-4: the writes take the choice of a version of a backup: with no text
// that waits, the editors take the chosen file; the text that waits goes on the chosen file when it
// was made on it, with its edits moved onto it, or meets it and waits for a new backup.
#[test]
fn the_writes_take_the_choice_of_a_version() {
    let a = path().to_path_buf();
    let chosen = |chosen: &str, zendo: Option<&str>| Msg::Chosen {
        path: a.clone(),
        chosen: Some(chosen.into()),
        zendo: zendo.map(str::to_string),
        typed: None,
    };
    let take = |text: &str| Out::Take {
        path: a.clone(),
        text: text.into(),
    };
    let mut writes = Writes::default();
    assert_eq!(writes.update(chosen("theirs\n", None)), [take("theirs\n")]);
    // Made on the text of zendo in the backup, which the user chose: it goes on that file.
    go(&mut writes, "zendo\nmore\n", Some("old\n"));
    let outs = writes.update(chosen("zendo\n", Some("zendo\n")));
    assert!(
        matches!(&outs[..], [Out::HasText { body, .. }, Out::Again { body: w, base: Some(b) }]
            if body.as_ref() == "zendo\nmore\n" && w.as_ref() == "zendo\nmore\n" && b.as_ref() == "zendo\n"),
        "{outs:?}"
    );
    // Made on the text of zendo, and the user chose the file: the edits go onto it.
    let mut writes = Writes::default();
    go(&mut writes, "a\nb\nmine\n", Some("old\n"));
    let outs = writes.update(chosen("theirs\na\nb\n", Some("a\nb\n")));
    assert!(
        matches!(&outs[..], [Out::Take { text, .. }, Out::HasText { .. }, Out::Again { .. }, Out::Flash(_)]
            if text == "theirs\na\nb\nmine\n"),
        "{outs:?}"
    );
    // Edits that meet the chosen version wait for a new backup.
    let mut writes = Writes::default();
    go(&mut writes, "a\nmine\n", Some("old\n"));
    let outs = writes.update(chosen("a\ntheirs\n", Some("a\nzendo\n")));
    assert!(
        matches!(&outs[..], [Out::KeepBoth { own, .. }, Out::Flash(_)] if own == "a\nmine\n"),
        "{outs:?}"
    );
    assert!(writes.held_paths().any(|held| *held == a));
}
