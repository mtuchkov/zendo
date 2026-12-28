use super::{Op, Scan, Told, Writing, Written};
use crate::core::docs::editing::large::Stamp;
use crate::text::windows::LineIndex;

fn scan_of(text: &str) -> Scan {
    let mut index = LineIndex::new(64);
    index.push(text.as_bytes());
    let sums = text
        .as_bytes()
        .chunks(64)
        .map(|block| block.iter().map(|byte| u64::from(*byte)).sum())
        .collect();
    Scan {
        index,
        sums,
        stamp: Stamp {
            len: text.len() as u64,
            ..Stamp::default()
        },
    }
}

/// The bytes `text` as the answer of a save that wrote them names them.
fn written(text: &str) -> Written {
    let scan = scan_of(text);
    Written {
        len: scan.stamp.len,
        block: scan.index.block(),
        sums: scan.sums,
        copied: false,
        copy_failed: None,
    }
}

fn op(at: usize, removed: &[&str], added: &[&str]) -> Op {
    Op {
        at,
        removed: removed.iter().map(ToString::to_string).collect(),
        added: added.iter().map(ToString::to_string).collect(),
    }
}

// DOC-32: the typing in one line is one step of the undo; undo and redo apply the ops back and
// again over the edits.
#[test]
fn typing_in_a_line_is_one_step_of_the_undo() {
    let text: String = (0..20).map(|n| format!("line {n}\n")).collect();
    let mut writing = Writing::new(&scan_of(&text));
    assert!(writing.apply(op(3, &["line 3"], &["aline 3"])));
    assert!(writing.apply(op(3, &["aline 3"], &["abline 3"])));
    assert!(writing.apply(op(3, &["abline 3"], &["ab", "line 3"])));
    assert_eq!(writing.undo.len(), 2);
    assert_eq!(writing.undo(), Some(3));
    assert_eq!(writing.draft.edits().lines(), 20);
    assert_eq!(writing.undo(), Some(3));
    assert_eq!(
        String::from_utf8(writing.draft.edits().apply(text.as_bytes()).unwrap()).unwrap(),
        text
    );
    assert_eq!(writing.redo(), Some(3));
    assert!(
        String::from_utf8(writing.draft.edits().apply(text.as_bytes()).unwrap())
            .unwrap()
            .contains("\nabline 3\n")
    );
}

// DOC-31, A6W-102: a save copies the draft; a second save waits for the first; a scan of the
// written file takes the draft over it with the ops made since, and a scan of other bytes with
// edits not saved makes them a conflict.
#[test]
fn a_save_and_the_scans_after_it() {
    let text: String = (0..20).map(|n| format!("line {n}\n")).collect();
    let mut writing = Writing::new(&scan_of(&text));
    assert!(writing.start_save().is_none(), "no edit: no save");
    writing.apply(op(0, &["line 0"], &["zero"]));
    let (ticket, draft) = writing.start_save().expect("a save");
    writing.apply(op(1, &["line 1"], &["one"]));
    assert!(
        writing.start_save().is_none() && writing.saving(),
        "the second save waits for the first"
    );
    let saved = String::from_utf8(draft.edits().apply(text.as_bytes()).unwrap()).unwrap();
    assert!(writing.saved(
        ticket,
        Told::Written(written(&saved)),
        (0, vec!["zero".into()])
    ));
    assert_eq!(writing.snapshot(0), Some("zero"));
    writing.scanned(&scan_of(&saved));
    assert!(
        writing.over && !writing.saving() && writing.due,
        "the change made during the save is due"
    );
    assert_eq!(writing.draft.edits().file_lines(), 20);
    assert!(
        String::from_utf8(writing.draft.edits().apply(saved.as_bytes()).unwrap())
            .unwrap()
            .starts_with("zero\none\n")
    );
    writing.scanned(&scan_of(&saved.replace("line 9", "LINE 9")));
    assert!(writing.conflict() && !writing.over && writing.due);
    let (ticket, _) = writing
        .start_save()
        .expect("the save of the conflict, once (DOC-44)");
    assert!(!writing.saved(ticket, Told::Changed, (0, Vec::new())));
    writing.scanned(&scan_of(&saved.replace("line 9", "LINE 9")));
    assert!(writing.conflict() && !writing.due && writing.start_save().is_none());
}

