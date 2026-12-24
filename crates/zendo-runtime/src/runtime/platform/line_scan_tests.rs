use super::{LineIndex, SCAN_BUFFER, index_file};
use std::fs;
use zendo_test_support::test_folder;

// A6b draft (windows): one streaming scan of a file gives the index of its text, also when a
// line crosses the buffer of the scan.
#[test]
fn the_scan_indexes_the_file() {
    let folder = test_folder::temp("zendo-line-scan");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("note.md");
    let line = format!("{}\r\n", "x".repeat(SCAN_BUFFER / 3));
    let text = line.repeat(10) + "end";
    fs::write(&path, &text).unwrap();
    let index = index_file(&path).unwrap();
    let mut expected = LineIndex::default();
    expected.push(text.as_bytes());
    assert_eq!(index, expected);
    assert_eq!((index.lines(), index.bytes()), (11, text.len() as u64));
}

// A6b draft (windows): a file that is not there gives the error of the read, not an index.
#[test]
fn a_missing_file_has_no_index() {
    let folder = test_folder::temp("zendo-line-scan-missing");
    assert!(index_file(&folder.join("gone.md")).is_err());
}
