use super::{Kind, Line, LineIndex, Range, Read, Refused, Shape, Windows};
use proptest::collection;
use proptest::prelude::ProptestConfig;
use proptest::test_runner::RngSeed;
use std::env;

/// The windows of `text` with index blocks of `block` bytes, none held yet.
fn windows_of(text: &str, budget: u64, margin: usize, block: u64) -> Windows {
    let mut index = LineIndex::new(block);
    index.push(text.as_bytes());
    Windows::new(index, Shape { budget, margin })
}

/// Does `read` on `text` and gives the windows its bytes.
fn fill(windows: &mut Windows, text: &str, read: &Read) {
    let bytes = text.as_bytes()[read.bytes.start as usize..read.bytes.end as usize].to_vec();
    windows
        .take(read, bytes)
        .expect("a read of the windows fits them");
}

/// Reads what `first_reads` asks for.
fn open(windows: &mut Windows, text: &str) {
    for read in windows.first_reads() {
        let read = planned(windows, read);
        fill(windows, text, &read);
    }
}

/// Reads for `view` until the windows hold it, at most `rounds` reads.
fn scroll(windows: &mut Windows, text: &str, view: Range<usize>, rounds: usize) -> usize {
    let mut step = || {
        windows
            .want(view.clone())
            .map(|read| planned(windows, read))
            .map(|read| fill(windows, text, &read))
    };
    (0..rounds).take_while(|_| step().is_some()).count()
}

/// `read`, a read that the windows planned, after a check of the rule of whole blocks (A6W-7): it
/// starts at a block start, and ends at a block end, at the end of the document, or inside its
/// first block when that block alone is longer than its window. A tail ends at the end (A6W-6).
fn planned(windows: &Windows, read: Read) -> Read {
    let (block, end) = (windows.index().block(), windows.index().bytes());
    let Range { start, end: stop } = read.bytes.clone();
    assert!(
        start.is_multiple_of(block),
        "{read:?} starts inside a block of {block}"
    );
    let first = stop - start <= windows.cap(read.kind)
        && windows.cap(read.kind) < block
        && stop < start + block;
    assert!(
        stop.is_multiple_of(block) || stop == end || first,
        "{read:?} ends inside a block of {block}"
    );
    assert!(
        read.kind != Kind::Tail || stop == end,
        "{read:?} is a tail that does not end at {end}"
    );
    read
}

/// The text of `n` lines `line <i>`, each ended by a newline: ten bytes a line.
fn numbered(n: usize) -> String {
    (0..n).map(|i| format!("line {i:04}\n")).collect()
}

fn held(text: &str) -> Line<'_> {
    Line::Held(text.into())
}

fn kinds(windows: &Windows) -> Vec<(Kind, Range<u64>)> {
    windows
        .held()
        .into_iter()
        .map(|window| (window.kind, window.bytes))
        .collect()
}

// DOC-27 (A6b windows): a document that fits the head is read once, and all its lines are held.
#[test]
fn a_small_document_is_one_read() {
    let text = "one\r\ntwo\nthree";
    let mut windows = windows_of(text, 1024, 10, 4);
    assert_eq!(
        windows.first_reads(),
        [Read {
            kind: Kind::Head,
            bytes: 0..14
        }]
    );
    open(&mut windows, text);
    assert_eq!(
        windows.lines(0..4).collect::<Vec<_>>(),
        [held("one"), held("two"), held("three"), Line::Past]
    );
    assert_eq!(windows.first_reads(), []);
    assert_eq!(windows.want(0..3), None);
}

// DOC-27 (A6b windows): an empty document asks for no read.
#[test]
fn an_empty_document_reads_nothing() {
    let windows = windows_of("", 1024, 10, 4);
    assert_eq!((windows.first_reads(), windows.want(0..10)), (vec![], None));
}

