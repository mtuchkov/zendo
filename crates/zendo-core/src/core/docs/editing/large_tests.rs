use super::{
    Check, Cmd, Failure, Large, LineIndex, News, Out, Part, RETRIES, Read, Row, Scan, Stamp,
};
use crate::core::shared::large_read::CHANGING;
use crate::core::shared::{Latest, Ticket};
use crate::text::windows::{Kind, Shape};
use std::ops::Range;

/// 100 lines of 8 bytes, `line 00` to `line 99`: 8 lines in a block of 64 bytes.
fn text() -> String {
    (0..100).map(|n| format!("line {n:02}\n")).collect()
}

/// A head and a tail of 128 bytes each, a ring of 768 bytes, a margin of 4 lines.
const SHAPE: Shape = Shape {
    budget: 1024,
    margin: 4,
};

/// A head and a tail of 40 bytes each, and a ring of 240 bytes: one read of the place round a view
/// (128 bytes) and a second one do not fit together.
const SMALL: Shape = Shape {
    budget: 320,
    margin: 4,
};

/// The scan of `text` as the runtime gives it, with blocks of 64 bytes; a sum is the number of
/// its block.
fn scan_of(text: &str) -> Scan {
    let mut index = LineIndex::new(64);
    index.push(text.as_bytes());
    let sums = (0..(text.len() as u64).div_ceil(64)).collect();
    Scan {
        index,
        sums,
        stamp: Stamp {
            len: text.len() as u64,
            ..Stamp::default()
        },
    }
}

/// The commands of the scans and the reads among `cmds`.
fn asks(cmds: &[Out]) -> Vec<Cmd> {
    cmds.iter()
        .filter_map(|cmd| {
            if let Out::Do(ask) = cmd {
                Some(ask.clone())
            } else {
                None
            }
        })
        .collect()
}

/// The cancels among `cmds`.
fn cancels(cmds: &[Out]) -> Vec<(u64, Part, Ticket)> {
    cmds.iter()
        .filter_map(|out| {
            if let Out::Cancel { doc, part, ticket } = out {
                Some((*doc, *part, *ticket))
            } else {
                None
            }
        })
        .collect()
}

/// The one read of `part` among `cmds`.
fn read_of(cmds: &[Out], part: Part) -> Cmd {
    let found: Vec<Cmd> = asks(cmds)
        .into_iter()
        .filter(|ask| matches!(ask, Cmd::Read { part: p, .. } if *p == part))
        .collect();
    assert_eq!(found.len(), 1, "one read of {part:?} in {cmds:?}");
    found[0].clone()
}

/// The one scan among `cmds`.
fn scan_in(cmds: &[Out]) -> Cmd {
    let found: Vec<Cmd> = asks(cmds)
        .into_iter()
        .filter(|ask| matches!(ask, Cmd::Index { .. }))
        .collect();
    assert_eq!(found.len(), 1, "one scan in {cmds:?}");
    found[0].clone()
}

/// The answer that the runtime gives to `ask` for the file that holds `text`.
fn answer(ask: &Cmd, text: &str) -> News {
    match ask.clone() {
        Cmd::Index { doc, ticket, .. } => News::Indexed {
            doc,
            ticket,
            answer: Ok(Box::new(scan_of(text))),
            grown: false,
            more: false,
        },
        Cmd::Read {
            doc,
            part,
            ticket,
            read,
            ..
        } => {
            let bytes = text.as_bytes()[usize::try_from(read.bytes.start).unwrap()
                ..usize::try_from(read.bytes.end).unwrap()]
                .to_vec();
            News::Read {
                doc,
                part,
                ticket,
                read,
                answer: Ok(bytes),
                grown: false,
            }
        }
        Cmd::Save { .. } | Cmd::Keep { .. } | Cmd::Forget { .. } => {
            panic!("no save and no copy in read mode")
        }
    }
}

/// The answer to `ask` with `failure`.
fn failing(ask: &Cmd, failure: Failure) -> News {
    match ask.clone() {
        Cmd::Index { doc, ticket, .. } => News::Indexed {
            doc,
            ticket,
            answer: Err(failure),
            grown: false,
            more: false,
        },
        Cmd::Read {
            doc,
            part,
            ticket,
            read,
            ..
        } => News::Read {
            doc,
            part,
            ticket,
            read,
            answer: Err(failure),
            grown: false,
        },
        Cmd::Save { .. } | Cmd::Keep { .. } | Cmd::Forget { .. } => {
            panic!("no save and no copy in read mode")
        }
    }
}

