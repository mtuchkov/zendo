//! The acts that the root asks of the docs group, which the group decides with its own facts
//! (ADR 0048, rule 2; COMP-4): a model and a message, and its model and its out-messages.
use super::Wish;
use crate::core::docs::navigation::{self, library};
use crate::core::docs::storage::logs;
use crate::core::docs::{Docs, Msg, News, Out};
use crate::core::shared::disk::Seen;
use crate::core::shared::edit_mode::Mode;
use crate::core::shared::library_io::Out as LibraryOut;
use crate::core::shared::writes_io;
use crate::core::shared::{AfterWrite, Place};
use crate::core::times;
use crate::text::{loglet::Loglet, ot};
use std::path::PathBuf;
use std::time::Duration;
use zendo_test_support::testing;

/// The group of the repository `/r`.
fn group() -> Docs {
    Docs::of("/r".into(), "/r/docs/notes".into(), times::now())
}

/// The act `wish` at the time of the tests.
fn wish(d: &mut Docs, wish: Wish) -> Vec<Out> {
    d.update(Msg::Wish(wish), times::now())
}

/// The group with the editor in front on `text` of `path`, in write mode when `write`.
fn editing(path: &str, text: &str, write: bool) -> Docs {
    let mut d = group();
    let at = times::now();
    d.update(Msg::editor_start_on(text.into(), PathBuf::from(path)), at);
    if write {
        d.update(Msg::editor_mode(Mode::Write), at);
    }
    d
}

// UNDO-4, UNDO-6: the editor in front resumes the stored history of its document, which the group
// names in the repository; a new note with no file resumes nothing.
#[test]
fn the_group_resumes_the_history_of_the_document_of_its_editor() {
    let mut d = editing("/r/docs/a.md", "theirs note mine", false);
    let mut log = Loglet::default();
    log.record(ot::Op::diff("note", "note mine"));
    let kept = logs::Kept {
        log,
        text: "note mine".into(),
    };
    let put = logs::Msg::Put {
        rel: "docs/a.md".into(),
        kept,
    };
    d.update(Msg::Logs(put), times::now());
    wish(&mut d, Wish::ResumeLog);
    assert!(d.edit_external_next(), "the history of docs/a.md");
    let mut new = group();
    new.update(Msg::editor_start_new(), times::now());
    assert!(wish(&mut new, Wish::ResumeLog).is_empty());
}

// UNDO-12: a step waits for the writes of the document of the editor in front; a new note with no
// file has none.
#[test]
fn a_step_waits_for_the_writes_of_the_document_of_the_editor() {
    let mut d = editing("/r/docs/a.md", "one", true);
    let write = Msg::Write {
        path: "/r/docs/a.md".into(),
        body: "two\n".into(),
        new: false,
    };
    d.update(write, times::now());
    let outs = wish(&mut d, Wish::WritesThen(AfterWrite::Undo));
    assert!(
        outs.iter().any(|o| matches!(o, Out::WritesWait)),
        "{outs:?}"
    );
    let mut new = group();
    new.update(Msg::editor_start_new(), times::now());
    assert!(wish(&mut new, Wish::WritesThen(AfterWrite::Undo)).is_empty());
}

// NOTE-17: a selection by rows starts at the cursor, and goes on from its anchor.
#[test]
fn a_selection_by_rows_starts_at_the_cursor_and_keeps_its_anchor() {
    let mut d = editing("/r/a.md", "one\ntwo\nthree", true);
    d.update(Msg::editor_cursor(1, 2), times::now());
    wish(&mut d, Wish::Anchor);
    d.update(Msg::editor_cursor(2, 1), times::now());
    assert_eq!(d.edit_anchor(), (1, 2), "the start");
    wish(&mut d, Wish::Anchor);
    assert_eq!(d.edit_anchor(), (1, 2), "the anchor stays");
}

