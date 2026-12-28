//! The editor of the note pane and the float without an app (COMP-4).
use super::{Cmd, Key, Mode, Msg, News, Out, Writer, update};
use crate::core::shared as core_shared;
use crate::core::times;
use crate::text::counts;
use crate::text::editor::DateFormat;
use crate::text::editor::SPARE_FROM;
use crate::text::memo;
use crate::text::shared;
use std::path::PathBuf;
use std::time::Duration;

fn writer(text: &str) -> Writer {
    let mut w = Writer::default();
    w.editor_mut().set_text(text);
    w
}

// COMP-4, NOTE-29, TEXT-15, MSG-3 (#302): a key types its char; in prose `//` becomes the date of
// the time of the update and a long line breaks at a word; a move does not change the text.
#[test]
fn the_editor_types_and_moves() {
    let mut w = writer("");
    let day = times::noon(chrono::NaiveDate::from_ymd_opt(2026, 12, 2).expect("a date"));
    let ty = |c| {
        Msg::Key(Key::Char {
            c,
            width: 80,
            dates: DateFormat::default(),
        })
    };
    let narrow = Msg::Key(Key::Char {
        c: 'x',
        width: 4,
        dates: DateFormat::default(),
    });
    assert_eq!(update(&mut w, ty('a'), day), [Out::Edited]);
    update(&mut w, ty(' '), day);
    update(&mut w, ty('/'), day);
    update(&mut w, ty('/'), day);
    assert!(
        w.editor().text().starts_with("a 2026-12-02"),
        "the date of the update: {}",
        w.editor().text()
    );
    assert_eq!(update(&mut w, Msg::Left, times::now()), []);
    assert_eq!(update(&mut w, Msg::Newline, times::now()), [Out::Edited]);
    assert_eq!(
        update(&mut w, Msg::Backspace, times::now()),
        [Out::Edited],
        "a delete is an edit"
    );
    update(&mut w, Msg::Newline, times::now());
    for c in "one two".chars() {
        update(&mut w, ty(c), times::now());
    }
    update(&mut w, narrow, times::now());
    assert!(
        w.editor().row >= 2,
        "a long line of prose breaks at a word (NOTE-29): {:?}",
        w.editor().lines
    );
    w.editor_mut().anchor = Some((0, 0));
    update(&mut w, Msg::Left, times::now());
    assert_eq!(
        w.editor().anchor,
        None,
        "a move in the line drops the selection"
    );
    assert_eq!(
        update(
            &mut w,
            Msg::Place {
                row: 0,
                col: 1,
                want_x: 1
            },
            times::now()
        ),
        []
    );
    assert_eq!(
        (w.editor().row, w.editor().col, w.editor().want_x),
        (0, 1, Some(1))
    );
}

// COMP-4, NOTE-19: a copy gives the selected text to the parent; an action that is no shared edit
// goes back.
#[test]
fn the_editor_copies_and_gives_back_other_actions() {
    let mut w = writer("one two");
    w.editor_mut().anchor = Some((0, 0));
    w.editor_mut().col = 3;
    assert_eq!(
        update(&mut w, Msg::Rich("copy"), times::now()),
        [Out::Copy("one".into())]
    );
    assert_eq!(
        update(&mut w, Msg::Rich("no_such_action"), times::now()),
        [Out::Unused]
    );
    assert_eq!(
        update(&mut w, Msg::Rich("cut"), times::now()),
        [Out::Copy("one".into()), Out::Edited]
    );
    assert_eq!(w.editor().text(), " two");
}

// COMP-4, ACTIVE-2, FLOAT-1, FLOAT-3: the mode and the float change by messages; while the float
// is open, the edits go to its editor, and the note pane behind it keeps its text.
#[test]
fn the_float_takes_the_edits_while_it_is_open() {
    let mut w = writer("behind");
    update(&mut w, Msg::OpenFloat { error: None }, times::now());
    update(&mut w, Msg::Mode(Mode::Write), times::now());
    assert!(w.float().is_some() && w.mode() == Mode::Write);
    update(&mut w, Msg::TypeStr("new".into()), times::now());
    assert!(w.editor().text().contains("new"));
    update(&mut w, Msg::CloseFloat, times::now());
    assert_eq!(w.editor().text(), "behind", "the note pane kept its text");
}