// DOC-27 (A6b windows): a large document holds its head and its tail in whole blocks, and not its
// middle, until a read of the blocks round the view.
#[test]
fn the_head_the_tail_and_the_place() {
    let text = numbered(1000);
    let mut windows = windows_of(&text, 800, 2, 16);
    open(&mut windows, &text);
    assert_eq!(
        kinds(&windows),
        [(Kind::Head, 0..48), (Kind::Tail, 9952..10000)]
    );
    assert_eq!(
        (windows.line(3), windows.line(4)),
        (held("line 0003"), Line::Cut("line 000".into()))
    );
    assert_eq!(
        (windows.line(995), windows.line(996)),
        (Line::NotRead, held("line 0996"))
    );
    assert_eq!(windows.line(500), Line::NotRead);
    let read = windows.want(500..510).expect("the middle is not held");
    assert_eq!(
        read,
        Read {
            kind: Kind::Place,
            bytes: 4976..5120
        }
    );
    fill(&mut windows, &text, &read);
    assert_eq!(windows.line(500), held("line 0500"));
    assert_eq!(windows.want(500..510), None);
}

// DOC-27 (A6b windows): the read of the place leaves out the lines at its ends that the head holds,
// and not those of a place window, which the read may push out of the ring.
#[test]
fn a_read_leaves_out_the_pinned_lines() {
    let text = numbered(1000);
    let mut windows = windows_of(&text, 8000, 5, 16);
    fill(
        &mut windows,
        &text,
        &Read {
            kind: Kind::Head,
            bytes: 0..1000,
        },
    );
    assert_eq!(
        windows.want(98..110),
        Some(Read {
            kind: Kind::Place,
            bytes: 992..1152
        })
    );
    let mut windows = windows_of(&text, 8000, 5, 16);
    fill(
        &mut windows,
        &text,
        &Read {
            kind: Kind::Place,
            bytes: 0..1000,
        },
    );
    assert_eq!(
        windows.want(98..110),
        Some(Read {
            kind: Kind::Place,
            bytes: 928..1152
        })
    );
}

// DOC-27 (A6b windows): a line longer than the ring is held as its start, and the windows read it
// once.
#[test]
fn a_line_longer_than_the_ring_is_cut() {
    let text = format!("a\n{}\nb\n", "x".repeat(100));
    let mut windows = windows_of(&text, 80, 0, 4);
    assert_eq!(scroll(&mut windows, &text, 1..2, 5), 1);
    assert_eq!(windows.line(1), Line::Cut("x".repeat(58).into()));
    assert!(windows.memory() <= 80);
}

// DOC-27, DOC-28 (A6b windows), A6W-1, A6W-90: a view of short lines that the ring cannot hold is
// read once: the lines that one read of the ring from the view holds, and no read again for the
// lines past its reach. A view whose lines are too long for one read gives each line a share of
// the ring instead, one read each: each line shows its start, and no read comes again.
#[test]
fn a_view_longer_than_the_ring_is_read_once() {
    let text = format!("a\n{}\nb\n", "x".repeat(100));
    let mut windows = windows_of(&text, 80, 0, 4);
    assert_eq!(scroll(&mut windows, &text, 1..3, 10), 2);
    assert_eq!(
        (windows.line(1), windows.line(2)),
        (Line::Cut("x".repeat(26).into()), held("b"))
    );
    let text = numbered(1000);
    let mut windows = windows_of(&text, 400, 2, 16);
    open(&mut windows, &text);
    assert_eq!(scroll(&mut windows, &text, 500..540, 10), 1);
    assert!((500..528).all(|line| windows.has(line)));
    assert_eq!(windows.line(539), Line::NotRead);
}

// DOC-27 (A6b windows), A6W-9: a line that no window holds is not read yet, and a line past the end
// of the document is past, also when the windows hold nothing: the view shows "loading" only for
// the first.
#[test]
fn a_line_not_read_is_apart_from_a_line_past_the_end() {
    let text = numbered(100);
    let mut windows = windows_of(&text, 800, 2, 16);
    assert_eq!(
        (windows.line(0), windows.line(99), windows.line(100)),
        (Line::NotRead, Line::NotRead, Line::Past)
    );
    open(&mut windows, &text);
    assert_eq!(
        windows.lines(48..52).collect::<Vec<_>>(),
        vec![Line::NotRead; 4]
    );
    assert_eq!(
        windows.lines(98..102).collect::<Vec<_>>(),
        [held("line 0098"), held("line 0099"), Line::Past, Line::Past]
    );
    let empty = windows_of("", 800, 2, 16);
    assert_eq!(empty.line(0), Line::Past);
}

