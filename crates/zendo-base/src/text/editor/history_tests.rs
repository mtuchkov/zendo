use super::Editor;
use crate::text::loglet::Loglet;
use crate::text::merge3;
use crate::text::ot::Op;

/// Type each char and commit after it, as the app does after each key.
fn type_keys(e: &mut Editor, s: &str) {
    for c in s.chars() {
        if c == '\n' {
            e.enter(true)
        } else {
            e.type_char(c)
        }
        e.commit();
    }
}

fn backspaces(e: &mut Editor, n: usize) {
    for _ in 0..n {
        e.backspace();
        e.commit();
    }
}

// UNDO-1, UNDO-2: undo takes the last change back, redo does it again.
#[test]
fn undo_and_redo_the_last_change() {
    let mut e = Editor::new("alpha");
    e.move_to_end();
    type_keys(&mut e, " beta");
    assert!(e.undo());
    assert_eq!(e.text(), "alpha");
    assert!(e.redo());
    assert_eq!(e.text(), "alpha beta");
    assert!(!e.redo(), "UNDO-9: nothing more to redo");
}

// UNDO-7: a typed word with the space after it is one operation; the next word is another.
#[test]
fn a_word_is_one_operation() {
    let mut e = Editor::new("");
    type_keys(&mut e, "one two three");
    e.undo();
    assert_eq!(e.text(), "one two ");
    e.undo();
    assert_eq!(e.text(), "one ");
    e.undo();
    assert_eq!(e.text(), "");
    assert!(!e.undo(), "UNDO-9: nothing more to undo");
}

// UNDO-7: enter is an operation of its own; a run of backspace is one.
#[test]
fn enter_and_a_run_of_backspace() {
    let mut e = Editor::new("");
    type_keys(&mut e, "ab\ncd");
    backspaces(&mut e, 3);
    assert_eq!(e.text(), "ab");
    e.undo();
    assert_eq!(e.text(), "ab\ncd");
    e.undo();
    assert_eq!(e.text(), "ab\n");
    e.undo();
    assert_eq!(e.text(), "ab");
}

// UNDO-7: a move of the cursor ends the group.
#[test]
fn a_move_ends_the_group() {
    let mut e = Editor::new("");
    type_keys(&mut e, "ab");
    e.left();
    e.commit();
    e.right();
    e.commit();
    type_keys(&mut e, "c");
    e.undo();
    assert_eq!(e.text(), "ab");
}

// UNDO-3: a new change after undo trims the tail: redo has nothing to do.
#[test]
fn a_new_change_trims_the_tail() {
    let mut e = Editor::new("");
    type_keys(&mut e, "one two");
    e.undo();
    type_keys(&mut e, "x");
    assert!(!e.redo());
    assert_eq!(e.text(), "one x");
}

// UNDO-8: undo puts the cursor at the end of the change and clears the selection.
#[test]
fn undo_moves_the_cursor_and_clears_the_selection() {
    let mut e = Editor::new("first\nsecond");
    e.move_to_end();
    type_keys(&mut e, " line");
    e.row = 0;
    e.col = 2;
    e.anchor = Some((0, 0));
    e.undo();
    assert_eq!((e.row, e.col, e.anchor), (1, 6, None));
}

// UNDO-2: a change that commits late is one more operation: a paste with no commit after it.
#[test]
fn a_change_without_a_commit_goes_in_before_undo() {
    let mut e = Editor::new("a");
    e.move_to_end();
    e.type_str(" pasted");
    e.undo();
    assert_eq!(e.text(), "a");
}

/// A document editor: its loglet takes only what zendo saved (UNDO-16).
fn document(text: &str) -> Editor {
    let mut e = Editor::new(text);
    e.as_document(text);
    e.move_to_end();
    e
}

// UNDO-16: a document records only the saved text, one operation for each save.
#[test]
fn a_document_records_what_it_saved() {
    let mut e = document("note");
    type_keys(&mut e, " one two");
    assert!(!e.undo(), "nothing saved yet");
    assert_eq!(e.text(), "note one two");
    e.flush("note one two".into(), false);
    type_keys(&mut e, " three");
    e.flush("note one two three".into(), false);
    e.undo();
    assert_eq!(e.text(), "note one two");
    e.undo();
    assert_eq!(e.text(), "note");
    e.redo();
    assert_eq!(e.text(), "note one two");
}