// COMP-4, FLOAT-18, TEXT-14: a title line that comes at the top keeps the cursor on its
// char; a line that changes marks the text as changed; the cursor stays in the text.
#[test]
fn a_new_title_keeps_the_cursor_on_its_char() {
    let mut w = writer("one\ntwo");
    update(&mut w, Msg::Cursor { row: 9, col: 9 }, times::now());
    assert_eq!((w.editor().row, w.editor().col), (1, 3), "kept in the text");
    update(
        &mut w,
        Msg::Retitle("# Title\n\none\ntwo".into()),
        times::now(),
    );
    assert_eq!((w.editor().row, w.editor().col), (3, 3));
    w.editor_mut().dirty = false;
    update(
        &mut w,
        Msg::Line {
            row: 2,
            text: "ONE".into(),
        },
        times::now(),
    );
    assert!(w.editor().dirty && w.editor().lines[2] == "ONE");
}

// COMP-4: write mode on a document starts with no save of this run.
#[test]
fn write_mode_starts_with_no_save() {
    let mut w = writer("text");
    update(
        &mut w,
        Msg::Saved {
            path: "/r/a.md".into(),
        },
        times::now(),
    );
    assert!(w.saved_at().is_some());
    update(&mut w, Msg::NotSaved, times::now());
    assert!(w.saved_at().is_none());
}

// MSG-3, COMP-4 (#302): the editor takes the time of the message of the root as a parameter of its
// update, and each part the form that it needs: a touch the instant, a save and a float the local
// time; its messages hold no time.
#[test]
fn the_editor_takes_the_time_of_its_update() {
    let mut w = writer("text");
    let now = times::now();
    let at = core_shared::At {
        instant: now.instant + Duration::from_secs(7),
        local: now.local - chrono::Duration::days(3),
    };
    assert_eq!(update(&mut w, Msg::Touch, at), []);
    assert_eq!(
        w.last_edit(),
        Some(at.instant),
        "the touch is of the instant"
    );
    update(
        &mut w,
        Msg::Saved {
            path: "/r/a.md".into(),
        },
        at,
    );
    assert_eq!(
        w.saved_at(),
        Some(at.local),
        "the save is of the local time"
    );
    update(&mut w, Msg::OpenFloat { error: None }, at);
    assert_eq!(
        w.float().map(|f| f.opened),
        Some(at.local),
        "the float opens at the local time"
    );
}

// DOC-1, COMP-4: the editor alone: a typed char changes its text and gives it a new version, and a
// move changes neither.
#[test]
fn a_typed_char_changes_the_text_and_its_version() {
    let mut w = Writer::default();
    update(
        &mut w,
        Msg::StartOn {
            text: "# A\n\nText.".into(),
            path: "/r/a.md".into(),
        },
        times::now(),
    );
    update(&mut w, Msg::Mode(Mode::Write), times::now());
    let (text, before) = (w.editor().text(), w.editor().version());
    let ty = Msg::Key(Key::Char {
        c: 'x',
        width: 80,
        dates: DateFormat::default(),
    });
    assert_eq!(update(&mut w, ty, times::now()), [Out::Edited]);
    assert!(
        w.editor().text().contains('x') && w.editor().version() > before,
        "{:?}",
        w.editor().text()
    );
    let (text_after, version) = (w.editor().text(), w.editor().version());
    assert_ne!(text_after, text);
    let moved = update(&mut w, Msg::Left, times::now());
    assert!(moved.is_empty(), "a move tells nothing: {moved:?}");
    assert_eq!(
        (w.editor().text(), w.editor().version()),
        (text_after, version),
        "a move changes neither"
    );
}

// DOC-1: a new text in the note pane goes on from the version of the one before, so a version names
// one text of the pane (the review of 6.1, D1-4).
#[test]
fn a_new_text_goes_on_from_the_version_before() {
    let mut w = Writer::default();
    update(
        &mut w,
        Msg::StartOn {
            text: "# A\n\none".into(),
            path: "/r/a.md".into(),
        },
        times::now(),
    );
    update(&mut w, Msg::TypeStr("x".into()), times::now());
    let before = w.editor().version();
    update(
        &mut w,
        Msg::StartOn {
            text: "# B".into(),
            path: "/r/b.md".into(),
        },
        times::now(),
    );
    assert!(
        w.editor().version() > before,
        "{} after {before}",
        w.editor().version()
    );
    let before = w.editor().version();
    update(&mut w, Msg::StartNew, times::now());
    assert!(w.editor().version() > before);
}