fn ticket_of(ask: &Cmd) -> Ticket {
    match ask {
        Cmd::Index { ticket, .. }
        | Cmd::Read { ticket, .. }
        | Cmd::Save { ticket, .. }
        | Cmd::Keep { ticket, .. } => *ticket,
        Cmd::Forget { .. } => panic!("a removal has no ticket"),
    }
}

/// The rows of `view` as words: the text of a line, `loading` or `failed`.
fn shown(large: &Large, view: Range<usize>) -> Vec<String> {
    let word = |row: Row| match row {
        Row::Text(text) | Row::Cut(text) => text,
        Row::Loading => "loading".into(),
        Row::Failed => "failed".into(),
    };
    large.rows(view).into_iter().map(word).collect()
}

/// A document of `shape` whose scan of `text` ended, with the commands of its first reads.
fn scanned_with(text: &str, shape: Shape) -> (Large, Vec<Out>) {
    let (mut large, cmds) = Large::open(3, "/docs/big.md".into(), shape);
    assert!(matches!(
        scan_in(&cmds),
        Cmd::Index {
            doc: 3,
            known: None,
            ..
        }
    ));
    let first = large.update(answer(&scan_in(&cmds), text));
    (large, first)
}

fn scanned(text: &str) -> (Large, Vec<Out>) {
    scanned_with(text, SHAPE)
}

// DOC-28 (A6b read off the loop): the open asks for the scan; until it ends each line of the view
// is loading; then the head and the tail are read, and the place of the view when the view asks.
// Each line shows its text when the read that holds it ends.
#[test]
fn a_line_is_loading_until_its_read_ends() {
    let text = text();
    let (mut large, cmds) = Large::open(3, "/docs/big.md".into(), SHAPE);
    assert_eq!(shown(&large, 0..2), ["loading", "loading"]);
    assert_eq!(large.lines(), None);
    let first = large.update(answer(&scan_in(&cmds), &text));
    assert_eq!(large.lines(), Some(100));
    let (head, tail) = (read_of(&first, Part::Head), read_of(&first, Part::Tail));
    let place = read_of(&large.show(40..42), Part::Place);
    assert_eq!(shown(&large, 40..42), ["loading", "loading"]);
    assert!(large.update(answer(&place, &text)).is_empty());
    assert_eq!(shown(&large, 40..42), ["line 40", "line 41"]);
    assert_eq!(shown(&large, 0..1), ["loading"]);
    large.update(answer(&head, &text));
    large.update(answer(&tail, &text));
    assert_eq!(shown(&large, 0..1), ["line 00"]);
    assert_eq!(
        shown(&large, 98..103),
        ["line 98", "line 99"],
        "no row past the end"
    );
}

// DOC-28 (A6b read off the loop), A6W-22: a read names the stamp of the scan and the sums of the
// blocks that it reads, for the runtime to check.
#[test]
fn a_read_names_the_sums_of_its_blocks() {
    let (mut large, _) = scanned(&text());
    let Cmd::Read { read, check, .. } = read_of(&large.show(40..42), Part::Place) else {
        unreachable!()
    };
    assert_eq!(read.bytes, 256..384);
    assert_eq!(
        *check,
        Check {
            stamp: Stamp {
                len: 800,
                ..Stamp::default()
            },
            block: 64,
            first: 4,
            sums: vec![4, 5]
        }
    );
}

// DOC-28 (A6b read off the loop), A6W-21, A6W-26: one read of the place is in flight at a time: a
// new view waits for it, it ends, and the owner asks for the read of the new view itself.
#[test]
fn one_read_of_the_place_is_in_flight() {
    let text = text();
    let (mut large, _) = scanned(&text);
    let old = read_of(&large.show(40..42), Part::Place);
    let moved = large.show(70..72);
    assert!(
        moved.is_empty(),
        "the view waits for the read in flight: {moved:?}"
    );
    let next = large.update(answer(&old, &text));
    let new = read_of(&next, Part::Place);
    assert!(cancels(&next).is_empty());
    assert_eq!(
        shown(&large, 40..42),
        ["line 40", "line 41"],
        "the read in flight is taken"
    );
    large.update(answer(&new, &text));
    assert_eq!(shown(&large, 70..72), ["line 70", "line 71"]);
}

// DOC-28 (A6b read off the loop), A6W-3, A6W-21: a read of an old view that ends after the view
// moved to lines that a window holds is dropped when it would push that window out of the ring.
#[test]
fn a_late_read_does_not_push_out_the_view() {
    let text = text();
    let (mut large, _) = scanned_with(&text, SMALL);
    let old = read_of(&large.show(40..42), Part::Place);
    let ahead = read_of(&large.ahead(70..72), Part::Ahead);
    large.update(answer(&ahead, &text));
    assert!(
        large.show(70..72).is_empty(),
        "the read ahead holds the view"
    );
    assert!(large.update(answer(&old, &text)).is_empty());
    assert_eq!(shown(&large, 70..72), ["line 70", "line 71"]);
    assert_eq!(shown(&large, 40..41), ["loading"]);
}

