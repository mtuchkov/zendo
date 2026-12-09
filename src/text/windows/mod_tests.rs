use super::*;

/// The windows of `text` with index blocks of `block` bytes, none held yet.
fn windows_of(text: &str, budget: u64, margin: usize, block: u64) -> Windows {
    let mut index = LineIndex::new(block);
    index.push(text.as_bytes());
    Windows::new(index, Shape { budget, margin })
}

/// Does `read` on `text` and gives the windows its bytes.
fn fill(windows: &mut Windows, text: &str, read: &Read) {
    let bytes = text.as_bytes()[read.bytes.start as usize..read.bytes.end as usize].to_vec();
    windows.take(read, bytes).expect("a read of the windows fits them");
}

/// Reads what `first_reads` asks for.
fn open(windows: &mut Windows, text: &str) {
    windows.first_reads().iter().for_each(|read| fill(windows, text, read));
}

/// Reads for `view` until the windows hold it, at most `rounds` reads.
fn scroll(windows: &mut Windows, text: &str, view: Range<usize>, rounds: usize) -> usize {
    (0..rounds).take_while(|_| windows.want(view.clone()).map(|read| fill(windows, text, &read)).is_some()).count()
}

/// The text of `n` lines `line <i>`, each ended by a newline: ten bytes a line.
fn numbered(n: usize) -> String {
    (0..n).map(|i| format!("line {i:04}\n")).collect()
}

fn held(text: &str) -> Line<'_> {
    Line::Held(text.into())
}

fn kinds(windows: &Windows) -> Vec<(Kind, Range<u64>)> {
    windows.held().into_iter().map(|window| (window.kind, window.bytes)).collect()
}

// A6b draft (windows): a document that fits the head is read once, and all its lines are held.
#[test]
fn a_small_document_is_one_read() {
    let text = "one\r\ntwo\nthree";
    let mut windows = windows_of(text, 1024, 10, 4);
    assert_eq!(windows.first_reads(), [Read { kind: Kind::Head, bytes: 0..14 }]);
    open(&mut windows, text);
    assert_eq!(windows.lines(0..4).collect::<Vec<_>>(), [held("one"), held("two"), held("three"), Line::NotHeld]);
    assert_eq!(windows.first_reads(), []);
    assert_eq!(windows.want(0..3), None);
}

// A6b draft (windows): an empty document asks for no read.
#[test]
fn an_empty_document_reads_nothing() {
    let windows = windows_of("", 1024, 10, 4);
    assert_eq!((windows.first_reads(), windows.want(0..10)), (vec![], None));
}

// A6b draft (windows): a large document holds its head and its tail in whole blocks, and not its
// middle, until a read of the blocks round the view.
#[test]
fn the_head_the_tail_and_the_place() {
    let text = numbered(1000);
    let mut windows = windows_of(&text, 800, 2, 16);
    open(&mut windows, &text);
    assert_eq!(kinds(&windows), [(Kind::Head, 0..48), (Kind::Tail, 9952..10000)]);
    assert_eq!((windows.line(3), windows.line(4)), (held("line 0003"), Line::Cut("line 000".into())));
    assert_eq!((windows.line(995), windows.line(996)), (Line::NotHeld, held("line 0996")));
    assert_eq!(windows.line(500), Line::NotHeld);
    let read = windows.want(500..510).expect("the middle is not held");
    assert_eq!(read, Read { kind: Kind::Place, bytes: 4976..5120 });
    fill(&mut windows, &text, &read);
    assert_eq!(windows.line(500), held("line 0500"));
    assert_eq!(windows.want(500..510), None);
}

// A6b draft (windows): the read of the place leaves out the lines at its ends that the head holds,
// and not those of a place window, which the read may push out of the ring.
#[test]
fn a_read_leaves_out_the_pinned_lines() {
    let text = numbered(1000);
    let mut windows = windows_of(&text, 8000, 5, 16);
    fill(&mut windows, &text, &Read { kind: Kind::Head, bytes: 0..1000 });
    assert_eq!(windows.want(98..110), Some(Read { kind: Kind::Place, bytes: 992..1152 }));
    let mut windows = windows_of(&text, 8000, 5, 16);
    fill(&mut windows, &text, &Read { kind: Kind::Place, bytes: 0..1000 });
    assert_eq!(windows.want(98..110), Some(Read { kind: Kind::Place, bytes: 928..1152 }));
}