// DOC-1, UNDO-6, BUDGET-1 (A6R-11): however write mode ends, the note pane holds its text as a save
// leaves it, with the end trimmed and the cursor in it. No line is hashed for the key of read mode:
// a text that write mode did not change keeps the hash of before, and an edited text is keyed by
// its version.
#[test]
fn the_end_of_write_mode_holds_the_saved_text() {
    let mut w = Writer::default();
    update(
        &mut w,
        Msg::Hold {
            path: "/r/a.md".into(),
            text: "# A\n\ntext".into(),
        },
        times::now(),
    );
    let held = w.held_hash().expect("the hash of the held text");
    update(&mut w, Msg::StartHeld, times::now());
    update(&mut w, Msg::Mode(Mode::Write), times::now());
    update(&mut w, Msg::Mode(Mode::Read), times::now());
    assert_eq!(w.held_hash(), Some(held), "the same text keeps its hash");
    update(&mut w, Msg::StartHeld, times::now());
    update(&mut w, Msg::Mode(Mode::Write), times::now());
    update(&mut w, Msg::Cursor { row: 2, col: 4 }, times::now());
    update(&mut w, Msg::TypeStr("x \n\n".into()), times::now());
    let hashed = counts::lines_hashed();
    update(&mut w, Msg::Mode(Mode::Read), times::now());
    assert_eq!(w.editor().text(), "# A\n\ntextx", "the end is trimmed");
    assert!(
        w.editor().row < w.editor().lines.len(),
        "the cursor is in the text"
    );
    assert_eq!(counts::lines_hashed(), hashed, "no line is hashed");
    assert_eq!(
        w.held_hash(),
        None,
        "the edited text is keyed by its version"
    );
}

// DOC-2, BUDGET-1 (D27-4): a start on a text other than the held one, as after a change outside
// that read mode has not held yet, takes no hash of the held text: the key of read mode is not the
// key of the text of before, so the read view shows the rows of the new lines; the same text keeps
// its hash.
#[test]
fn a_start_on_another_text_keeps_no_hash_of_the_held_one() {
    let mut w = Writer::default();
    update(
        &mut w,
        Msg::Hold {
            path: "/r/a.md".into(),
            text: "# A\n\none".into(),
        },
        times::now(),
    );
    let held = w.held_hash().expect("the key of the held text");
    update(
        &mut w,
        Msg::StartOn {
            text: "# A\n\none".into(),
            path: "/r/a.md".into(),
        },
        times::now(),
    );
    assert_eq!(w.held_hash(), Some(held), "the same text keeps its hash");
    update(
        &mut w,
        Msg::StartOn {
            text: "# A\n\ntwo".into(),
            path: "/r/a.md".into(),
        },
        times::now(),
    );
    let now = w.held_hash();
    assert!(
        now.is_none_or(|h| h == memo::stamp_lines(&w.editor().lines)),
        "no hash, or the hash of the new lines"
    );
    assert_ne!(now, Some(held), "not the hash of the text of before");
}

// BUDGET-1, DOC-1 (A6R-20): a hold of the text that the note pane holds already, as the load of a
// save brings it after write mode, hashes no line and keeps the version: the key of read mode stays
// the key of that version.
#[test]
fn a_hold_of_the_same_text_hashes_nothing() {
    let mut w = Writer::default();
    update(
        &mut w,
        Msg::Hold {
            path: "/r/a.md".into(),
            text: "# A\n\ntext".into(),
        },
        times::now(),
    );
    update(&mut w, Msg::StartHeld, times::now());
    update(&mut w, Msg::Mode(Mode::Write), times::now());
    update(&mut w, Msg::Cursor { row: 2, col: 4 }, times::now());
    update(&mut w, Msg::TypeStr("x".into()), times::now());
    update(&mut w, Msg::Mode(Mode::Read), times::now());
    let (version, hashed) = (w.editor().version(), counts::lines_hashed());
    update(
        &mut w,
        Msg::Hold {
            path: "/r/a.md".into(),
            text: "# A\n\ntextx".into(),
        },
        times::now(),
    );
    assert_eq!(counts::lines_hashed(), hashed, "no line is hashed");
    assert_eq!(w.editor().version(), version, "the version stays");
    assert_eq!(w.held_hash(), None, "the text is keyed by its version");
}