// DOC-27 (A6b windows), A6W-6: the tail holds the end of the document; when the last block alone is
// longer than the pinned window, the document has no tail.
#[test]
fn the_tail_holds_the_end_or_is_not_read() {
    let text = numbered(100);
    let windows = windows_of(&text, 80, 1, 64);
    assert_eq!(
        windows.first_reads(),
        [Read {
            kind: Kind::Head,
            bytes: 0..10
        }]
    );
}

// DOC-27 (A6b windows), A6W-5: an empty read of a place keeps no window.
#[test]
fn an_empty_read_keeps_no_window() {
    let text = numbered(100);
    let mut windows = windows_of(&text, 800, 2, 16);
    (0..1000).for_each(|_| {
        windows
            .take(
                &Read {
                    kind: Kind::Place,
                    bytes: 16..16,
                },
                Vec::new(),
            )
            .expect("an empty read fits")
    });
    assert_eq!(windows.held(), []);
}

// DOC-27 (A6b windows): a line that a window cuts ends before a char that the cut splits, and
// before a `\r` that may start its terminator.
#[test]
fn a_cut_ends_at_a_whole_char() {
    let text = format!("{}\n", "é".repeat(40));
    let mut windows = windows_of(&text, 88, 0, 1);
    open(&mut windows, &text);
    assert_eq!(windows.line(0), Line::Cut("é".repeat(5).into()));
    let text = format!("{}\r\nb", "a".repeat(9));
    let mut windows = windows_of(&text, 80, 0, 4);
    windows
        .take(
            &Read {
                kind: Kind::Head,
                bytes: 0..10,
            },
            text.as_bytes()[..10].to_vec(),
        )
        .unwrap();
    assert_eq!(windows.line(0), Line::Cut("a".repeat(9).into()));
}

// DOC-27 (A6b windows): a read whose text is not as long as the read, or not at a block start, or
// longer than its window, keeps nothing.
#[test]
fn a_read_that_does_not_fit_keeps_nothing() {
    let text = numbered(100);
    let mut windows = windows_of(&text, 800, 2, 16);
    let place = |bytes| Read {
        kind: Kind::Place,
        bytes,
    };
    assert_eq!(
        windows.take(&place(0..10), b"short".to_vec()),
        Err(Refused::Length { read: 10, text: 5 })
    );
    assert_eq!(
        windows.take(&place(3..13), vec![b'x'; 10]),
        Err(Refused::Place)
    );
    assert_eq!(
        windows.take(&place(992..1012), vec![b'x'; 20]),
        Err(Refused::Place)
    );
    assert_eq!(
        windows.take(
            &Read {
                kind: Kind::Head,
                bytes: 0..110
            },
            vec![b'x'; 110]
        ),
        Err(Refused::Size)
    );
    assert_eq!(windows.held(), []);
}