// DOC-28 (A6b read off the loop), A6W-32: a late read that needs room pushes out the oldest
// windows first: when only the oldest is outside the view, the read is kept, and the window of
// the view stays.
#[test]
fn a_late_read_pushes_out_the_oldest_window_first() {
    let text = text();
    let (mut large, _) = scanned_with(
        &text,
        Shape {
            budget: 320,
            margin: 0,
        },
    );
    let late = read_of(&large.show(39..41), Part::Place);
    let Cmd::Read { read, .. } = &late else {
        unreachable!()
    };
    assert_eq!(read.bytes, 256..384);
    for lines in [20..21, 70..71] {
        let ahead = read_of(&large.ahead(lines), Part::Ahead);
        large.update(answer(&ahead, &text));
    }
    assert!(large.show(70..71).is_empty());
    large.update(answer(&late, &text));
    assert_eq!(
        shown(&large, 39..41),
        ["line 39", "line 40"],
        "the oldest window gave its room"
    );
    assert_eq!(
        (shown(&large, 70..71), shown(&large, 20..21)),
        (vec!["line 70".to_string()], vec!["loading".to_string()])
    );
}

// DOC-28 (A6b read off the loop), A6W-26: the read ahead has a slot of its own, one in flight;
// its text goes into the ring only when it pushes out no window of the view.
#[test]
fn a_read_ahead_keeps_the_window_of_the_view() {
    let text = text();
    let (mut large, _) = scanned_with(&text, SMALL);
    let place = read_of(&large.show(40..42), Part::Place);
    large.update(answer(&place, &text));
    let ahead = read_of(&large.ahead(70..72), Part::Ahead);
    assert!(large.ahead(70..72).is_empty(), "one read ahead in flight");
    large.update(answer(&ahead, &text));
    assert_eq!(shown(&large, 40..42), ["line 40", "line 41"]);
    assert_eq!(shown(&large, 70..71), ["loading"]);
    let (mut roomy, _) = scanned(&text);
    let ahead = read_of(&roomy.ahead(70..72), Part::Ahead);
    roomy.update(answer(&ahead, &text));
    assert_eq!(
        shown(&roomy, 70..71),
        ["line 70"],
        "a read ahead with room is kept"
    );
}

// DOC-28 (A6b read off the loop): a view whose read waits asks for it once, and a view that a
// read of the head that waits holds asks for no read of the place.
#[test]
fn a_view_does_not_ask_twice() {
    let (mut large, first) = scanned(&text());
    assert!(
        large.show(1..3).is_empty(),
        "the read of the head holds the view"
    );
    assert_eq!(asks(&large.show(40..42)).len(), 1);
    assert!(large.show(40..42).is_empty());
    assert_eq!(asks(&first).len(), 2);
}

// DOC-28 (A6b read off the loop): a file that changed after the scan, told by the runtime or by
// a read that ends short, makes the document scan again with the scan before: the reads that
// wait are cancelled, the lines are loading, and the answers of the old scan are dropped.
#[test]
fn a_changed_file_is_scanned_again() {
    let text = text();
    let (mut large, first) = scanned(&text);
    let head = read_of(&first, Part::Head);
    let place = read_of(&large.show(40..42), Part::Place);
    let cmds = large.update(failing(&place, Failure::Changed));
    let Cmd::Index {
        doc: 3,
        known: Some(known),
        ..
    } = scan_in(&cmds)
    else {
        panic!("a scan with the scan before: {cmds:?}")
    };
    assert_eq!(*known, scan_of(&text));
    assert!(cancels(&cmds).contains(&(3, Part::Head, ticket_of(&head))));
    // The windows of the scan before show while the scan runs (A6W-51): they do not hold the line.
    assert_eq!(
        (large.lines(), shown(&large, 40..41)),
        (Some(100), vec!["loading".to_string()])
    );
    assert!(
        large.update(answer(&head, &text)).is_empty(),
        "the read of the old scan is dropped"
    );
    let longer = format!("{text}line 100\n");
    let again = large.update(answer(&scan_in(&cmds), &longer));
    assert_eq!(large.lines(), Some(101));
    let place = read_of(&again, Part::Place);
    let News::Read {
        doc,
        part,
        ticket,
        read,
        ..
    } = answer(&place, &longer)
    else {
        unreachable!()
    };
    let cmds = large.update(News::Read {
        doc,
        part,
        ticket,
        read,
        answer: Ok(b"line".to_vec()),
        grown: false,
    });
    scan_in(&cmds);
}