/// A text of `SPARE_FROM` bytes or more: the first save of its document wants room.
fn large() -> String {
    "a line of the note\n".repeat(SPARE_FROM / 19 + 1)
}

/// The room that the editor asks for in `outs`.
fn room_asked(outs: &[Out]) -> Option<usize> {
    outs.iter().find_map(|o| {
        if let Out::Do(Cmd::Spare { bytes }) = o {
            Some(*bytes)
        } else {
            None
        }
    })
}

// BUDGET-1 (A6R-42), COMP-6: write mode that starts on a large document asks for the room of its
// first save, which the runtime makes off the loop; the editor takes the room that comes back. A
// small document asks for none.
#[test]
fn write_mode_on_a_large_document_asks_for_room() {
    let mut w = Writer::default();
    assert_eq!(
        room_asked(&update(
            &mut w,
            Msg::StartOn {
                text: "# A\n\none".into(),
                path: "/r/a.md".into()
            },
            times::now()
        )),
        None,
        "a small document"
    );
    let text = large();
    let bytes = room_asked(&update(
        &mut w,
        Msg::StartOn {
            text: text.clone(),
            path: "/r/b.md".into(),
        },
        times::now(),
    ))
    .expect("room for the first save");
    assert!(bytes > text.len(), "room for {bytes} bytes");
    assert_eq!(
        update(
            &mut w,
            Msg::News(News::Spare(shared::spare(bytes))),
            times::now()
        ),
        []
    );
    assert_eq!(w.editor().spare_wanted(), None, "the editor keeps the room");
}

// BUDGET-1 (A6R-42), DOC-1: write mode on the large text that the note pane holds asks for the room
// of its first save too.
#[test]
fn write_mode_on_the_held_text_asks_for_room() {
    let mut w = Writer::default();
    update(
        &mut w,
        Msg::Hold {
            path: "/r/a.md".into(),
            text: large(),
        },
        times::now(),
    );
    assert!(
        room_asked(&update(&mut w, Msg::StartHeld, times::now())).is_some(),
        "room for the first save"
    );
}

// CORE-3, COMP-3 (decision D3 of #188): the runtime asks for a save as the save key does; the
// editor tells its parent, which writes the text, and its text does not change.
#[test]
fn a_save_goes_to_the_parent() {
    let mut w = writer("a note\n");
    assert_eq!(update(&mut w, Msg::Save, times::now()), [Out::Save]);
    assert_eq!(w.editor().text(), "a note\n");
}

// CORE-3, COMP-3 (decision D3 of #188): a test asks for a new note in the note pane, as
// `write` asks for it where no note shows; the editor tells its parent, which starts write mode,
// and its text does not change.
#[test]
fn a_new_note_goes_to_the_parent() {
    let mut w = writer("a note\n");
    assert_eq!(update(&mut w, Msg::WriteNew, times::now()), [Out::WriteNew]);
    assert_eq!(w.editor().text(), "a note\n");
}

// COMP-4, UNDO-4, UNDO-6: the editor alone asks for the stored history of its document, and
// changes nothing of its own.
#[test]
fn the_editor_asks_for_the_history_of_its_document() {
    let mut w = writer("note");
    let out = update(
        &mut w,
        Msg::ResumeLog {
            rel: "docs/a.md".into(),
        },
        times::now(),
    );
    assert_eq!(
        out,
        [Out::ResumeLog {
            rel: "docs/a.md".into()
        }]
    );
    assert_eq!(w.editor().text(), "note");
}