// NOTE-3: write mode with changes saves after the pause since its last edit, not before it, and
// not without changes.
#[test]
fn write_mode_with_changes_saves_after_the_pause() {
    let pause = Duration::from_millis(1500);
    let mut d = editing("/r/a.md", "one", true);
    let t0 = testing::now();
    assert!(wish(&mut d, Wish::Autosave(pause)).is_empty(), "no change");
    d.update(Msg::editor_type_str("x".into()), times::at(t0));
    d.update(Msg::editor_touch(), times::at(t0));
    let soon = d.update(Msg::Wish(Wish::Autosave(pause)), times::at(t0));
    assert!(soon.is_empty(), "{soon:?}");
    let later = t0 + Duration::from_secs(2);
    let due = d.update(Msg::Wish(Wish::Autosave(pause)), times::at(later));
    assert!(matches!(&due[..], [Out::Autosave(Some(_))]), "{due:?}");
}

// DOC-1: a paste goes into write mode; with no write mode and no float it goes nowhere.
#[test]
fn a_paste_goes_into_write_mode_only() {
    let mut d = editing("/r/a.md", "one", false);
    wish(&mut d, Wish::Paste("pasted".into()));
    assert!(!d.edit_text().contains("pasted"), "read mode");
    let mut d = editing("/r/a.md", "one", true);
    wish(&mut d, Wish::Paste("pasted".into()));
    assert!(d.edit_text().contains("pasted"), "write mode");
}

// PANES-15: when the chat takes the screen, write mode stays, and read mode stays read mode.
#[test]
fn write_mode_stays_when_the_chat_takes_the_screen() {
    let mut d = editing("/r/a.md", "one", true);
    wish(&mut d, Wish::ChatShows);
    assert!(d.writing(), "write mode stays");
    let mut d = editing("/r/a.md", "one", false);
    wish(&mut d, Wish::ChatShows);
    assert!(!d.writing(), "read mode");
}

// DOC-32: with no large document on the note pane, `i` starts no write mode of one.
#[test]
fn no_large_document_takes_the_start_of_write_mode() {
    let mut d = group();
    assert!(wish(&mut d, Wish::LargeStart { height: 20 }).is_empty());
}

// ASYNC-4, VIEW-4: the delta wants the diff of the document of the note pane; with none, of no
// path.
#[test]
fn the_delta_wants_the_diff_of_the_document_of_the_note_pane() {
    let mut d = group();
    let outs = wish(&mut d, Wish::WantDiff { key: 7, width: 40 });
    let want = |o: &Out| matches!(o, Out::DiffWanted { path, key: 7, width: 40 } if path.as_os_str().is_empty());
    let wanted: Vec<&Out> = outs
        .iter()
        .filter(|o| matches!(o, Out::DiffWanted { .. }))
        .collect();
    assert!(matches!(&wanted[..], [o] if want(o)), "{outs:?}");
}

// DOC-4 (#290): read → write: the editor cursor goes to the source char of the read cursor, as
// the rows of the key map it.
#[test]
fn the_editor_cursor_takes_the_place_of_the_read_cursor() {
    let mut d = editing("/r/a.md", "one\ntwo\nthree", false);
    d.update(Msg::read_place(1, 2), times::now());
    let want = d.read_to_source(None, d.edit_lines(), d.read_cursor());
    wish(&mut d, Wish::CursorToEditor { key: None });
    assert_eq!(d.edit_cursor(), want);
}

// DOC-22, DOC-23: a click on a row that holds no annotation is no click on one.
#[test]
fn a_click_on_a_row_of_text_is_no_click_on_an_annotation() {
    let mut d = editing("/r/a.md", "one\ntwo", false);
    assert!(wish(&mut d, Wish::ClickRow { key: None, row: 1 }).is_empty());
}

