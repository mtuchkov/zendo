use super::super::Step;
use super::super::owner_save::Told;
use super::super::registry::{LargeDocs, Msg};
use super::super::write::Op;
use super::super::{Cmd, Move, News, Out, Row, Scan, Stamp, View};
use crate::core::shared::{BaseHash, Latest};
use crate::text::windows::{LineIndex, Shape};

const SHAPE: Shape = Shape {
    budget: 1024,
    margin: 4,
};

fn text() -> String {
    (0..20).map(|n| format!("line {n}\n")).collect()
}

/// The scan of `text` as the runtime gives it, with blocks of 64 bytes.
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

fn scan_in(outs: &[Out]) -> Cmd {
    outs.iter()
        .find_map(|out| {
            if let Out::Do(ask @ Cmd::Index { .. }) = out {
                Some(ask.clone())
            } else {
                None
            }
        })
        .expect("a scan")
}

fn answer(ask: &Cmd, text: &str) -> Msg {
    let Cmd::Index { doc, ticket, .. } = ask.clone() else {
        panic!("not a scan: {ask:?}")
    };
    Msg::News(News::Indexed {
        doc,
        ticket,
        answer: Ok(Box::new(scan_of(text))),
        grown: false,
        more: false,
    })
}

/// A view of the file `a.md` of the text, scanned, `height` lines high.
fn shown() -> (LargeDocs, u64) {
    let mut docs = LargeDocs::with_margin(SHAPE.margin);
    let outs = docs.update(Msg::View {
        path: "/docs/a.md".into(),
        budget: SHAPE.budget,
        height: 10,
    });
    docs.update(answer(&scan_in(&outs), &text()));
    let doc = docs.shown().expect("the view").doc();
    (docs, doc)
}

fn step(docs: &mut LargeDocs, step: Step) -> Vec<Out> {
    docs.update(Msg::Write { step, height: 10 })
}

/// Write mode with the line 0 edited, and the file changed on the disk after: the edits are a
/// conflict.
fn conflict() -> LargeDocs {
    let (mut docs, doc) = shown();
    assert!(step(&mut docs, Step::Start).is_empty());
    let owner = docs.owners.get_mut(&doc).expect("the owner");
    let writing = owner.writing.as_mut().expect("write mode");
    assert!(writing.apply(Op {
        at: 0,
        removed: vec!["line 0".into()],
        added: vec!["zero".into()]
    }));
    writing.scanned(&scan_of(&text().replace("line 9", "LINE 9")));
    // The save that the scan starts finds no copy and no append: the edits stay, a conflict.
    let (ticket, _) = writing.start_save().expect("the save of the conflict");
    assert!(!writing.saved(ticket, Told::Changed, (0, Vec::new())));
    assert!(writing.conflict() && !writing.recovers());
    docs
}

fn flashes(outs: &[Out]) -> Vec<&str> {
    outs.iter()
        .filter_map(|out| {
            if let Out::Flash(words) = out {
                Some(words.as_str())
            } else {
                None
            }
        })
        .collect()
}

// COMP-3, COMP-4, DOC-32: esc in write mode is a step of the large documents. Edits that cannot be
// saved over the file stay once, and the large documents say so with an out-message; the second
// esc drops them and ends write mode.
#[test]
fn esc_keeps_edits_that_cannot_be_saved_once_and_then_drops_them() {
    let mut docs = conflict();
    let first = step(&mut docs, Step::Done);
    assert!(
        matches!(flashes(&first)[..], [words] if words.starts_with("a.md: the file changed on the disk")),
        "{first:?}"
    );
    assert!(
        docs.writes()
            && docs
                .writing()
                .is_some_and(|writing| writing.warned() && writing.draft().edits().edited())
    );
    assert!(flashes(&step(&mut docs, Step::Done)).is_empty());
    assert!(
        !docs.writes()
            && docs
                .writing()
                .is_some_and(|writing| !writing.draft().edits().edited()),
        "the second esc drops the edits"
    );
}