// DOC-28 (A6b read off the loop), A6W-20: a scan that extends the scan before keeps the windows:
// the lines that a window held show at once, and only the new tail is read.
#[test]
fn an_append_keeps_the_windows() {
    let text = text();
    let (mut large, _) = scanned(&text);
    let place = read_of(&large.show(40..42), Part::Place);
    large.update(answer(&place, &text));
    let ahead = read_of(&large.ahead(80..82), Part::Ahead);
    let cmds = large.update(failing(&ahead, Failure::Changed));
    let News::Indexed { doc, ticket, .. } = answer(&scan_in(&cmds), &text) else {
        unreachable!()
    };
    let longer = format!("{text}line 100\n");
    let grown = large.update(News::Indexed {
        doc,
        ticket,
        answer: Ok(Box::new(scan_of(&longer))),
        grown: true,
        more: false,
    });
    assert_eq!(shown(&large, 40..42), ["line 40", "line 41"]);
    assert_eq!(
        asks(&grown).len(),
        2,
        "the head and the new tail: {grown:?}"
    );
    read_of(&grown, Part::Tail);
    assert!(large.show(40..42).is_empty(), "the view is held");
}

// DOC-28 (A6b read off the loop), A6W-20, A6W-24, A6W-31: a file that changes at each scan is
// scanned `RETRIES` times in a row, then the owner stops and tells it, and each line shows the
// failure. A view does not scan it again; the watch does, once.
#[test]
fn a_file_that_keeps_changing_fails() {
    let (mut large, cmds) = Large::open(3, "/docs/log.md".into(), SHAPE);
    let mut scan = scan_in(&cmds);
    for _ in 1..RETRIES {
        scan = scan_in(&large.update(failing(&scan, Failure::Changed)));
    }
    assert!(
        asks(&large.update(failing(&scan, Failure::Changed))).is_empty(),
        "no scan without an end"
    );
    assert_eq!(large.failed(), Some(CHANGING));
    assert_eq!(shown(&large, 0..1), ["failed"]);
    assert!(large.show(0..10).is_empty(), "a view scans nothing");
    let again = scan_in(&large.touched());
    assert!(
        asks(&large.update(failing(&again, Failure::Changed))).is_empty(),
        "one more scan for the watch"
    );
    assert_eq!(large.failed(), Some(CHANGING));
}

// DOC-28 (A6b read off the loop), A6W-31: the stop keeps the scan before: the scan that the watch
// asks for extends it, and does not read the whole file again.
#[test]
fn a_stop_keeps_the_scan_before() {
    let text = text();
    let (mut large, first) = scanned(&text);
    let mut head = read_of(&first, Part::Head);
    for _ in 1..RETRIES {
        let rescan = scan_in(&large.update(failing(&head, Failure::Changed)));
        head = read_of(&large.update(answer(&rescan, &text)), Part::Head);
    }
    large.update(failing(&head, Failure::Changed));
    assert_eq!(
        (large.failed(), large.lines()),
        (Some(CHANGING), None),
        "a stopped owner shows nothing"
    );
    assert!(large.show(40..42).is_empty(), "and reads nothing");
    assert!(matches!(
        scan_in(&large.touched()),
        Cmd::Index { known: Some(_), .. }
    ));
}

// DOC-28 (A6b read off the loop), A6W-24: a scan that fails is tried again when the watch tells a
// change, not by a view, and a good answer clears the failure.
#[test]
fn a_failed_scan_is_tried_again() {
    let (mut large, cmds) = Large::open(3, "/docs/gone.md".into(), SHAPE);
    assert!(
        large
            .update(failing(
                &scan_in(&cmds),
                Failure::Failed("not found".into())
            ))
            .is_empty()
    );
    assert_eq!(
        (large.failed(), shown(&large, 0..1)),
        (Some("not found"), vec!["failed".to_string()])
    );
    assert!(large.show(0..2).is_empty());
    let again = scan_in(&large.touched());
    large.update(answer(&again, &text()));
    assert_eq!((large.failed(), large.lines()), (None, Some(100)));
}

