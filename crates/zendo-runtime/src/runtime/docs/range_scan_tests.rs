use super::{Failure, File, LineIndex, Path, Scan, SeekFrom, Sum, scan, scan_open, stamp};
use crate::runtime::platform::abort;
use crate::text::windows::BLOCK;
use std::fs::OpenOptions;
use std::io::Seek;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::{fs, slice};
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

/// A folder of the test with the file `doc.md` that holds `text`.
fn file_with(name: &str, text: &[u8]) -> PathBuf {
    let folder = test_folder::temp(name);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("doc.md");
    fs::write(&path, text).unwrap();
    path
}

fn append(path: &Path, text: &[u8]) {
    use std::io::Write;
    OpenOptions::new()
        .append(true)
        .open(path)
        .unwrap()
        .write_all(text)
        .unwrap();
}

/// Writes `text` over the bytes of the file from `at`, in place: the inode stays.
fn write_at(path: &Path, at: u64, text: &[u8]) {
    use std::io::Write;
    let mut file = OpenOptions::new().write(true).open(path).unwrap();
    file.seek(SeekFrom::Start(at)).unwrap();
    file.write_all(text).unwrap();
}

/// A text of `blocks` blocks of the index and `extra` bytes, with lines that cross the blocks.
fn long(blocks: usize, extra: usize) -> Vec<u8> {
    let line = format!("{}\n", "x".repeat(999)).into_bytes();
    line.iter()
        .copied()
        .cycle()
        .take(blocks * BLOCK as usize + extra)
        .collect()
}

fn whole(path: &Path) -> Scan {
    scan(path, None, &[]).unwrap().scan
}

// A6b draft (read off the loop), A6W-22: the scan gives the index, the stamp, and the sum of the
// bytes of each block, the last block as far as the file goes, also when a line crosses a chunk.
#[test]
fn the_scan_sums_each_block() {
    let text = long(2, 100);
    let path = file_with("zendo-range-scan", &text);
    let found = scan(&path, None, &[]).unwrap();
    let mut index = LineIndex::default();
    index.push(&text);
    assert_eq!(
        (
            found.scan.index,
            found.grown,
            found.more,
            found.scan.stamp.len
        ),
        (index, false, false, text.len() as u64)
    );
    let sums: Vec<u64> = text.chunks(BLOCK as usize).map(Sum::of).collect();
    assert_eq!(found.scan.sums, sums);
}

// A6b draft (read off the loop), A6W-20: a file that only grew is read from its old end: the scan
// is the scan of the whole file, and says that it grew.
#[test]
fn an_append_extends_the_scan() {
    let path = file_with("zendo-range-scan-append", &long(1, 100));
    let first = whole(&path);
    append(&path, &long(1, 7));
    let found = scan(&path, Some(first), slice::from_ref(&(0..BLOCK))).unwrap();
    assert!(found.grown);
    assert_eq!(found.scan, whole(&path));
}

// A6b draft (read off the loop), A6W-20, A6W-30: a file whose old last part changed, a file put in
// its place, or a file that did not grow is scanned whole.
#[test]
fn a_change_before_the_old_end_scans_the_whole_file() {
    let text = long(1, 100);
    let path = file_with("zendo-range-scan-changed", &text);
    let first = whole(&path);
    write_at(&path, text.len() as u64 - 1, b"y");
    append(&path, b"more\n");
    let found = scan(&path, Some(first.clone()), &[]).unwrap();
    assert!(!found.grown);
    assert_eq!(found.scan, whole(&path));
    fs::write(&path, &text).unwrap();
    assert!(
        !scan(&path, Some(first.clone()), &[]).unwrap().grown,
        "a file of the same size"
    );
    let other = path.with_file_name("other.md");
    fs::write(&other, [&text[..], b"more\n"].concat()).unwrap();
    fs::rename(&other, &path).unwrap();
    assert!(
        !scan(&path, Some(first), &[]).unwrap().grown,
        "another file"
    );
}

// A6b draft (read off the loop), A6W-30: a rewrite in place of a block that a window holds, plus
// an append, is no append: the file is scanned whole. A block that no window holds is checked by
// its read.
#[test]
fn a_rewrite_of_a_held_block_and_an_append_scans_the_whole_file() {
    let path = file_with("zendo-range-scan-held", &long(2, 100));
    let first = whole(&path);
    write_at(&path, 0, b"YYYY");
    append(&path, &long(1, 0));
    let found = scan(&path, Some(first.clone()), slice::from_ref(&(0..BLOCK / 2))).unwrap();
    assert!(!found.grown);
    assert_eq!(found.scan, whole(&path));
    assert!(
        scan(&path, Some(first), slice::from_ref(&(BLOCK..2 * BLOCK)))
            .unwrap()
            .grown,
        "block 0 is checked by its read"
    );
}

// A6b draft (read off the loop), A6W-30: when the old length ends on a block edge, the block
// before the edge is checked.
#[test]
fn the_last_whole_block_is_checked() {
    let text = long(2, 0);
    let path = file_with("zendo-range-scan-edge", &text);
    let first = whole(&path);
    write_at(&path, text.len() as u64 - 4, b"\n\n\n\n");
    append(&path, b"more\n");
    assert!(!scan(&path, Some(first), &[]).unwrap().grown);
}

// A6b draft (read off the loop), A6W-31: a file that grows while its scan runs is no change: the
// scan holds the bytes up to the length at its start, and tells that there is more.
#[test]
fn a_file_that_grows_during_its_scan_has_more() {
    let text = long(1, 100);
    let path = file_with("zendo-range-scan-grows", &text);
    let file = File::open(&path).unwrap();
    let before = stamp(&file.metadata().unwrap());
    append(&path, b"more\n");
    let found = scan_open(file, &path, before, (None, &[])).unwrap();
    assert!(found.more && !found.grown);
    assert_eq!(
        (found.scan.stamp, found.scan.index.bytes()),
        (before, text.len() as u64)
    );
    let file = File::open(&path).unwrap();
    let before = stamp(&file.metadata().unwrap());
    // The rewrite again until the clock of the file system moves the stamp.
    waits::wait_until("the stamp of the rewritten file moves", || {
        write_at(&path, 0, b"y");
        stamp(&fs::metadata(&path).unwrap()) != before
    });
    assert_eq!(
        scan_open(file, &path, before, (None, &[])).err(),
        Some(Failure::Changed),
        "a rewrite is a change"
    );
}

// A6b draft (read off the loop), A6W-21, TICKET-10: a scan whose task the core cancelled stops.
#[test]
fn a_cancelled_scan_stops() {
    let path = file_with("zendo-range-scan-stop", &long(1, 100));
    let flag = Arc::new(AtomicBool::new(true));
    let answer = abort::running(Some(flag), || scan(&path, None, &[]));
    assert_eq!(
        answer.err(),
        Some(Failure::Failed("the scan was cancelled".into()))
    );
}
