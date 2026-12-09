use super::*;

/// 100 lines of 8 bytes, `line 00` to `line 99`: 8 lines in a block of 64 bytes.
fn text() -> String {
    (0..100).map(|n| format!("line {n:02}\n")).collect()
}

/// A head and a tail of 128 bytes each, a ring of 768 bytes, a margin of 4 lines.
const SHAPE: Shape = Shape { budget: 1024, margin: 4 };

fn stamp_of(text: &str) -> Stamp {
    Stamp { len: text.len() as u64, modified: None, inode: None }
}

/// The commands of the scans and the reads among `cmds`.
fn asks(cmds: &[Cmd]) -> Vec<LargeCmd> {
    cmds.iter().filter_map(|cmd| if let Cmd::Large(ask) = cmd { Some(ask.clone()) } else { None }).collect()
}

/// The cancels among `cmds`.
fn cancels(cmds: &[Cmd]) -> Vec<(Task, Ticket)> {
    cmds.iter().filter_map(|cmd| if let Cmd::Cancel(task, ticket) = cmd { Some((*task, *ticket)) } else { None }).collect()
}

/// The one read of `kind` among `cmds`.
fn read_of(cmds: &[Cmd], kind: Kind) -> LargeCmd {
    let found: Vec<LargeCmd> = asks(cmds).into_iter().filter(|ask| matches!(ask, LargeCmd::Read { read, .. } if read.kind == kind)).collect();
    assert_eq!(found.len(), 1, "one read of {kind:?} in {cmds:?}");
    found[0].clone()
}

/// The answer that the runtime gives to `ask` for the file that holds `text`.
fn answer(ask: &LargeCmd, text: &str) -> LargeMsg {
    match ask.clone() {
        LargeCmd::Index { doc, ticket, .. } => {
            let mut index = LineIndex::new(64);
            index.push(text.as_bytes());
            LargeMsg::Indexed { doc, ticket, answer: Ok((index, stamp_of(text))) }
        }
        LargeCmd::Read { doc, ticket, read, .. } => {
            let bytes = text.as_bytes()[usize::try_from(read.bytes.start).unwrap()..usize::try_from(read.bytes.end).unwrap()].to_vec();
            LargeMsg::Read { doc, ticket, read, answer: Ok(bytes) }
        }
    }
}

/// The ticket of `ask`.
fn ticket_of(ask: &LargeCmd) -> Ticket {
    ask.task().1
}

/// The rows of `view` as words: the text of a line, or `loading`.
fn shown(large: &Large, view: Range<usize>) -> Vec<String> {
    large.rows(view).into_iter().map(|row| if let Row::Text(text) = row { text.into_owned() } else { "loading".into() }).collect()
}

/// A document whose scan ended, with the commands of its first reads.
fn scanned(text: &str) -> (Large, Vec<Cmd>) {
    let (mut large, cmds) = Large::open(3, "/docs/big.md".into(), SHAPE);
    let index = asks(&cmds);
    assert!(matches!(index.as_slice(), [LargeCmd::Index { doc: 3, .. }]), "{cmds:?}");
    let first = large.update(answer(&index[0], text));
    (large, first)
}

// A6b draft (read off the loop): the open asks for the scan; until it ends each line of the view
// is loading; then the head and the tail are read, and the place of the view when the view asks.
// Each line shows its text when the read that holds it ends.
#[test]
fn a_line_is_loading_until_its_read_ends() {
    let text = text();
    let (mut large, cmds) = Large::open(3, "/docs/big.md".into(), SHAPE);
    assert_eq!(shown(&large, 0..2), ["loading", "loading"]);
    assert_eq!(large.lines(), None);
    let first = large.update(answer(&asks(&cmds)[0], &text));
    assert_eq!(large.lines(), Some(100));
    let (head, tail) = (read_of(&first, Kind::Head), read_of(&first, Kind::Tail));
    let place = large.show(40..42);
    let place = read_of(&place, Kind::Place);
    assert_eq!(shown(&large, 40..42), ["loading", "loading"]);
    assert!(large.update(answer(&place, &text)).is_empty());
    assert_eq!(shown(&large, 40..42), ["line 40", "line 41"]);
    assert_eq!(shown(&large, 0..1), ["loading"]);
    large.update(answer(&head, &text));
    large.update(answer(&tail, &text));
    assert_eq!(shown(&large, 0..1), ["line 00"]);
    assert_eq!(shown(&large, 98..103), ["line 98", "line 99"], "no row past the end");
}

// A6b draft (read off the loop), TICKET-1, TICKET-6: a new view cancels the read of the place
// that waits; the late answer of the old read is dropped, and the answer of the new one shows.
#[test]
fn the_latest_read_of_the_place_wins() {
    let text = text();
    let (mut large, _) = scanned(&text);
    let old = read_of(&large.show(40..42), Kind::Place);
    let cmds = large.show(70..72);
    let new = read_of(&cmds, Kind::Place);
    assert_eq!(cancels(&cmds), [(Task::Large(3, Part::Place), ticket_of(&old))]);
    assert!(large.update(answer(&old, &text)).is_empty());
    assert_eq!(shown(&large, 40..42), ["loading", "loading"], "the stale answer is dropped");
    large.update(answer(&new, &text));
    assert_eq!(shown(&large, 70..72), ["line 70", "line 71"]);
}