// DOC-28 (A6b read off the loop), A6W-31: a file that grows while its first scan runs opens with
// the bytes that the scan read, after one scan of the rest; the scan of the rest does not go on
// by itself.
#[test]
fn a_file_that_grows_while_scanned_opens() {
    let text = text();
    let (mut large, cmds) = Large::open(3, "/docs/log.md".into(), SHAPE);
    let News::Indexed {
        doc,
        ticket,
        answer: scan,
        ..
    } = answer(&scan_in(&cmds), &text)
    else {
        unreachable!()
    };
    let rest = large.update(News::Indexed {
        doc,
        ticket,
        answer: scan,
        grown: false,
        more: true,
    });
    let Cmd::Index { known: Some(_), .. } = scan_in(&rest) else {
        panic!("a scan of the rest: {rest:?}")
    };
    let longer = format!("{text}line 100\n");
    let News::Indexed { doc, ticket, .. } = answer(&scan_in(&rest), &longer) else {
        unreachable!()
    };
    let first = large.update(News::Indexed {
        doc,
        ticket,
        answer: Ok(Box::new(scan_of(&longer))),
        grown: true,
        more: true,
    });
    assert_eq!(large.lines(), Some(101));
    assert!(
        asks(&first)
            .iter()
            .all(|ask| matches!(ask, Cmd::Read { .. })),
        "no scan in a row: {first:?}"
    );
    assert_eq!(large.failed(), None);
}

// DOC-28 (A6b read off the loop), A6W-30, A6W-31, A6W-41: a read of a file that grew gives its text
// and is no change; the owner scans the new part once for each view, with the bytes of its
// windows and of its spot for the scan to check.
#[test]
fn a_read_of_a_grown_file_is_news() {
    let text = text();
    let (mut large, _) = scanned(&text);
    let place = read_of(&large.show(40..42), Part::Place);
    let cmds = large.update(grown_read(&place, &text));
    let Cmd::Index {
        known: Some(_),
        held,
        ..
    } = scan_in(&cmds)
    else {
        panic!("a scan of the new part: {cmds:?}")
    };
    assert_eq!(
        held,
        [256..384, 0..800],
        "the window, and the spot of the budget (A6W-41)"
    );
    let longer = format!("{text}line 100\n");
    let reads = large.update(grown_scan(&scan_in(&cmds), &longer));
    assert_eq!(shown(&large, 40..42), ["line 40", "line 41"]);
    let again = large.update(grown_read(&read_of(&reads, Part::Tail), &longer));
    assert!(
        asks(&again)
            .iter()
            .all(|ask| matches!(ask, Cmd::Read { .. })),
        "one scan for a view: {again:?}"
    );
    assert_eq!((large.failed(), large.changes), (None, 0));
    let place = read_of(&large.show(80..82), Part::Place);
    scan_in(&large.update(grown_read(&place, &longer)));
}

/// The answer of the read `ask` of `text`, from a file that grew since its scan.
fn grown_read(ask: &Cmd, text: &str) -> News {
    let News::Read {
        doc,
        part,
        ticket,
        read,
        answer,
        ..
    } = answer(ask, text)
    else {
        panic!("no read: {ask:?}")
    };
    News::Read {
        doc,
        part,
        ticket,
        read,
        answer,
        grown: true,
    }
}

// DOC-28 (A6b read off the loop), A6W-23, A6W-24: a read that fails keeps its words for the lines
// that no window holds, a read past the end scans nothing again, and a later good read clears it.
#[test]
fn a_good_read_clears_the_failure() {
    let text = text();
    let (mut large, _) = scanned(&text);
    let place = read_of(&large.show(40..42), Part::Place);
    assert!(
        large
            .update(failing(&place, Failure::Failed("EIO".into())))
            .is_empty()
    );
    assert_eq!(shown(&large, 40..41), ["failed"]);
    let place = read_of(&large.show(40..42), Part::Place);
    assert!(
        large
            .update(failing(&place, Failure::Past { end: 900, len: 800 }))
            .is_empty(),
        "no scan for a defect of the plan"
    );
    assert!(
        large
            .failed()
            .is_some_and(|words| words.contains("past the end"))
    );
    let place = read_of(&large.show(40..42), Part::Place);
    large.update(answer(&place, &text));
    assert_eq!(
        (large.failed(), shown(&large, 40..41)),
        (None, vec!["line 40".to_string()])
    );
}

