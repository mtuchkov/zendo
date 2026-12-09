use super::*;
use crate::core::app::Latest;
use crate::test_folder;
use crate::text::windows::{Kind, Read};

/// A folder of the test with the file `doc.md` that holds `text`.
fn file_with(name: &str, text: &str) -> std::path::PathBuf {
    let folder = test_folder::temp(name);
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("doc.md");
    std::fs::write(&path, text).unwrap();
    path
}

// A6b draft (read off the loop): a read gives the bytes of its range and only them, while the
// file is the file of the scan.
#[test]
fn a_read_gives_the_bytes_of_its_range() {
    let path = file_with("zendo-range-read", "one\ntwo\nthree\n");
    let (index, stamp) = scan(&path).unwrap();
    assert_eq!((index.lines(), stamp.len), (3, 14));
    assert_eq!(read_range(&path, 4..8, stamp).unwrap(), b"two\n");
    assert_eq!(read_range(&path, 0..14, stamp).unwrap(), b"one\ntwo\nthree\n");
}

// A6b draft (read off the loop): a read past the end of a file of the same stamp ends short: the
// file is not the file of the index, and the read says so.
#[test]
fn a_short_read_is_a_changed_file() {
    let path = file_with("zendo-range-read-short", "one\ntwo\n");
    let (_, stamp) = scan(&path).unwrap();
    assert_eq!(read_range(&path, 4..12, stamp), Err(Failure::Changed));
}

// A6b draft (read off the loop): a file that another program wrote after the scan answers
// `Changed`, not the bytes of the new text.
#[test]
fn a_file_changed_after_the_scan_answers_changed() {
    let path = file_with("zendo-range-read-changed", "one\ntwo\n");
    let (_, stamp) = scan(&path).unwrap();
    std::fs::write(&path, "one\ntwo\nthree\n").unwrap();
    assert_eq!(read_range(&path, 0..4, stamp), Err(Failure::Changed));
}

// A6b draft (read off the loop), A6W-2: a change that keeps the size is seen by the time of the
// change: the text of the new file is not taken for the text of the scan.
#[test]
fn a_change_of_the_same_size_answers_changed() {
    let path = file_with("zendo-range-read-same-size", "one\ntwo\n");
    let (_, stamp) = scan(&path).unwrap();
    std::fs::write(&path, "one\nTWO\n").unwrap();
    let later = stamp.modified.unwrap() + std::time::Duration::from_secs(5);
    std::fs::File::options().write(true).open(&path).unwrap().set_modified(later).unwrap();
    assert_eq!(read_range(&path, 4..8, stamp), Err(Failure::Changed));
}

// A6b draft (read off the loop), A6W-2: a file that a rename put in the place of the scanned one
// is another file, also with the same size and time of change.
#[cfg(unix)]
#[test]
fn a_file_put_in_place_by_a_rename_answers_changed() {
    let path = file_with("zendo-range-read-renamed", "one\ntwo\n");
    let (_, stamp) = scan(&path).unwrap();
    let other = path.with_file_name("other.md");
    std::fs::write(&other, "one\nTWO\n").unwrap();
    std::fs::File::options().write(true).open(&other).unwrap().set_modified(stamp.modified.unwrap()).unwrap();
    std::fs::rename(&other, &path).unwrap();
    assert_eq!(read_range(&path, 4..8, stamp), Err(Failure::Changed));
}

// A6b draft (read off the loop): a file that is not there answers the error of the read, for the
// scan and for a read.
#[test]
fn a_missing_file_fails() {
    let folder = test_folder::temp("zendo-range-read-missing");
    let path = folder.join("gone.md");
    assert!(matches!(scan(&path), Err(Failure::Failed(_))));
    let stamp = Stamp { len: 4, modified: None, inode: None };
    assert!(matches!(read_range(&path, 0..4, stamp), Err(Failure::Failed(_))));
}

// A6b draft (read off the loop): the command of a read answers with its document, its ticket and
// its read, and the command of the scan with the index.
#[test]
fn a_command_answers_with_its_ticket() {
    let path = file_with("zendo-range-read-command", "one\ntwo\n");
    let ticket = Latest::<()>::default().start().0;
    let LargeMsg::Indexed { doc: 7, ticket: indexed, answer: Ok((index, stamp)) } = perform(LargeCmd::Index { doc: 7, ticket, path: path.clone() }) else { panic!("no index") };
    assert_eq!((indexed, index.lines()), (ticket, 2));
    let read = Read { kind: Kind::Head, bytes: 0..8 };
    let answer = perform(LargeCmd::Read { doc: 7, ticket, path, read: read.clone(), stamp });
    assert!(matches!(answer, LargeMsg::Read { doc: 7, ticket: t, read: r, answer: Ok(text) } if t == ticket && r == read && text == b"one\ntwo\n"));
}