// UNDO-6, UNDO-13: a change of another writer is appended to the loglet as one external
// operation; the text that is not saved stays out of the loglet and moves over the change.
#[test]
fn an_external_change_is_appended() {
    let mut e = document("note");
    type_keys(&mut e, " mine");
    e.flush("note mine".into(), false);
    type_keys(&mut e, " unsaved");
    assert!(e.external("theirs note mine"));
    assert_eq!(e.text(), "theirs note mine unsaved");
    assert_eq!(e.col, 24, "the cursor stays after the typed text");
    assert!(e.external_next());
    e.undo();
    assert_eq!(
        e.text(),
        "note mine",
        "the unsaved text was never in the loglet"
    );
    e.undo();
    assert_eq!(e.text(), "note");
}

// UNDO-13, WRITE-12 (S74-5): a change of another writer above and below the text that is not
// saved merges by lines: each change stays whole, and the cursor stays in its line.
#[test]
fn an_external_change_around_the_unsaved_text_merges_by_lines() {
    let base: String = (0..10)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut e = document(&base);
    e.flush((&base).into(), false);
    (e.row, e.col) = (5, 6);
    type_keys(&mut e, " mine");
    let theirs = base
        .replace("line 1", "line 1 theirs")
        .replace("line 8", "line 8 theirs");
    assert!(e.external(&theirs));
    assert_eq!(e.text(), theirs.replace("line 5", "line 5 mine"));
    assert_eq!(
        (e.row, e.col),
        (5, 11),
        "the cursor stays after the typed text"
    );
}

// UNDO-13 (S74-16): two changes from outside around the line where the user types merge, and the
// cursor stays after the typed text.
#[test]
fn the_cursor_stays_after_two_changes_from_outside() {
    let base = "# A\n\nfirst\n\nsecond\n\nthird";
    let mut e = document(base);
    e.flush(base.into(), false);
    (e.row, e.col) = (2, 5);
    type_keys(&mut e, " MINE");
    assert!(e.external("# A\n\nfirst\n\nsecond\n\nthird theirs\n\nmore"));
    assert_eq!(
        e.text(),
        "# A\n\nfirst MINE\n\nsecond\n\nthird theirs\n\nmore"
    );
    assert_eq!((e.row, e.col), (2, 10));
}

// UNDO-13 (S74-16, S74-28 M5): the editor applies the changes of the merge itself: a second diff
// of the merge puts the end of the line of the cursor on the new line under it.
#[test]
fn the_cursor_stays_on_its_line_among_equal_lines_of_a_merge() {
    let base = "x\na";
    let mut e = document(base);
    e.flush(base.into(), false);
    (e.row, e.col) = (1, 1);
    assert!(e.external("x\nx\na\nc"));
    assert_eq!(e.text(), "x\nx\na\nc");
    assert_eq!(
        (e.row, e.col),
        (2, 1),
        "the cursor stays at the end of its line"
    );
}

// UNDO-13 (S74-25): a cursor at the start of a line that both sides keep, or on such an empty
// line, stays on that line when the outside puts new lines right above it.
#[test]
fn the_cursor_at_the_start_of_a_kept_line_stays_on_it() {
    for (cursor, theirs, after) in [
        ((4, 0), "# A\n\nfirst\n\nnew\nsecond", (5, 0)),
        ((3, 0), "# A\n\nfirst\nnew\n\nsecond", (4, 0)),
    ] {
        let base = "# A\n\nfirst\n\nsecond";
        let mut e = document(base);
        e.flush(base.into(), false);
        (e.row, e.col) = (0, 3);
        type_keys(&mut e, " MINE");
        (e.row, e.col) = cursor;
        assert!(e.external(theirs));
        assert_eq!(e.text(), theirs.replace("# A", "# A MINE"));
        assert_eq!((e.row, e.col), after, "{theirs:?}");
        type_keys(&mut e, "X");
        assert!(!e.text().contains("Xnew"), "{:?}", e.text());
    }
}