// DOC-28 (A6b read off the loop), TICKET-1, A6W-25: an answer that the document does not wait for
// is dropped: the answer of an old scan, a read that it did not ask for, an answer for another
// document.
#[test]
fn an_answer_that_no_request_waits_for_is_dropped() {
    let text = text();
    let (mut large, cmds) = Large::open(3, "/docs/big.md".into(), SHAPE);
    let old = scan_in(&cmds);
    let again = scan_in(&large.update(failing(&old, Failure::Changed)));
    assert!(large.update(answer(&old, &text)).is_empty());
    assert_eq!(large.lines(), None, "the old scan gives no windows");
    let News::Indexed {
        ticket,
        answer: scan,
        ..
    } = answer(&again, &text)
    else {
        unreachable!()
    };
    assert!(
        large
            .update(News::Indexed {
                doc: 4,
                ticket,
                answer: scan,
                grown: false,
                more: false
            })
            .is_empty()
    );
    assert_eq!(
        large.lines(),
        None,
        "the answer for another document is dropped"
    );
    large.update(answer(&again, &text));
    assert!(
        large.update(answer(&old, &text)).is_empty(),
        "the old scan asks for no read"
    );
    let ticket = Latest::<()>::default().start().0;
    let read = Read {
        kind: Kind::Place,
        bytes: 0..64,
    };
    assert!(
        large
            .update(News::Read {
                doc: 3,
                part: Part::Place,
                ticket,
                read,
                answer: Err(Failure::Changed),
                grown: false
            })
            .is_empty()
    );
    assert_eq!(large.lines(), Some(100));
}

// DOC-28 (A6b read off the loop), TICKET-7: the close of a document cancels each request that
// waits.
#[test]
fn a_close_cancels_the_reads_that_wait() {
    let (mut large, first) = scanned(&text());
    let place = read_of(&large.show(40..42), Part::Place);
    let ahead = read_of(&large.ahead(80..82), Part::Ahead);
    let cancelled = cancels(&large.close());
    let head = (3, Part::Head, ticket_of(&read_of(&first, Part::Head)));
    let tail = (3, Part::Tail, ticket_of(&read_of(&first, Part::Tail)));
    assert_eq!(
        cancelled,
        [
            head,
            tail,
            (3, Part::Place, ticket_of(&place)),
            (3, Part::Ahead, ticket_of(&ahead))
        ]
    );
}

// DOC-28 (A6b read off the loop), A6W-26, A6W-35: a line not read yet gets the bytes of an average
// line of its block, for its height, and a line longer than a block the bytes to the block of its
// end.
#[test]
fn a_line_not_read_has_an_estimated_length() {
    let (large, _) = scanned(&text());
    assert_eq!(large.estimated_bytes(50), Some(8));
    let long = format!("{}\n{}", "x".repeat(200), text());
    let (large, _) = scanned(&long);
    assert_eq!(
        large.estimated_bytes(0),
        Some(192),
        "a line to the block of its end (A6W-35)"
    );
}

/// The answer of a scan of `text` that extended the scan before.
fn grown_scan(ask: &Cmd, text: &str) -> News {
    let Cmd::Index { doc, ticket, .. } = ask.clone() else {
        panic!("no scan: {ask:?}")
    };
    News::Indexed {
        doc,
        ticket,
        answer: Ok(Box::new(scan_of(text))),
        grown: true,
        more: false,
    }
}

// DOC-28 (A6b read off the loop), A6W-40: the scan after a read that saw a change checks the bytes
// of that read, also when no window holds them, and also after a stop.
#[test]
fn the_scan_after_a_changed_read_checks_its_bytes() {
    let text = text();
    let (mut large, _) = scanned(&text);
    let place = read_of(&large.show(40..42), Part::Place);
    let Cmd::Index { held, .. } = scan_in(&large.update(failing(&place, Failure::Changed))) else {
        unreachable!()
    };
    assert!(
        held.contains(&(256..384)),
        "the bytes of the read: {held:?}"
    );
}

// DOC-28 (A6b read off the loop), A6W-40: a good read of another part does not end the count of
// the changes: a read that keeps changing while the file grows stops the owner after `RETRIES`.
#[test]
fn a_good_read_of_another_part_keeps_the_count_of_changes() {
    let mut text = text();
    let (mut large, first) = scanned(&text);
    large.update(answer(&read_of(&first, Part::Head), &text));
    large.update(answer(&read_of(&first, Part::Tail), &text));
    let mut place = read_of(&large.show(40..42), Part::Place);
    for _ in 1..RETRIES {
        let scan = scan_in(&large.update(failing(&place, Failure::Changed)));
        text.push_str("line xx\n");
        let reads = large.update(grown_scan(&scan, &text));
        place = read_of(&reads, Part::Place);
        large.update(answer(&read_of(&reads, Part::Tail), &text));
    }
    assert!(
        asks(&large.update(failing(&place, Failure::Changed))).is_empty(),
        "no scan without an end"
    );
    assert_eq!(large.failed(), Some(CHANGING));
}

