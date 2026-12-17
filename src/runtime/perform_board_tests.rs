//! The cursor of the journal of the board on a journal in a folder of each test (ADR 0021).
use std::path::{Path, PathBuf};

use super::{Ask, BoardAsk, Cursor, Journal, Link};
use crate::board;
use crate::core::shared::board::{self as shared_board, Event, How, Kind, Line};
use crate::runtime::test_folder;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;

/// A clean folder for the journal of the test `name`.
fn folder(name: &str) -> PathBuf {
    let dir = test_folder::temp(&format!("zendo-perform-board-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A message of session 1 to session 2 of the kind `kind`, with the id `id`.
fn message(id: &str, kind: Kind) -> Event {
    Event::Msg(shared_board::Msg {
        id: id.into(),
        repo: "r".into(),
        from: 1,
        to: Some("session:2".into()),
        kind,
        status: None,
        in_reply_to: None,
        reply_to: None,
        text: format!("text {id}"),
    })
}

/// The messages of one poll of the journal in `dir` with the ticket `ticket`: the messages of
/// the board link, with no wrap (ADR 0043).
fn poll(cursor: &mut Cursor, dir: &Path, ticket: u64) -> Vec<Link> {
    cursor.run(vec![Ask {
        dir: dir.to_path_buf(),
        ticket,
        ask: BoardAsk::Poll,
    }])
}

/// The ids of the messages in the lines of `lines`.
fn ids(lines: &[Line]) -> Vec<&str> {
    lines
        .iter()
        .filter_map(|line| {
            if let Event::Msg(m) = &line.ev {
                Some(m.id.as_str())
            } else {
                None
            }
        })
        .collect()
}

// ADR 0021, BOARD-1: a peer compacts the journal between the moment the cursor knows the file
// and the read of its lines. The read takes the place and the lines from one file: the lines
// after the place, none lost and none twice; the next read starts the new file again.
#[test]
fn a_compaction_during_a_read_loses_no_line_and_gives_none_twice() {
    let dir = folder("compaction-during-read");
    let journal = Journal::at(&dir);
    // An answer that was delivered a day ago: the compaction drops it, and the new file is
    // shorter before the place of the cursor.
    let old = [
        message("x", Kind::Answer),
        Event::Claim {
            msg: "x".into(),
            to: 2,
            how: How::Delivered,
        },
    ];
    journal
        .append_lines(&old.map(|ev| Line { at: 0, ev }))
        .unwrap();
    journal.append(&[message("a", Kind::Question)]).unwrap();
    let mut cursor = Cursor::default();
    assert!(
        matches!(&poll(&mut cursor, &dir, 1)[..], [Link::Restart(lines), Link::Done { .. }] if ids(lines) == ["x", "a"])
    );
    journal
        .append(&[message("b", Kind::Question), message("c", Kind::Question)])
        .unwrap();
    let peer = dir.clone();
    Journal::on_read(move || Journal::at(&peer).compact(board::now_ms()).unwrap());
    let news = poll(&mut cursor, &dir, 2);
    assert!(
        matches!(&news[..], [Link::Events(lines), Link::Done { ticket: 2, .. }] if ids(lines) == ["b", "c"]),
        "the lines after the place: {news:?}"
    );
    let news = poll(&mut cursor, &dir, 3);
    assert!(
        matches!(&news[..], [Link::Restart(lines), Link::Done { ticket: 3, .. }] if ids(lines) == ["a", "b", "c"]),
        "the new file from its start: {news:?}"
    );
    assert!(
        matches!(
            &poll(&mut cursor, &dir, 4)[..],
            [Link::Done { ticket: 4, .. }]
        ),
        "nothing comes twice"
    );
}

// ADR 0021, BOARD-1: a new file can take the id of an old one, as an inode that two compactions
// with no read between them free and take again. The cursor sees that the line before its place
// is another one, and starts the journal again: no line comes twice.
#[test]
fn a_new_file_with_the_id_of_the_old_one_starts_again() {
    let dir = folder("same-id");
    let journal = Journal::at(&dir);
    journal.append(&[message("a", Kind::Question)]).unwrap();
    let mut cursor = Cursor::default();
    assert!(
        matches!(&poll(&mut cursor, &dir, 1)[..], [Link::Restart(lines), Link::Done { .. }] if ids(lines) == ["a"])
    );
    // The same file, written again in place: a line of the same length before the old place.
    let at = journal.read()[0].at;
    let line = |id: &str| {
        format!(
            "{}\n",
            serde_json::to_string(&Line {
                at,
                ev: message(id, Kind::Question)
            })
            .unwrap()
        )
    };
    let (before, text) = (journal.stamp(), [line("y"), line("a"), line("b")].concat());
    OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(dir.join("journal.jsonl"))
        .and_then(|mut f| Write::write_all(&mut f, text.as_bytes()))
        .unwrap();
    assert_eq!(journal.stamp().0, before.0, "the file keeps its id");
    let news = poll(&mut cursor, &dir, 2);
    assert!(
        matches!(&news[..], [Link::Restart(lines), Link::Done { ticket: 2, .. }] if ids(lines) == ["y", "a", "b"]),
        "the journal starts again: {news:?}"
    );
}

// ADR 0043, COMP-6: a batch of the board answers with the messages of the board link only, and
// the failure of the guard apart from them (COMMAND-10); the sink of the board link wraps them.
const _: fn(&mut Cursor, Vec<Ask>) -> Vec<Link> = Cursor::run;
const _: fn(&mut Cursor, Vec<Ask>) -> super::Batch = Cursor::batch;