// PANES-42: the soft stop of a key starts at the place of the read cursor before the action of the
// key, which the group marks; the stop takes the mark.
#[test]
fn the_soft_stop_of_a_key_starts_at_the_mark_of_the_group() {
    let mut d = editing("/r/a.md", "one\ntwo\nthree", false);
    d.update(Msg::read_place(1, 1), times::now());
    wish(&mut d, Wish::ReadMark);
    assert_eq!(d.read_mark, Some((1, 1)));
    d.update(Msg::read_place(2, 0), times::now());
    wish(&mut d, Wish::SoftStop("down"));
    assert_eq!(d.read_mark, None, "the stop takes the mark");
    assert_eq!(d.read_cursor(), (2, 0), "no selection: no stop");
}

// A6W-120, DOC-32: with no large document, an open scans nothing again; the words of a refusal of
// an action that needs the whole text come from the library.
#[test]
fn the_acts_of_a_large_document_need_one() {
    let mut d = group();
    let reopen = Wish::LargeReopen("/r/big.log".into());
    assert!(wish(&mut d, reopen).is_empty(), "reopen");
    let refused = wish(&mut d, Wish::LargeRefused("select_down"));
    let words =
        |o: &Out| matches!(o, Out::Flash(w) if w.starts_with("select down does not work here: "));
    assert!(matches!(&refused[..], [o] if words(o)), "{refused:?}");
}

// WRITE-26, WRITE-23, S73-1: a delete or a move of a file that no backup holds goes on: the group tells
// nothing.
#[test]
fn an_op_on_a_file_that_no_backup_holds_goes_on() {
    let mut d = group();
    assert!(wish(&mut d, Wish::HoldsOp("/r/docs/a.md".into())).is_empty());
}

// FILES-58: a move inside the repository reaches the tree by the names in the repository; a move
// out of it does not.
#[test]
fn a_move_outside_the_repository_does_not_reach_the_tree() {
    let mut d = group();
    let out = Wish::TreeMovedHere {
        old: "/elsewhere/a.md".into(),
        target: "/r/docs/a.md".into(),
    };
    assert!(wish(&mut d, out).is_empty());
}

// FLOAT-3, DOC-12: the place of an open waits while the float has the view, and comes once it
// closed.
#[test]
fn the_place_of_an_open_waits_for_the_float() {
    let mut d = group();
    let place = |outs: &[Out]| {
        outs.iter()
            .any(|o| matches!(o, Out::Library(LibraryOut::Place(_))))
    };
    d.update(Msg::library_when_open(Place::Row(3)), times::now());
    d.update(Msg::editor_open_float(None), times::now());
    assert!(
        !place(&wish(&mut d, Wish::TakePlace)),
        "the float has the view"
    );
    d.update(Msg::editor_close_float(), times::now());
    assert!(place(&wish(&mut d, Wish::TakePlace)), "the float closed");
}

/// The document of the active tab of agent session 0.
fn active(d: &Docs) -> Option<String> {
    d.active_tab(0).map(|doc| doc.path.clone())
}

// TABS-3, TABS-4: the document that the note pane shows goes into the active tab; while the screen
// waits for a look to follow the session that the user chose, it shows the document of the session
// that the user left, which goes into no tab.
#[test]
fn a_tab_takes_the_shown_document_unless_the_screen_follows_a_session() {
    let shown = || Wish::TabShown {
        session: 0,
        path: "docs/a.md".into(),
        own_tab: false,
    };
    let mut d = group();
    d.update(Msg::library_follow_at_look(), times::now());
    wish(&mut d, shown());
    assert_eq!(active(&d), None, "the screen follows a session");
    let mut d = group();
    wish(&mut d, shown());
    assert_eq!(active(&d).as_deref(), Some("docs/a.md"));
}