proptest::proptest! {
    #![proptest_config(ProptestConfig { cases: 400, failure_persistence: None, rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)), ..ProptestConfig::default() })]

    // DOC-27, DOC-28 (A6b windows), A6W-1, A6W-4, A6W-7, A6W-90: while the user scrolls, the held
    // text is the text of the file, a walk over lines in a row finds what each look finds, the
    // memory stays within the budget, the head and the tail stay, each read is in whole blocks, and
    // each view settles in one read, or in one read for each of its lines when they get shares of
    // the ring: then `want` asks for nothing, and a line of the view is not held, whole or with a
    // block of its start, only when one read of the ring from the start of the view does not reach
    // it.
    #[test]
    fn the_windows_hold_the_file(
        lines in collection::vec("([a-zé\r]{0,30}|[a-zé]{0,300})(\r\n|\n)", 1..120),
        last in "[a-zé]{0,5}",
        budget in 16u64..600,
        margin in 0usize..6,
        block in 1u64..40,
        views in collection::vec((0usize..130, 1usize..12), 1..12),
    ) {
        let text = lines.concat() + &last;
        let mut windows = windows_of(&text, budget, margin, block);
        open(&mut windows, &text);
        let pinned: Vec<_> = windows.held().into_iter().filter(|held| held.kind != Kind::Place).collect();
        let expected: Vec<&str> = text.lines().collect();
        for (top, height) in views {
            let view = top..top + height;
            let rounds = scroll(&mut windows, &text, view.clone(), height + 2);
            proptest::prop_assert!(rounds <= height.max(1) && windows.want(view.clone()).is_none(), "view {:?} rounds {}", view, rounds);
            proptest::prop_assert!(windows.memory() <= budget);
            let shown = view.start.min(expected.len())..view.end.min(expected.len());
            let far = |line: usize| windows.index().reach(shown.start..line + 1).is_some_and(|reach| reach.end - reach.start + block > windows.cap(Kind::Place));
            let started = |line: usize| matches!(windows.line(line), Line::Cut(start) if start.len() as u64 + 5 >= block);
            let missed: Vec<usize> = shown.clone().filter(|&line| !windows.has(line) && !started(line) && !far(line)).collect();
            proptest::prop_assert!(missed.is_empty(), "view {:?}: lines {:?} are in reach and not held", view, missed);
            proptest::prop_assert_eq!(windows.line(expected.len()), Line::Past);
            let walk: Vec<_> = windows.lines(0..expected.len()).collect();
            for (n, line) in expected.iter().enumerate() {
                proptest::prop_assert_eq!(&walk[n], &windows.line(n));
                match windows.line(n) {
                    Line::Held(got) => proptest::prop_assert_eq!(got.as_ref(), *line),
                    Line::Cut(got) => proptest::prop_assert!(line.starts_with(got.as_ref())),
                    Line::NotRead => {}
                    Line::Past => proptest::prop_assert!(false, "line {} of {} is past the end", n, expected.len()),
                }
            }
            let still: Vec<_> = windows.held().into_iter().filter(|held| held.kind != Kind::Place).collect();
            proptest::prop_assert_eq!(&still, &pinned);
        }
    }
}

// DOC-28 (A6b read off the loop), A6W-21: the room of the ring is what its windows leave of it;
// a read that fits the room pushes out no window.
#[test]
fn the_room_is_what_the_windows_leave() {
    let text = numbered(1000);
    let mut windows = windows_of(&text, 800, 2, 16);
    let ring = windows.room();
    let read = windows.want(500..510).unwrap();
    fill(&mut windows, &text, &read);
    assert_eq!(windows.room(), ring - (read.bytes.end - read.bytes.start));
}

// DOC-28 (A6b read off the loop), A6W-20: an append grows the index and keeps the windows; the
// last line that the append goes on is no longer whole, and the tail is read again.
#[test]
fn an_append_keeps_the_windows() {
    let text = numbered(1000);
    let mut windows = windows_of(&text, 800, 2, 16);
    open(&mut windows, &text);
    let read = windows.want(500..510).unwrap();
    fill(&mut windows, &text, &read);
    let longer = format!("{text}line 1000\n");
    let mut index = LineIndex::new(16);
    index.push(longer.as_bytes());
    assert!(windows.grow(index));
    assert_eq!(
        (windows.line(500), windows.line(1000)),
        (held("line 0500"), Line::NotRead)
    );
    assert_eq!(
        kinds(&windows)
            .iter()
            .filter(|(kind, _)| *kind == Kind::Tail)
            .count(),
        0
    );
    assert_eq!(
        windows
            .first_reads()
            .iter()
            .map(|read| read.kind)
            .collect::<Vec<_>>(),
        [Kind::Tail]
    );
    let mut other = LineIndex::new(8);
    other.push(longer.as_bytes());
    assert!(!windows.grow(other), "an index of another block is refused");
    assert!(
        !windows.grow(LineIndex::new(16)),
        "an index of fewer bytes is refused"
    );
}