// COMP-3, COMP-4, WRITE-34: the exit with edits in no file keeps zendo open once: the large
// documents flash the file and the reason and tell `Stays`; the second exit says nothing.
#[test]
fn the_exit_with_edits_in_no_file_stays_once() {
    let mut docs = conflict();
    let first = docs.update(Msg::Quit);
    assert!(
        matches!(flashes(&first)[..], [words] if words == "a.md: the edits are in no file: the file changed on the disk; quit again to leave without them"),
        "{first:?}"
    );
    assert!(
        first.iter().any(|out| matches!(out, Out::Stays)),
        "{first:?}"
    );
    assert!(docs.update(Msg::Quit).is_empty(), "the second exit leaves");
}

// COMP-3, COMP-4, WRITE-7: the exit saves the edits of the view; a save that failed gets one more
// try, which the exit waits for, and a failed answer to a save says why and keeps zendo open.
#[test]
fn a_save_that_failed_is_told_and_the_exit_tries_it_again() {
    let (mut docs, doc) = shown();
    step(&mut docs, Step::Start);
    let writing = docs
        .owners
        .get_mut(&doc)
        .and_then(|owner| owner.writing.as_mut())
        .expect("write mode");
    assert!(writing.apply(Op {
        at: 0,
        removed: vec!["line 0".into()],
        added: vec!["zero".into()]
    }));
    let saves = step(&mut docs, Step::Save);
    let [Out::Do(Cmd::Save { ticket, path, .. })] = &saves[..] else {
        panic!("one save: {saves:?}")
    };
    let failed = News::Saved {
        doc,
        ticket: *ticket,
        path: path.clone(),
        answer: Err("the disk is full".into()),
    };
    let told = docs.update(Msg::News(failed));
    assert!(
        matches!(flashes(&told)[..], [words] if words == "a.md: not saved: the disk is full"),
        "{told:?}"
    );
    assert!(told.iter().any(|out| matches!(out, Out::Stays)), "{told:?}");
    let quit = docs.update(Msg::Quit);
    assert!(
        matches!(&quit[..], [Out::Do(Cmd::Save { .. })]),
        "one more try, and zendo may leave: {quit:?}"
    );
}

// COMP-3, COMP-4: a place of an open past the end of the file waits for a scan that counts
// its line; when a scan counted it, the next fit moves the view there and tells `Reached`.
#[test]
fn a_place_that_a_later_scan_counted_is_told_with_reached() {
    let (mut docs, _) = shown();
    docs.update(Msg::Move {
        by: Move::To { top: None, row: 50 },
        height: 10,
    });
    assert_eq!(docs.shown().and_then(View::missed), Some(50));
    assert!(
        !docs
            .update(Msg::Fit { height: 10 })
            .iter()
            .any(|out| matches!(out, Out::Reached(_))),
        "no scan counted it yet"
    );
    let scan = scan_in(&docs.update(Msg::Touched));
    docs.update(answer(&scan, &"line\n".repeat(100)));
    let fit = docs.update(Msg::Fit { height: 10 });
    assert!(
        fit.iter().any(|out| matches!(out, Out::Reached(50))),
        "{fit:?}"
    );
    assert_eq!(docs.shown().and_then(View::missed), None);
    assert!(
        !docs
            .update(Msg::Fit { height: 10 })
            .iter()
            .any(|out| matches!(out, Out::Reached(_))),
        "told once"
    );
}

// COMP-3, COMP-4: an open of the file that the view shows scans it again, and the place
// of the older open that waits goes; an open of another file asks nothing.
#[test]
fn an_open_of_the_file_of_the_view_scans_it_again() {
    let (mut docs, _) = shown();
    docs.update(Msg::Move {
        by: Move::To { top: None, row: 50 },
        height: 10,
    });
    assert!(
        docs.update(Msg::Reopen("/docs/other.md".into())).is_empty(),
        "another file: no scan"
    );
    assert_eq!(docs.shown().and_then(View::missed), Some(50));
    scan_in(&docs.update(Msg::Reopen("/docs/a.md".into())));
    assert_eq!(
        docs.shown().and_then(View::missed),
        None,
        "the place of the older open goes"
    );
}

// VIEW-1, DOC-34: the view gives the screen plain data: a row for each line, the place of the
// cursor, the words of a failure and, in write mode, the caret.
#[test]
fn the_view_gives_what_the_screen_draws() {
    let (mut docs, _) = shown();
    docs.update(Msg::Move {
        by: Move::Lines(3),
        height: 10,
    });
    let draw = docs.draw(10, 80);
    assert_eq!(
        (
            draw.rows.len(),
            draw.cursor,
            draw.failed.as_str(),
            draw.caret
        ),
        (10, Some(3), "", None)
    );
    assert!(
        draw.rows.iter().all(|row| *row == Row::Loading),
        "no window holds a line yet"
    );
    step(&mut docs, Step::Start);
    assert_eq!(docs.draw(10, 80).caret, Some(0));
    let draw = docs.draw(25, 80);
    assert_eq!(
        (draw.rows.len(), draw.cursor),
        (20, Some(3)),
        "no row past the end"
    );
}