// A6b draft (read off the loop), A6W-3: a read of an old view that ends after the read of the
// view now is dropped, and does not push the window of the view out of a ring that holds one.
#[test]
fn a_late_read_does_not_push_out_the_view() {
    let text = text();
    let (mut large, cmds) = Large::open(3, "/docs/big.md".into(), Shape { budget: 320, margin: 4 });
    large.update(answer(&asks(&cmds)[0], &text));
    let old = read_of(&large.show(40..42), Kind::Place);
    let new = read_of(&large.show(70..72), Kind::Place);
    large.update(answer(&new, &text));
    assert!(large.update(answer(&old, &text)).is_empty());
    assert_eq!(shown(&large, 70..72), ["line 70", "line 71"]);
    assert!(large.show(70..72).is_empty(), "the view asks for no read again");
}

// A6b draft (read off the loop): a view whose read waits asks for it once, and a view that a
// read of the head that waits holds asks for no read of the place.
#[test]
fn a_view_does_not_ask_twice() {
    let (mut large, first) = scanned(&text());
    assert!(large.show(1..3).is_empty(), "the read of the head holds the view");
    assert_eq!(asks(&large.show(40..42)).len(), 1);
    assert!(large.show(40..42).is_empty());
    assert_eq!(asks(&first).len(), 2);
}

// A6b draft (read off the loop): a file that changed after the scan, told by the runtime or by
// a read that ends short, makes the document scan again: the reads that wait are cancelled, the
// windows go, and the answers of the old scan and its reads are dropped.
#[test]
fn a_changed_file_is_scanned_again() {
    let text = text();
    let (mut large, first) = scanned(&text);
    let head = read_of(&first, Kind::Head);
    let place = read_of(&large.show(40..42), Kind::Place);
    let LargeMsg::Read { doc, ticket, read, .. } = answer(&place, &text) else { unreachable!() };
    let cmds = large.update(LargeMsg::Read { doc, ticket, read, answer: Err(Failure::Changed) });
    let index = asks(&cmds);
    assert!(matches!(index.as_slice(), [LargeCmd::Index { doc: 3, .. }]), "{cmds:?}");
    assert!(cancels(&cmds).contains(&(Task::Large(3, Part::Head), ticket_of(&head))));
    assert_eq!((large.lines(), shown(&large, 40..41)), (None, vec!["loading".to_string()]));
    assert!(large.update(answer(&head, &text)).is_empty(), "the read of the old scan is dropped");
    let longer = format!("{text}line 100\n");
    let again = large.update(answer(&index[0], &longer));
    assert_eq!(large.lines(), Some(101));
    // The view of before is read with the new scan; a short answer is a change too.
    let place = read_of(&again, Kind::Place);
    let LargeMsg::Read { doc, ticket, read, .. } = answer(&place, &longer) else { unreachable!() };
    let cmds = large.update(LargeMsg::Read { doc, ticket, read, answer: Ok(b"line".to_vec()) });
    assert!(matches!(asks(&cmds).as_slice(), [LargeCmd::Index { .. }]), "{cmds:?}");
}

// A6b draft (read off the loop), TICKET-1: an answer that the document does not wait for is
// dropped: the answer of an old scan, and a read that it did not ask for.
#[test]
fn an_answer_that_no_request_waits_for_is_dropped() {
    let text = text();
    let (mut large, cmds) = Large::open(3, "/docs/big.md".into(), SHAPE);
    let old = asks(&cmds)[0].clone();
    let LargeCmd::Index { doc, ticket, .. } = old.clone() else { unreachable!() };
    let again = asks(&large.update(LargeMsg::Indexed { doc, ticket, answer: Err(Failure::Changed) }));
    assert!(matches!(again.as_slice(), [LargeCmd::Index { .. }]), "a scan that saw a change runs again");
    assert!(large.update(answer(&old, &text)).is_empty());
    assert_eq!(large.lines(), None, "the old scan gives no windows");
    large.update(answer(&again[0], &text));
    assert!(large.update(answer(&old, &text)).is_empty(), "the old scan asks for no read");
    let ticket = Latest::<()>::default().start().0;
    let read = Read { kind: Kind::Place, bytes: 0..64 };
    assert!(large.update(LargeMsg::Read { doc: 3, ticket, read, answer: Err(Failure::Changed) }).is_empty());
    assert_eq!(large.lines(), Some(100));
}

// A6b draft (read off the loop): a file that does not read keeps its words for the view, and
// the lines stay loading.
#[test]
fn a_failed_read_is_told() {
    let (mut large, cmds) = Large::open(3, "/docs/gone.md".into(), SHAPE);
    let LargeCmd::Index { doc, ticket, .. } = asks(&cmds)[0].clone() else { unreachable!() };
    assert!(large.update(LargeMsg::Indexed { doc, ticket, answer: Err(Failure::Failed("not found".into())) }).is_empty());
    assert_eq!(large.failed(), Some("not found"));
    assert_eq!(shown(&large, 0..1), ["loading"]);
}

// A6b draft (read off the loop), TICKET-7: the close of a document cancels each request that
// waits.
#[test]
fn a_close_cancels_the_reads_that_wait() {
    let (mut large, first) = scanned(&text());
    let place = read_of(&large.show(40..42), Kind::Place);
    let mut cancelled = cancels(&large.close());
    cancelled.sort_by_key(|(task, _)| format!("{task:?}"));
    let head = (Task::Large(3, Part::Head), ticket_of(&read_of(&first, Kind::Head)));
    let tail = (Task::Large(3, Part::Tail), ticket_of(&read_of(&first, Kind::Tail)));
    assert_eq!(cancelled, [head, (Task::Large(3, Part::Place), ticket_of(&place)), tail]);
}