// DOC-28 (A6b read off the loop), A6W-40, A6W-52: a new view keeps the row of changes, and lets a
// good read of any part end it: the read that saw the last change may not be asked again.
#[test]
fn a_good_read_after_a_new_view_ends_the_count_of_changes() {
    let mut text = text();
    let (mut large, first) = scanned(&text);
    large.update(answer(&read_of(&first, Part::Head), &text));
    large.update(answer(&read_of(&first, Part::Tail), &text));
    let mut place = read_of(&large.show(40..42), Part::Place);
    for _ in 1..RETRIES {
        let scan = scan_in(&large.update(failing(&place, Failure::Changed)));
        text.push_str("line xx\n");
        let reads = large.update(grown_scan(&scan, &text));
        place = read_of(&reads, Part::Place);
        large.update(answer(&read_of(&reads, Part::Tail), &text));
    }
    assert!(large.show(60..62).is_empty(), "the read of the place waits");
    let ahead = read_of(&large.ahead(70..72), Part::Ahead);
    large.update(answer(&ahead, &text));
    scan_in(&large.update(failing(&place, Failure::Changed)));
    assert_eq!((large.failed(), large.stopped), (None, false), "no stop");
}

// DOC-28 (A6b read off the loop), A6W-52: a file that changes at each read stops after `RETRIES`
// changes also while the view moves: a new view does not start the count again.
#[test]
fn a_file_that_changes_at_each_read_stops_while_the_view_moves() {
    let text = text();
    let (mut large, _) = scanned(&text);
    let mut place = read_of(&large.show(20..22), Part::Place);
    for view in 1..RETRIES as usize {
        let scan = scan_in(&large.update(failing(&place, Failure::Changed)));
        let reads = large.update(answer(&scan, &text));
        place = read_of(&reads, Part::Place);
        assert!(
            large.show(20 + 10 * view..22 + 10 * view).is_empty(),
            "the read of the place waits"
        );
    }
    assert!(
        asks(&large.update(failing(&place, Failure::Changed))).is_empty(),
        "no scan without an end"
    );
    assert_eq!((large.failed(), large.stopped), (Some(CHANGING), true));
}

// DOC-28 (A6b read off the loop), A6W-51: while the watch tells of the file faster than a scan
// ends, the reads of the view go before the scan of each touch, and the lines show also while
// that scan runs.
#[test]
fn a_watch_faster_than_the_scans_still_shows_the_lines() {
    let text = text();
    let (mut large, cmds) = Large::open(3, "/docs/log.md".into(), SHAPE);
    assert!(large.show(40..42).is_empty());
    let mut scan = scan_in(&cmds);
    for _ in 0..5 {
        assert!(
            large.touched().is_empty(),
            "the scan that runs is not cancelled"
        );
        let reads = large.update(answer(&scan, &text));
        assert!(
            asks(&reads)
                .iter()
                .all(|ask| matches!(ask, Cmd::Read { .. })),
            "the reads go first: {reads:?}"
        );
        let next: Vec<Out> = [Part::Head, Part::Tail, Part::Place]
            .into_iter()
            .flat_map(|part| large.update(answer(&read_of(&reads, part), &text)))
            .collect();
        assert_eq!(shown(&large, 40..42), ["line 40", "line 41"]);
        scan = scan_in(&next);
        assert_eq!(
            shown(&large, 40..42),
            ["line 40", "line 41"],
            "the lines show while the scan runs"
        );
        assert_eq!(large.lines(), Some(100));
    }
}

// DOC-28 (A6b read off the loop), A6W-51: the scan of a touch that waits for the reads does not
// wait for a read that failed.
#[test]
fn a_failed_read_does_not_hold_back_the_scan_of_a_touch() {
    let text = text();
    let (mut large, cmds) = Large::open(3, "/docs/log.md".into(), SHAPE);
    large.show(40..42);
    large.touched();
    let reads = large.update(answer(&scan_in(&cmds), &text));
    large.update(answer(&read_of(&reads, Part::Head), &text));
    large.update(answer(&read_of(&reads, Part::Tail), &text));
    scan_in(&large.update(failing(
        &read_of(&reads, Part::Place),
        Failure::Failed("EIO".into()),
    )));
}

/// The text of `lines` lines of 9 bytes, `line 000` on.
fn long_text(lines: usize) -> String {
    (0..lines).map(|n| format!("line {n:03}\n")).collect()
}

// DOC-28 (A6b read off the loop), A6W-41: each scan that extends the scan before also checks the
// bytes of the budget of the blocks after the ones that the scan before checked, round the file,
// so that a rewrite of a block that no window holds is found after a bounded number of scans.
#[test]
fn each_scan_checks_the_next_blocks_in_turn() {
    let text = long_text(300);
    let (mut large, _) = scanned(&text);
    for spot in [0..1024, 1024..2048, 2048..2700, 0..1024] {
        let scan = scan_in(&large.touched());
        let Cmd::Index { held, .. } = &scan else {
            unreachable!()
        };
        assert!(held.contains(&spot), "{spot:?} in {held:?}");
        large.update(grown_scan(&scan, &text));
    }
}