// DOC-38, DOC-43, WRITE-19 (issue #72): the save of a conflict that the runtime kept in `name~~`
// takes the edits that it sent from the draft, with their undo; the next scan starts the draft over
// the file. Edits made while that save ran are in no file: they stay, a conflict.
#[test]
fn edits_kept_beside_the_file_go_from_the_draft() {
    let text: String = (0..20).map(|n| format!("line {n}\n")).collect();
    let grown = text.clone() + "theirs\n";
    let kept_with = |during: bool| {
        let mut writing = Writing::new(&scan_of(&text));
        writing.apply(op(0, &["line 0"], &["zero"]));
        writing.scanned(&scan_of(&grown));
        let (ticket, _) = writing.start_save().expect("the save of the conflict");
        if during {
            assert!(writing.apply(op(5, &["line 5"], &["five"])));
        }
        assert!(!writing.saved(ticket, Told::Kept, (0, Vec::new())));
        writing
    };
    let mut writing = kept_with(false);
    assert!(!writing.conflict() && !writing.unsaved() && writing.undo().is_none());
    writing.scanned(&scan_of(&grown));
    assert!(writing.over && !writing.unsaved());
    let writing = kept_with(true);
    assert!(
        writing.conflict() && writing.unsaved(),
        "the edit made during the save stays"
    );
}

// A6W-132, WRITE-10, WRITE-18: the scan after a save that sees other bytes than the save wrote, a
// change from outside after the write, does not take the edits made during the save over it: they
// are a conflict, and no line of the other program goes in a later save. With no edit made
// during the save, the draft starts over that scan, as over any file with no edit.
#[test]
fn the_scan_after_a_save_must_see_the_written_bytes() {
    let text: String = (0..20).map(|n| format!("line {n}\n")).collect();
    let saved_with = |during: bool| {
        let mut writing = Writing::new(&scan_of(&text));
        writing.apply(op(0, &["line 0"], &["zero"]));
        let (ticket, draft) = writing.start_save().expect("a save");
        if during {
            writing.apply(op(5, &["line 5"], &["five"]));
        }
        let saved = String::from_utf8(draft.edits().apply(text.as_bytes()).unwrap()).unwrap();
        assert!(writing.saved(ticket, Told::Written(written(&saved)), (0, Vec::new())));
        (writing, saved)
    };
    let (mut writing, saved) = saved_with(true);
    writing.scanned(&scan_of(&saved.replace("line 1\n", "THEIR\n")));
    assert!(
        writing.conflict() && !writing.over && writing.start_save().is_none(),
        "their line is not overwritten"
    );
    let (mut writing, saved) = saved_with(false);
    let theirs = saved.replace("line 1\n", "THEIR\n");
    writing.scanned(&scan_of(&theirs));
    assert!(!writing.conflict() && writing.over && !writing.unsaved());
    assert_eq!(
        writing.draft.edits().apply(theirs.as_bytes()).unwrap(),
        theirs.as_bytes()
    );
}