// UNDO-13 (S74-16): over bases of equal and empty lines and each single change from outside that
// merges by lines, the cursor stays on the line where the user typed, after the typed text.
#[test]
fn the_cursor_stays_on_its_line_among_equal_lines() {
    for n in 2..6usize {
        for mask in 0..(1 << n) {
            let lines: Vec<&str> = (0..n)
                .map(|i| if (mask >> i) & 1 == 1 { "a" } else { "" })
                .collect();
            let base = lines.join("\n");
            for (r, k, change) in
                (0..n).flat_map(|r| (0..=n).flat_map(move |k| (0..5).map(move |c| (r, k, c))))
            {
                let mut theirs = lines.clone();
                match change {
                    0 => theirs.insert(k, ""),
                    1 => theirs.insert(k, "T"),
                    2 if k < n => drop(theirs.remove(k)),
                    3 if k < n => theirs[k] = "T",
                    4 => theirs.insert(k, "a"),
                    _ => continue,
                }
                let theirs = theirs.join("\n");
                let mut e = document(&base);
                e.flush((&base).into(), false);
                (e.row, e.col) = (r, lines[r].chars().count());
                type_keys(&mut e, " MINE");
                let mine = e.text();
                let Some(merged) = merge3::merge3(&base, &mine, &theirs) else {
                    continue;
                };
                e.external(&theirs);
                assert_eq!(e.text(), merged);
                let row = e
                    .text()
                    .split('\n')
                    .nth(e.row)
                    .unwrap_or_default()
                    .to_string();
                assert!(
                    row.ends_with(" MINE") && e.col == row.chars().count(),
                    "{base:?} {theirs:?}: ({}, {}) in {:?}",
                    e.row,
                    e.col,
                    e.text()
                );
            }
        }
    }
}

// UNDO-6: the file of the last save is no external change.
#[test]
fn the_saved_file_is_no_external_change() {
    let mut e = document("note");
    type_keys(&mut e, " mine  ");
    e.flush("note mine".into(), false);
    assert!(!e.external("note mine"));
    assert!(!e.external_next());
}

// UNDO-14: keep the external change: the next undo takes back the change of the user before it.
#[test]
fn keep_the_external_change() {
    let mut e = document("note");
    type_keys(&mut e, " mine");
    e.flush("note mine".into(), false);
    e.external("theirs note mine");
    e.keep_external();
    assert!(!e.external_next());
    e.undo();
    assert_eq!(e.text(), "theirs note");
}

// UNDO-4, UNDO-6: a stored loglet resumes on the file; a change since the last save is one
// external operation.
#[test]
fn resume_on_a_changed_file() {
    let mut e = document("note");
    type_keys(&mut e, " mine");
    e.flush("note mine".into(), false);
    let (log, head) = e.history();
    let mut same = Editor::new("note mine");
    same.resume(log.clone(), head.clone());
    assert!(!same.external_next());
    let mut back = Editor::new("theirs note mine");
    back.resume(log, head);
    assert!(back.external_next());
    back.undo();
    assert_eq!(back.text(), "note mine");
    back.undo();
    assert_eq!(back.text(), "note");
}

// UNDO-11: a loglet that does not fit the text goes; the text stays.
#[test]
fn a_loglet_that_does_not_fit_goes() {
    let mut log = Loglet::default();
    log.record(Op::diff("something else", "something else entirely"));
    let mut e = Editor::new("note");
    e.resume(log, "note".into());
    assert!(!e.undo());
    assert_eq!(e.text(), "note");
    assert!(e.history().0.is_empty());
}

// UNDO-5: a taken text starts a new loglet; a cleared text can come back.
#[test]
fn take_starts_a_new_loglet_and_clear_keeps_it() {
    let mut e = Editor::new("");
    type_keys(&mut e, "question");
    e.take();
    assert!(!e.undo());
    type_keys(&mut e, "draft");
    e.clear_text();
    e.undo();
    assert_eq!(e.text(), "draft");
}

// UNDO-16: a new note has no file: undo of its first save empties it, and redo brings it back.
#[test]
fn undo_of_the_first_save_of_a_new_note() {
    let mut e = Editor::new("# \n\n");
    e.as_document("");
    e.move_to_end();
    type_keys(&mut e, "body");
    e.flush("# \n\nbody".trim_end().into(), false);
    e.undo();
    assert_eq!(e.text(), "");
    e.flush("".into(), false);
    assert!(e.redo(), "the empty file is no new change");
    assert_eq!(e.text(), "# \n\nbody");
}

// UNDO-13 (S74-25, S74-19): a cursor at the start of the first line stays on it when the
// outside puts new lines above it.
#[test]
fn the_cursor_on_the_first_line_stays_under_new_lines_above() {
    let mut e = document("a\nb");
    e.flush("a\nb".into(), false);
    (e.row, e.col) = (0, 0);
    assert!(e.external("new\na\nb"));
    assert_eq!((e.row, e.col), (1, 0));
}