// COMP-3, DOC-34: the view gives the words of a failed scan, and a row that failed for each line.
#[test]
fn the_view_gives_the_words_of_a_failure() {
    let mut docs = LargeDocs::with_margin(SHAPE.margin);
    let outs = docs.update(Msg::View {
        path: "/docs/a.md".into(),
        budget: SHAPE.budget,
        height: 10,
    });
    let Cmd::Index { doc, ticket, .. } = scan_in(&outs) else {
        panic!("a scan")
    };
    docs.update(Msg::News(News::Indexed {
        doc,
        ticket,
        answer: Err(super::super::Failure::Failed("the disk is gone".into())),
        grown: false,
        more: false,
    }));
    let draw = docs.draw(10, 80);
    assert_eq!(draw.failed, "the disk is gone");
    assert!(draw.rows.iter().all(|row| *row == Row::Failed), "{draw:?}");
}

// COMP-3, WRITE-7: the words of an answer of a save, for each answer that is not a good write.
#[test]
fn the_words_of_a_save_that_did_not_write() {
    use super::super::{Saved, Written};
    use crate::core::shared::large_doc::Sized;
    use crate::core::shared::large_doc::Waiting;
    let saved = |answer| News::Saved {
        doc: 0,
        ticket: Latest::new(()).start().0,
        path: "/docs/a.md".into(),
        answer,
    };
    let sized = Some(Sized {
        len: 1,
        hash: BaseHash::of("x"),
    });
    let waits = Saved::Waits(Waiting {
        path: "/docs/a.md".into(),
        backup: "/docs/a.md~~".into(),
        file: sized.clone(),
        kept: sized,
    });
    let written = Saved::Written(Written {
        len: 0,
        block: 64,
        sums: Vec::new(),
        copied: false,
        copy_failed: None,
    });
    assert_eq!(super::saved_words(&saved(Ok(written))), None);
    assert_eq!(
        super::saved_words(&saved(Ok(Saved::Changed))).as_deref(),
        Some(
            "a.md: the file changed on the disk: the edits are not saved and cannot be saved over it; esc twice drops them"
        )
    );
    assert_eq!(
        super::saved_words(&saved(Ok(waits))).as_deref(),
        Some("a.md: not saved: a.md~~ waits for the choice of the version that stays")
    );
    assert_eq!(
        super::saved_words(&saved(Err("no room".into()))).as_deref(),
        Some("a.md: not saved: no room")
    );
}

// COMP-3, WRITE-7: edits that a document that the note pane left could not save are dropped, with
// words, and the registry counts the drop and tells `Stays`.
#[test]
fn edits_of_a_left_document_that_could_not_be_saved_are_dropped_and_counted() {
    let (mut docs, doc) = shown();
    step(&mut docs, Step::Start);
    let writing = docs
        .owners
        .get_mut(&doc)
        .and_then(|owner| owner.writing.as_mut())
        .expect("write mode");
    assert!(writing.apply(Op {
        at: 0,
        removed: vec!["line 0".into()],
        added: vec!["zero".into()]
    }));
    let saves = step(&mut docs, Step::Save);
    let [Out::Do(Cmd::Save { ticket, path, .. })] = &saves[..] else {
        panic!("one save: {saves:?}")
    };
    docs.update(Msg::Hide);
    assert_eq!(docs.drops(), 0, "the document stays while its save runs");
    let failed = News::Saved {
        doc,
        ticket: *ticket,
        path: path.clone(),
        answer: Err("no room".into()),
    };
    let told = docs.update(Msg::News(failed));
    assert_eq!(docs.drops(), 1);
    assert!(
        flashes(&told)
            .iter()
            .any(|words| words.contains("edits that were not saved are dropped")),
        "{told:?}"
    );
    assert!(told.iter().any(|out| matches!(out, Out::Stays)), "{told:?}");
}