// UNDO-12, UNDO-16: a step that waited for the save before it: the undo of a change from outside
// opens the question and changes nothing; an undo with no change from outside next asks nothing.
#[test]
fn an_undo_after_a_write_asks_before_a_change_from_outside() {
    use crate::core::shared::AfterWrite;
    let mut w = writer("one");
    let at = times::now();
    let path = PathBuf::from("/r/a.md");
    let start = Msg::StartOn {
        text: "one".into(),
        path: path.clone(),
    };
    update(&mut w, start, at);
    update(&mut w, Msg::Mode(Mode::Write), at);
    assert!(!w.undoes_external());
    update(&mut w, Msg::AfterWrite(AfterWrite::Undo), at);
    assert!(!w.asks_external(), "no change from outside: no question");
    let theirs = Msg::External {
        path,
        text: "one\ntheirs".into(),
    };
    update(&mut w, theirs, at);
    assert!(w.undoes_external());
    assert!(update(&mut w, Msg::AfterWrite(AfterWrite::Undo), at).is_empty());
    assert!(w.asks_external(), "the question opens");
    assert_eq!(w.edit_text(), "one\ntheirs", "nothing changes before");
}

// DOC-12: a file that opens ends write mode: the editor in front that writes asks for its save
// first; in read mode it asks for nothing.
#[test]
fn a_file_that_opens_ends_write_mode_after_a_save() {
    let mut w = writer("one");
    let at = times::now();
    assert!(update(&mut w, Msg::Leave, at).is_empty(), "read mode");
    update(&mut w, Msg::Mode(Mode::Write), at);
    assert_eq!(update(&mut w, Msg::Leave, at), [Out::Leave]);
}

// WORK-13, seam 3: a job of the agent saves nothing in read mode, and the typed text of the
// editor in front in write mode.
#[test]
fn a_job_saves_the_typed_text_of_write_mode() {
    let mut w = writer("one");
    let at = times::now();
    assert!(update(&mut w, Msg::SaveDirty, at).is_empty(), "read mode");
    update(&mut w, Msg::Mode(Mode::Write), at);
    let typed = Msg::Key(Key::Char {
        c: 'x',
        width: 80,
        dates: DateFormat::default(),
    });
    update(&mut w, typed, at);
    assert_eq!(update(&mut w, Msg::SaveDirty, at), [Out::Save]);
}

// CLAUDE-26, FLOAT-3, FLOAT-10, seam 1: the chat that opens beside the note pane keeps write mode
// and read mode; a float in front keeps the keys.
#[test]
fn the_chat_beside_keeps_the_mode_and_the_float_keeps_the_keys() {
    let mut w = writer("one");
    let at = times::now();
    assert!(update(&mut w, Msg::Behind, at).is_empty(), "read mode");
    assert_eq!(w.mode(), Mode::Read);
    update(&mut w, Msg::Mode(Mode::Write), at);
    assert!(update(&mut w, Msg::Behind, at).is_empty(), "write mode");
    assert_eq!(w.mode(), Mode::Write, "write mode stays");
    update(&mut w, Msg::OpenFloat { error: None }, at);
    assert_eq!(update(&mut w, Msg::Behind, at), [Out::KeepsKeys]);
    assert!(w.float().is_some(), "the float stays");
}

// NAV-2, TABS-16, seam 4: a place that opens ends write mode as `done` does; in read mode it asks
// for nothing.
#[test]
fn a_place_that_opens_ends_write_mode() {
    let mut w = writer("one");
    let at = times::now();
    assert!(update(&mut w, Msg::Finish, at).is_empty(), "read mode");
    update(&mut w, Msg::Mode(Mode::Write), at);
    assert_eq!(update(&mut w, Msg::Finish, at), [Out::Finish]);
}

// WRITE-7 (S76-9), seam 7: the quit saves the editor in front only in write mode.
#[test]
fn the_quit_saves_only_the_editor_that_writes() {
    let mut w = writer("one");
    let at = times::now();
    assert!(update(&mut w, Msg::SaveWriting, at).is_empty(), "read mode");
    update(&mut w, Msg::Mode(Mode::Write), at);
    assert_eq!(update(&mut w, Msg::SaveWriting, at), [Out::Save]);
}