// A6W-133: in a file with no newline at its end, the edits typed during a save that wrote an
// empty last line go over the scan of the saved file, with no conflict.
#[test]
fn an_empty_last_line_saved_keeps_the_edits_made_during_the_save() {
    let text: String = (0..20)
        .map(|n| format!("line {n}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut writing = Writing::new(&scan_of(&text));
    writing.apply(op(20, &[], &[""]));
    let (ticket, draft) = writing.start_save().expect("a save");
    writing.apply(op(0, &["line 0"], &["zero"]));
    let saved = String::from_utf8(draft.edits().apply(text.as_bytes()).unwrap()).unwrap();
    assert!(writing.saved(ticket, Told::Written(written(&saved)), (0, Vec::new())));
    writing.scanned(&scan_of(&saved));
    assert!(!writing.conflict() && writing.over && writing.unsaved());
    assert!(
        String::from_utf8(writing.draft.edits().apply(saved.as_bytes()).unwrap())
            .unwrap()
            .starts_with("zero\nline 1\n")
    );
}

// DOC-40, WRITE-7 (issue #72): a save of a conflict that fails, as on a full disk, keeps the edits
// and goes again: the quit retries it, and so does the next save, until one answers.
#[test]
fn a_failed_kept_save_tries_again() {
    let text: String = (0..20).map(|n| format!("line {n}\n")).collect();
    let mut writing = Writing::new(&scan_of(&text));
    writing.apply(op(0, &["line 0"], &["zero"]));
    writing.scanned(&scan_of(&(text.clone() + "theirs\n")));
    let (ticket, _) = writing.start_save().expect("the save of the conflict");
    assert!(!writing.saved(ticket, Told::Failed, (0, Vec::new())));
    assert!(writing.conflict() && writing.unsaved() && writing.recovers());
    let (ticket, _) = writing.start_save().expect("the save goes again");
    assert!(!writing.saved(ticket, Told::Kept, (0, Vec::new())));
    assert!(!writing.conflict() && !writing.unsaved());
}

// DOC-37: the copy holds the bytes that a save wrote; a scan of other bytes after the save, a
// change from outside, leaves no copy of the new base, and the next edit asks for one.
#[test]
fn a_scan_of_other_bytes_after_a_save_drops_the_copy() {
    let text: String = (0..20).map(|n| format!("line {n}\n")).collect();
    let mut writing = Writing::new(&scan_of(&text));
    writing.apply(op(0, &["line 0"], &["zero"]));
    let (asked, key) = writing.copy().ask(1).expect("the copy of the base");
    assert!(writing.copy().answered(asked, true));
    let (ticket, draft) = writing.start_save().expect("a save");
    assert!(writing.copy().for_save().is_some());
    let saved = String::from_utf8(draft.edits().apply(text.as_bytes()).unwrap()).unwrap();
    let mut wrote = written(&saved);
    wrote.copied = true;
    assert!(writing.saved(ticket, Told::Written(wrote), (0, Vec::new())));
    writing.scanned(&scan_of(&saved.replace("line 9", "LINE 9")));
    assert!(!writing.copy().held(), "the copy is not of the new base");
    assert_eq!(writing.copy().take_gone(), [key, key ^ 1]);
}

// DOC-40, WRITE-7 (issue #72): a failed save of a conflict goes again also after the file changes
// once more, as a log does: the next scan keeps the retry.
#[test]
fn a_failed_save_of_a_conflict_survives_a_second_scan() {
    let text: String = (0..20).map(|n| format!("line {n}\n")).collect();
    let mut writing = Writing::new(&scan_of(&text));
    writing.apply(op(0, &["line 0"], &["zero"]));
    writing.scanned(&scan_of(&(text.clone() + "one\n")));
    let (ticket, _) = writing.start_save().expect("the save of the conflict");
    assert!(!writing.saved(ticket, Told::Failed, (0, Vec::new())));
    writing.scanned(&scan_of(&(text.clone() + "one\ntwo\n")));
    assert!(writing.recovers() && writing.due, "the retry stays");
    assert!(writing.start_save().is_some(), "the save goes again");
}

/// A writing over `text` with the edit of line 0 and a copy of its base that holds it, and the key
/// of the copy.
fn with_copy(text: &str) -> (Writing, u64) {
    let mut writing = Writing::new(&scan_of(text));
    writing.apply(op(0, &["line 0"], &["zero"]));
    let (asked, key) = writing.copy().ask(1).expect("the copy of the base");
    assert!(writing.copy().answered(asked, true));
    (writing, key)
}

// DOC-38, WRITE-18 (issue #72): keys typed while a save merges the edits into a changed file are
// saved again over the copy of the base that they are over, which stays; the copy of the merge
// goes.
#[test]
fn keys_typed_during_a_merging_save_are_saved_again() {
    let text: String = (0..20).map(|n| format!("line {n}\n")).collect();
    let (mut writing, key) = with_copy(&text);
    let (ticket, sent) = writing.start_save().expect("a save");
    assert_eq!(writing.copy().for_save().map(|c| c.held), Some(key));
    assert!(writing.apply(op(5, &["line 5"], &["five"])));
    let merged = text.replace("line 9", "theirs");
    let mut wrote = written(&merged);
    wrote.copied = true;
    assert!(!writing.saved(ticket, Told::Merged(wrote), (0, Vec::new())));
    assert!(writing.unsaved() && writing.recovers(), "the keys go again");
    assert_eq!(
        writing.copy().take_gone(),
        [key ^ 1],
        "the copy of the merge goes"
    );
    writing.scanned(&scan_of(&merged));
    let (_, draft) = writing.start_save().expect("the save of the keys");
    assert_eq!(writing.copy().for_save().map(|c| c.held), Some(key));
    let mine = String::from_utf8(draft.edits().apply(text.as_bytes()).unwrap()).unwrap();
    assert!(
        mine.starts_with("zero\n") && mine.contains("\nfive\n"),
        "{mine}"
    );
    assert_eq!(
        draft.merged(),
        Some(sent.edits()),
        "the merge goes over the edits that the file holds (DOC-38)"
    );
}

// WRITE-18, WRITE-26 (issue #72): keys typed while a save keeps the edits in `name~~` go again over
// the copy of the base; while the backup waits for the choice, the retry stays.
#[test]
fn keys_typed_during_a_kept_save_are_saved_again() {
    let text: String = (0..20).map(|n| format!("line {n}\n")).collect();
    let (mut writing, key) = with_copy(&text);
    let (ticket, _) = writing.start_save().expect("a save");
    writing.copy().for_save();
    assert!(writing.apply(op(5, &["line 5"], &["five"])));
    assert!(!writing.saved(ticket, Told::Kept, (0, Vec::new())));
    assert!(writing.unsaved() && writing.recovers());
    let (ticket, _) = writing.start_save().expect("the save of the keys");
    assert_eq!(writing.copy().for_save().map(|c| c.held), Some(key));
    assert!(!writing.saved(ticket, Told::Waits, (0, Vec::new())));
    writing.scanned(&scan_of(&(text.clone() + "theirs\n")));
    assert!(
        writing.recovers() && !writing.due,
        "while the backup waits, a scan starts no save (WRITE-26)"
    );
    assert!(writing.start_save().is_some(), "the next save goes");
}

// DOC-38 (issue #72): a save that merged the edits into a changed file, with no key typed during
// it, keeps the lines of the view until the scan of the merge, and the draft starts over that scan
// with the copy of the merge.
#[test]
fn a_merged_save_keeps_the_view_until_its_scan() {
    let text: String = (0..20).map(|n| format!("line {n}\n")).collect();
    let (mut writing, key) = with_copy(&text);
    let (ticket, _) = writing.start_save().expect("a save");
    writing.copy().for_save();
    let merged = "zero\n".to_string() + &text["line 0\n".len()..].replace("line 9", "theirs");
    let mut wrote = written(&merged);
    wrote.copied = true;
    assert!(writing.saved(ticket, Told::Merged(wrote), (0, vec!["zero".into()])));
    assert_eq!(writing.snapshot(0), Some("zero"));
    writing.scanned(&scan_of(&merged));
    assert!(writing.over && !writing.unsaved() && !writing.conflict());
    assert!(
        writing.copy().held(),
        "the copy of the merge is the new base"
    );
    assert_eq!(writing.copy().take_gone(), [key], "the copy before it goes");
}

// DOC-38 (issue #72): a scan that sees the bytes of the base again, after a merge with keys typed
// during it, finds the merged edits no longer in the file: the next merge is over the base.
#[test]
fn a_scan_of_the_base_forgets_the_merged_edits() {
    let text: String = (0..20).map(|n| format!("line {n}\n")).collect();
    let (mut writing, _) = with_copy(&text);
    let (ticket, _) = writing.start_save().expect("a save");
    writing.copy().for_save();
    assert!(writing.apply(op(5, &["line 5"], &["five"])));
    let mut wrote = written(&text.replace("line 9", "theirs"));
    wrote.copied = true;
    assert!(!writing.saved(ticket, Told::Merged(wrote), (0, Vec::new())));
    assert!(writing.draft.merged().is_some());
    writing.scanned(&scan_of(&text));
    assert!(
        writing.draft.merged().is_none(),
        "the file holds the base again"
    );
}

// DOC-38, DOC-32 (issue #72): after a merge, the lines of the old windows and the undo count other
// lines than the merged file: no key is taken until the scan of the merge, and the undo goes.
#[test]
fn a_merged_save_takes_no_key_and_keeps_no_undo_until_its_scan() {
    let text: String = (0..20).map(|n| format!("line {n}\n")).collect();
    let (mut writing, _) = with_copy(&text);
    let (ticket, _) = writing.start_save().expect("a save");
    writing.copy().for_save();
    let merged = "theirs\nzero\n".to_string() + &text["line 0\n".len()..];
    let mut wrote = written(&merged);
    wrote.copied = true;
    assert!(writing.saved(ticket, Told::Merged(wrote), (0, Vec::new())));
    assert!(!writing.over, "no key until the scan of the merge");
    assert!(
        writing.undo().is_none(),
        "the undo counts the lines before the merge"
    );
    writing.scanned(&scan_of(&merged));
    assert!(writing.over && !writing.conflict() && !writing.unsaved());
}

// DOC-44, WRITE-18 (issue #72): keys typed during a save that wrote, when another program changes
// the file before the scan after it, go again over the copy of the bytes that the save wrote.
#[test]
fn keys_typed_during_a_save_go_again_after_a_change_from_outside() {
    let text: String = (0..20).map(|n| format!("line {n}\n")).collect();
    let (mut writing, key) = with_copy(&text);
    let (ticket, draft) = writing.start_save().expect("a save");
    writing.copy().for_save();
    assert!(writing.apply(op(5, &["line 5"], &["five"])));
    let saved = String::from_utf8(draft.edits().apply(text.as_bytes()).unwrap()).unwrap();
    let mut wrote = written(&saved);
    wrote.copied = true;
    assert!(writing.saved(ticket, Told::Written(wrote), (0, Vec::new())));
    writing.scanned(&scan_of(&saved.replace("line 9", "LINE 9")));
    assert!(writing.conflict() && writing.recovers() && writing.due);
    let (_, again) = writing.start_save().expect("the save of the keys");
    assert_eq!(writing.copy().for_save().map(|c| c.held), Some(key ^ 1));
    assert!(
        again.is_over(&scan_of(&saved)),
        "over the bytes that the save wrote"
    );
    let mine = String::from_utf8(again.edits().apply(saved.as_bytes()).unwrap()).unwrap();
    assert!(mine.contains("\nfive\n"), "{mine}");
}