// TABS-4: the file of the chosen tab is there: a file that the last look found missing is read
// again; a file that no look missed asks for nothing.
#[test]
fn a_tab_whose_file_the_look_missed_reads_again() {
    use crate::core::docs::Cmd;
    let path = PathBuf::from("/r/docs/a.md");
    let mut d = group();
    assert!(wish(&mut d, Wish::TabThere(path.clone())).is_empty());
    let seen = Seen {
        number: 1,
        absent: [path.clone()].into(),
        ..Default::default()
    };
    let look = library::Msg::Seen(Box::new(seen));
    d.update(
        Msg::Navigation(navigation::Msg::Library(look)),
        times::now(),
    );
    let load = |o: &Out| matches!(o, Out::Do(Cmd::Library(library::Cmd::LoadNotes { .. })));
    let outs = wish(&mut d, Wish::TabThere(path));
    assert!(outs.iter().any(load), "{outs:?}");
}

/// The notes folder of the scan of the tree that the group asks for, if it asks for one.
fn scan_notes(outs: &[Out]) -> Option<Option<PathBuf>> {
    use crate::core::docs::Cmd;
    use crate::core::shared::tree_io::Cmd as TreeCmd;
    outs.iter().find_map(|o| match o {
        Out::Do(Cmd::Tree(TreeCmd::ScanTree(scan))) => Some(scan.notes.clone()),
        _ => None,
    })
}

// FILES-25, FILES-32: in a repository the tree scans its views with the notes folder outside it;
// outside a repository it scans the notes folder alone.
#[test]
fn the_tree_scans_the_repository_or_the_notes_folder() {
    let scan = || Wish::ScanTree {
        root: "/r".into(),
        notes: Some("/n".into()),
        under: "/r/docs/notes".into(),
        session: 1,
    };
    let mut d = group();
    let outside = wish(&mut d, scan());
    assert_eq!(scan_notes(&outside), Some(None), "{outside:?}");
    let seen = Seen {
        number: 1,
        repo: true,
        ..Default::default()
    };
    let look = library::Msg::Seen(Box::new(seen));
    d.update(
        Msg::Navigation(navigation::Msg::Library(look)),
        times::now(),
    );
    let inside = wish(&mut d, scan());
    assert_eq!(scan_notes(&inside), Some(Some("/n".into())), "{inside:?}");
}

/// The group with the large document `/r/big.md` open in the note pane, 10 lines high.
fn large_shown() -> Docs {
    use crate::core::docs::News;
    let (mut d, path, at) = (group(), PathBuf::from("/r/big.md"), times::now());
    let open = library::Msg::Open { path: path.clone() };
    let asked = d.update(Msg::Navigation(navigation::Msg::Library(open)), at);
    let [Out::Library(LibraryOut::Open { ticket, .. })] = &asked[..] else {
        panic!("an open: {asked:?}")
    };
    let opened = library::News::LargeOpened {
        ticket: *ticket,
        path,
        budget: 1024,
        height: 10,
    };
    d.update(Msg::News(News::Library(opened)), at);
    assert!(d.large_shows(), "the note pane shows the large document");
    d
}

// DOC-32: with a large document on the screen and no held key, write mode starts on it and is
// told; with none, it does not.
#[test]
fn write_mode_starts_on_the_large_document_that_shows() {
    let mut d = large_shown();
    let writes = |outs: &[Out]| outs.iter().any(|o| matches!(o, Out::LargeWrites));
    assert!(writes(&wish(&mut d, Wish::LargeStart { height: 10 })));
    assert!(!writes(&wish(
        &mut group(),
        Wish::LargeStart { height: 10 }
    )));
}

// FLOAT-3, FLOAT-19: `esc` closes the float that is open, and the group tells when it opened, the
// file of its note (none before the first save) and its text; with no float, nothing.
#[test]
fn the_close_of_the_float_tells_its_facts() {
    let mut d = group();
    assert!(wish(&mut d, Wish::CloseFloat).is_empty(), "no float");
    d.update(Msg::editor_open_float(None), times::now());
    let (opened, text) = (d.float_opened().expect("a float"), d.edit_text());
    let outs = wish(&mut d, Wish::CloseFloat);
    let told = |o: &Out| matches!(o, Out::FloatClosed { opened: o2, path: None, text: t } if *o2 == opened && *t == text);
    assert!(outs.iter().any(told), "{outs:?}");
    assert!(!d.float_open(), "the float closed");
}