// TEXT-15: the editor knows by the file of its text whether it is prose: in prose a new line goes
// on with the list and `//` becomes the date; in code a new line keeps the indent and `//` stays.
#[test]
fn the_file_of_the_text_tells_the_editor_whether_it_is_prose() {
    for (path, prose) in [("/r/a.md", true), ("/r/a.rs", false)] {
        let mut w = Writer::default();
        let start = Msg::StartOn {
            text: "- item".into(),
            path: path.into(),
        };
        update(&mut w, start, times::now());
        update(&mut w, Msg::Mode(Mode::Write), times::now());
        update(&mut w, Msg::Cursor { row: 0, col: 6 }, times::now());
        update(&mut w, Msg::Newline, times::now());
        assert_eq!(
            w.editor().text().contains("\n- "),
            prose,
            "{path}: the list"
        );
        for c in ['/', '/'] {
            let dates = DateFormat::default();
            update(
                &mut w,
                Msg::Key(Key::Char {
                    c,
                    width: 80,
                    dates,
                }),
                times::now(),
            );
        }
        assert_eq!(!w.editor().text().contains("//"), prose, "{path}: the date");
    }
}

// NOTE-53, COMP-4: a document with no edit since its read or its last save gives no text to save,
// so write mode that ends writes nothing; an edit, a failed write and a new note each give it.
#[test]
fn a_document_with_no_edit_gives_no_text_to_save() {
    let mut w = Writer::default();
    let at = times::now();
    let path = PathBuf::from("/r/a.md");
    let start = Msg::StartOn {
        text: "# A\n\none".into(),
        path: path.clone(),
    };
    update(&mut w, start, at);
    update(&mut w, Msg::Mode(Mode::Write), at);
    let gives = |w: &mut Writer| {
        let outs = update(w, Msg::SaveText, times::now());
        outs.iter().any(|o| matches!(o, Out::SaveText(_)))
    };
    assert!(!gives(&mut w), "no edit since the read");
    let typed = Msg::Key(Key::Char {
        c: 'x',
        width: 80,
        dates: DateFormat::default(),
    });
    update(&mut w, typed, at);
    assert!(gives(&mut w), "an edit");
    update(&mut w, Msg::Saved { path: path.clone() }, at);
    assert!(!gives(&mut w), "no edit since the save");
    update(&mut w, Msg::NotWritten(path), at);
    assert!(gives(&mut w), "the write failed: the text is not on disk");
    let mut new = Writer::default();
    update(&mut new, Msg::StartNew, at);
    update(&mut new, Msg::Mode(Mode::Write), at);
    assert!(gives(&mut new), "a new note has no file yet");
}

// NOTE-53: write mode that ends with nothing written keeps the text as its file has it, with the
// spaces at its end; a text that a save wrote loses them, as its save did.
#[test]
fn write_mode_with_nothing_written_keeps_the_spaces_at_the_end() {
    let at = times::now();
    let path = PathBuf::from("/r/a.md");
    let mut w = Writer::default();
    let start = Msg::StartOn {
        text: "# A\n\none  ".into(),
        path: path.clone(),
    };
    update(&mut w, start, at);
    update(&mut w, Msg::Mode(Mode::Write), at);
    update(&mut w, Msg::Mode(Mode::Read), at);
    assert_eq!(w.edit_text(), "# A\n\none  ", "nothing written");
    let mut saved = Writer::default();
    let start = Msg::StartOn {
        text: "# A\n\none".into(),
        path: path.clone(),
    };
    update(&mut saved, start, at);
    update(&mut saved, Msg::Mode(Mode::Write), at);
    update(&mut saved, Msg::Cursor { row: 2, col: 3 }, at);
    let space = Msg::Key(Key::Char {
        c: ' ',
        width: 80,
        dates: DateFormat::default(),
    });
    update(&mut saved, space, at);
    let outs = update(&mut saved, Msg::SaveText, at);
    let Some(Out::SaveText((body, whole))) = outs.into_iter().next() else {
        panic!("a text to save");
    };
    let text = body.start(body.len() - 1);
    update(&mut saved, Msg::Flush { text, whole }, at);
    update(&mut saved, Msg::Saved { path }, at);
    update(&mut saved, Msg::Mode(Mode::Read), at);
    assert_eq!(saved.edit_text(), "# A\n\none", "the save trimmed the end");
}