// DOC-28 (A6b read off the loop), A6W-41, A6W-50: in a file that grows before each scan, the spot
// goes round the old length: once it reached the end, the next scan checks from 0 again.
#[test]
fn the_spot_starts_again_in_a_growing_file() {
    let mut text = long_text(300);
    let (mut large, _) = scanned(&text);
    for spot in [0..1024, 1024..2048, 2048..2718, 0..1024, 1024..2048] {
        let scan = scan_in(&large.touched());
        let Cmd::Index { held, .. } = &scan else {
            unreachable!()
        };
        assert!(held.contains(&spot), "{spot:?} in {held:?}");
        text.push_str("line xxx\n");
        large.update(grown_scan(&scan, &text));
    }
}

// DOC-28 (A6b read off the loop), A6W-40, A6W-53: the bytes of the read that saw a change are
// checked until a scan ends well, and not by the scans after it.
#[test]
fn a_good_scan_ends_the_doubt() {
    let text = long_text(300);
    let (mut large, _) = scanned(&text);
    let place = read_of(&large.show(200..202), Part::Place);
    let Cmd::Read { read, .. } = &place else {
        unreachable!()
    };
    let doubt = read.bytes.clone();
    let scan = scan_in(&large.update(failing(&place, Failure::Changed)));
    let Cmd::Index { held, .. } = &scan else {
        unreachable!()
    };
    assert!(held.contains(&doubt));
    large.update(answer(&scan, &text));
    let Cmd::Index { held, .. } = scan_in(&large.touched()) else {
        unreachable!()
    };
    assert!(!held.contains(&doubt), "{doubt:?} in {held:?}");
}

// DOC-28 (A6b read off the loop), A6W-43, A6W-53: a touch while a scan runs that then fails, or
// that stops the owner, still gives one more scan.
#[test]
fn a_touch_while_a_scan_fails_scans_once_more() {
    let (mut large, cmds) = Large::open(3, "/docs/log.md".into(), SHAPE);
    assert!(large.touched().is_empty());
    scan_in(&large.update(failing(&scan_in(&cmds), Failure::Failed("EIO".into()))));
    let (mut large, cmds) = Large::open(3, "/docs/log.md".into(), SHAPE);
    let mut scan = scan_in(&cmds);
    for _ in 1..RETRIES {
        scan = scan_in(&large.update(failing(&scan, Failure::Changed)));
    }
    assert!(large.touched().is_empty());
    scan_in(&large.update(failing(&scan, Failure::Changed)));
    assert!(!large.stopped, "the touch ends the stop");
}

// DOC-28 (A6b read off the loop), A6W-43: the watch that tells a change while a scan runs does
// not cancel it: the scan ends, and one more scan follows, from the scan that ended.
#[test]
fn a_touch_while_a_scan_runs_scans_once_more_after_it() {
    let text = text();
    let (mut large, cmds) = Large::open(3, "/docs/log.md".into(), SHAPE);
    assert!(
        large.touched().is_empty(),
        "the scan that runs is not cancelled"
    );
    assert!(large.touched().is_empty());
    let next = large.update(answer(&scan_in(&cmds), &text));
    let Cmd::Index {
        known: Some(known), ..
    } = scan_in(&next)
    else {
        panic!("one more scan: {next:?}")
    };
    assert_eq!(*known, scan_of(&text));
    assert!(
        asks(&next)
            .iter()
            .all(|ask| matches!(ask, Cmd::Index { .. })),
        "no read before it: {next:?}"
    );
    let reads = large.update(answer(&scan_in(&next), &text));
    read_of(&reads, Part::Head);
}

// DOC-28 (A6b read off the loop), A6W-43: after a stop, the scan of the watch and a good read show
// the document again.
#[test]
fn a_stopped_document_shows_again_after_the_watch() {
    let text = text();
    let (mut large, cmds) = Large::open(3, "/docs/log.md".into(), SHAPE);
    let mut scan = scan_in(&cmds);
    for _ in 1..RETRIES {
        scan = scan_in(&large.update(failing(&scan, Failure::Changed)));
    }
    large.update(failing(&scan, Failure::Changed));
    assert_eq!((large.failed(), large.lines()), (Some(CHANGING), None));
    let again = scan_in(&large.touched());
    let reads = large.update(answer(&again, &text));
    assert_eq!((large.failed(), large.lines()), (None, Some(100)));
    large.update(answer(&read_of(&reads, Part::Head), &text));
    assert_eq!(shown(&large, 0..2), ["line 00", "line 01"]);
}