// FLOAT-8: the float takes the rect that the root gives at each fit, and the group tells it; with
// no float, nothing happens.
#[test]
fn the_float_takes_its_rect_only_while_it_is_open() {
    use crate::core::shared::read_place::Pass;
    use ratatui::layout::Rect;
    let rect = Rect::new(2, 1, 40, 20);
    let mut d = group();
    assert!(wish(&mut d, Wish::FloatRect(rect)).is_empty(), "no float");
    d.update(Msg::editor_open_float(None), times::now());
    let outs = wish(&mut d, Wish::FloatRect(rect));
    assert!(outs.iter().any(|o| matches!(o, Out::FloatFits)), "{outs:?}");
    assert_eq!(d.float_rect_in(Pass::Front), Some(rect));
}

// DOC-32, FILES-45: while a held key shows another version of the large document, write mode does
// not start on it.
#[test]
fn write_mode_waits_while_a_key_shows_another_version() {
    use crate::core::shared::Other;
    let mut d = large_shown();
    let outs = d.update(Msg::library_peek_hold(Other::Main), times::now());
    let ticket = outs.into_iter().find_map(|o| match o {
        Out::Library(LibraryOut::Peek { ticket, .. }) => Some(ticket),
        _ => None,
    });
    let ticket = ticket.expect("the read of the other version");
    let read = Msg::library_peek_read(ticket, Other::Main, Some("# old\n".into()));
    d.update(read, times::now());
    assert!(
        d.library_view().peek.is_some(),
        "a key holds the other version"
    );
    let outs = wish(&mut d, Wish::LargeStart { height: 10 });
    assert!(
        !outs.iter().any(|o| matches!(o, Out::LargeWrites)),
        "{outs:?}"
    );
}

/// The write of `path` failed, and the runtime ended its first request (WRITE-3, S76-21).
fn write_failed(d: &mut Docs, path: &str) {
    let path = PathBuf::from(path);
    let at = times::now();
    let failed = writes_io::News::Written {
        path: path.clone(),
        result: Err("no room".into()),
        request: 0,
    };
    d.update(Msg::News(News::Writes(failed)), at);
    let ended = writes_io::News::Ended { path, done: 1 };
    d.update(Msg::News(News::Writes(ended)), at);
}

// WRITE-3, NOTE-53: a write that failed after write mode ended is no save: write mode that starts
// on that document marks its text as not saved, so that a save with no edit writes it again. A
// document whose last write did not fail stays saved.
#[test]
fn write_mode_on_a_failed_write_marks_the_text_as_not_saved() {
    let mut d = editing("/r/docs/a.md", "one", true);
    let at = times::now();
    let write = Msg::Write {
        path: "/r/docs/a.md".into(),
        body: "one\n".into(),
        new: false,
    };
    d.update(write, at);
    d.update(Msg::editor_saved("/r/docs/a.md".into()), at);
    d.update(Msg::editor_mode(Mode::Read), at);
    write_failed(&mut d, "/r/docs/a.md");
    d.update(Msg::editor_start_held(), at);
    d.update(Msg::editor_mode(Mode::Write), at);
    assert!(
        !d.edit_dirty(),
        "write mode starts on the text of read mode"
    );
    wish(&mut d, Wish::WriteStarted);
    assert!(
        d.edit_dirty(),
        "the last write failed: the text is not saved"
    );
    let mut clean = editing("/r/docs/b.md", "two", true);
    wish(&mut clean, Wish::WriteStarted);
    assert!(!clean.edit_dirty(), "no failed write");
}