// A6b draft (windows): a line longer than the ring is held as its start, and the windows read it
// once.
#[test]
fn a_line_longer_than_the_ring_is_cut() {
    let text = format!("a\n{}\nb\n", "x".repeat(100));
    let mut windows = windows_of(&text, 80, 0, 4);
    assert_eq!(scroll(&mut windows, &text, 1..2, 5), 1);
    assert_eq!(windows.line(1), Line::Cut("x".repeat(58).into()));
    assert!(windows.memory() <= 80);
}

// A6b draft (windows): a line that a window cuts ends before a char that the cut splits, and
// before a `\r` that may start its terminator.
#[test]
fn a_cut_ends_at_a_whole_char() {
    let text = format!("{}\n", "é".repeat(40));
    let mut windows = windows_of(&text, 88, 0, 1);
    open(&mut windows, &text);
    assert_eq!(windows.line(0), Line::Cut("é".repeat(5).into()));
    let text = format!("{}\r\nb", "a".repeat(9));
    let mut windows = windows_of(&text, 80, 0, 4);
    windows.take(&Read { kind: Kind::Head, bytes: 0..10 }, text.as_bytes()[..10].to_vec()).unwrap();
    assert_eq!(windows.line(0), Line::Cut("a".repeat(9).into()));
}

// A6b draft (windows): a read whose text is not as long as the read, or not at a block start, or
// longer than its window, keeps nothing.
#[test]
fn a_read_that_does_not_fit_keeps_nothing() {
    let text = numbered(100);
    let mut windows = windows_of(&text, 800, 2, 16);
    let place = |bytes| Read { kind: Kind::Place, bytes };
    assert_eq!(windows.take(&place(0..10), b"short".to_vec()), Err(Refused::Length { read: 10, text: 5 }));
    assert_eq!(windows.take(&place(3..13), vec![b'x'; 10]), Err(Refused::Place));
    assert_eq!(windows.take(&place(992..1012), vec![b'x'; 20]), Err(Refused::Place));
    assert_eq!(windows.take(&Read { kind: Kind::Head, bytes: 0..110 }, vec![b'x'; 110]), Err(Refused::Size));
    assert_eq!(windows.held(), []);
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig { cases: 400, failure_persistence: None, ..proptest::prelude::ProptestConfig::default() })]

    // A6b draft (windows): while the user scrolls, the held text is the text of the file, a walk
    // over lines in a row finds what each look finds, the memory stays within the budget, the
    // head and the tail stay, and each view that fits the ring is held after one read.
    #[test]
    fn the_windows_hold_the_file(
        lines in proptest::collection::vec("[a-zé\r]{0,30}(\r\n|\n)", 1..120),
        last in "[a-zé]{0,5}",
        budget in 40u64..2000,
        margin in 0usize..6,
        block in 1u64..40,
        views in proptest::collection::vec((0usize..130, 1usize..8), 1..12),
    ) {
        let text = lines.concat() + &last;
        let mut windows = windows_of(&text, budget, margin, block);
        open(&mut windows, &text);
        let pinned: Vec<_> = windows.held().into_iter().filter(|held| held.kind != Kind::Place).collect();
        let expected: Vec<&str> = text.lines().collect();
        for (top, height) in views {
            let view = top..top + height;
            let rounds = scroll(&mut windows, &text, view.clone(), 4);
            proptest::prop_assert!(windows.memory() <= budget);
            let shown = view.start.min(expected.len())..view.end.min(expected.len());
            let reach = windows.index().reach(shown.clone()).map_or(0, |reach| reach.end - reach.start);
            let fits = reach + block <= windows.cap(Kind::Place);
            proptest::prop_assert!(!fits || (rounds <= 1 && shown.clone().all(|line| windows.has(line))), "view {:?} rounds {}", view, rounds);
            let walk: Vec<_> = windows.lines(0..expected.len()).collect();
            for (n, line) in expected.iter().enumerate() {
                proptest::prop_assert_eq!(&walk[n], &windows.line(n));
                match windows.line(n) {
                    Line::Held(got) => proptest::prop_assert_eq!(got.as_ref(), *line),
                    Line::Cut(got) => proptest::prop_assert!(line.starts_with(got.as_ref())),
                    Line::NotHeld => {}
                }
            }
            let still: Vec<_> = windows.held().into_iter().filter(|held| held.kind != Kind::Place).collect();
            proptest::prop_assert_eq!(&still, &pinned);
        }
    }
}