// WRITE-3, NOTE-53: a write that failed in read mode, whose requests the runtime ends only after
// write mode started again, is no save either: the text is marked as not saved when write mode
// starts, so the next save writes it.
#[test]
fn a_failure_that_settles_after_write_mode_starts_marks_the_text() {
    let mut d = editing("/r/docs/a.md", "one", true);
    let at = times::now();
    let write = Msg::Write {
        path: "/r/docs/a.md".into(),
        body: "one\n".into(),
        new: false,
    };
    d.update(write, at);
    d.update(Msg::editor_saved("/r/docs/a.md".into()), at);
    d.update(Msg::editor_mode(Mode::Read), at);
    let failed = writes_io::News::Written {
        path: "/r/docs/a.md".into(),
        result: Err("no room".into()),
        request: 0,
    };
    d.update(Msg::News(News::Writes(failed)), at);
    d.update(Msg::editor_start_held(), at);
    d.update(Msg::editor_mode(Mode::Write), at);
    wish(&mut d, Wish::WriteStarted);
    let ended = writes_io::News::Ended {
        path: "/r/docs/a.md".into(),
        done: 1,
    };
    d.update(Msg::News(News::Writes(ended)), at);
    assert!(
        d.edit_dirty(),
        "the last write failed: the text is not saved"
    );
}

// WRITE-3, NOTE-53: the failure of an older write while a newer write of the document still runs
// does not mark the text: the newer write tells how it ends, so a leave with no edit writes
// nothing.
#[test]
fn a_failure_of_an_older_write_while_a_newer_one_runs_marks_nothing() {
    let mut d = editing("/r/docs/a.md", "one", true);
    let at = times::now();
    for body in ["one\n", "two\n"] {
        let write = Msg::Write {
            path: "/r/docs/a.md".into(),
            body: body.into(),
            new: false,
        };
        d.update(write, at);
    }
    d.update(Msg::editor_saved("/r/docs/a.md".into()), at);
    d.update(Msg::editor_mode(Mode::Read), at);
    let failed = writes_io::News::Written {
        path: "/r/docs/a.md".into(),
        result: Err("no room".into()),
        request: 0,
    };
    d.update(Msg::News(News::Writes(failed)), at);
    let ended = writes_io::News::Ended {
        path: "/r/docs/a.md".into(),
        done: 1,
    };
    d.update(Msg::News(News::Writes(ended)), at);
    d.update(Msg::editor_start_held(), at);
    d.update(Msg::editor_mode(Mode::Write), at);
    wish(&mut d, Wish::WriteStarted);
    assert!(!d.edit_dirty(), "the newer write still runs");
}

// WRITE-2, WRITE-3, S76-21: one write of the runtime stands for each request that waited for it;
// when that write fails, the failure is the one of the last of them, so write mode that starts
// before the end of the requests marks the text.
#[test]
fn a_failed_write_that_stood_for_several_requests_marks_the_text() {
    let mut d = editing("/r/docs/a.md", "one", true);
    let at = times::now();
    for body in ["one\n", "two\n", "three\n"] {
        let write = Msg::Write {
            path: "/r/docs/a.md".into(),
            body: body.into(),
            new: false,
        };
        d.update(write, at);
    }
    d.update(Msg::editor_saved("/r/docs/a.md".into()), at);
    d.update(Msg::editor_mode(Mode::Read), at);
    let failed = |request| writes_io::News::Written {
        path: "/r/docs/a.md".into(),
        result: Err("no room".into()),
        request,
    };
    let ended = |done| writes_io::News::Ended {
        path: "/r/docs/a.md".into(),
        done,
    };
    d.update(Msg::News(News::Writes(failed(1))), at);
    d.update(Msg::News(News::Writes(ended(1))), at);
    // Requests 2 and 3 waited for request 1: one write stands for both.
    d.update(Msg::News(News::Writes(failed(3))), at);
    d.update(Msg::editor_start_held(), at);
    d.update(Msg::editor_mode(Mode::Write), at);
    wish(&mut d, Wish::WriteStarted);
    d.update(Msg::News(News::Writes(ended(3))), at);
    assert!(
        d.edit_dirty(),
        "the last write failed: the text is not saved"
    );
}
