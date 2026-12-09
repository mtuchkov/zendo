use super::*;
use crate::test_folder;

/// A folder of the test with the file `doc.md` that holds `text`.
fn file_with(name: &str, text: &[u8]) -> std::path::PathBuf {
    let folder = test_folder::temp(name);
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("doc.md");
    std::fs::write(&path, text).unwrap();
    path
}

fn append(path: &Path, text: &[u8]) {
    use std::io::Write;
    std::fs::OpenOptions::new().append(true).open(path).unwrap().write_all(text).unwrap();
}

/// A text of `blocks` and a half blocks of the index, with lines that cross the blocks.
fn long(blocks: usize) -> Vec<u8> {
    let line = format!("{}\n", "x".repeat(1000));
    line.repeat((blocks * crate::text::windows::BLOCK as usize + crate::text::windows::BLOCK as usize / 2) / line.len()).into_bytes()
}

// A6b draft (read off the loop), A6W-22: the scan gives the index, the stamp, and the sum of the
// bytes of each block, the last block as far as the file goes, also when a line crosses a chunk.
#[test]
fn the_scan_sums_each_block() {
    let text = long(2);
    let path = file_with("zendo-range-scan", &text);
    let (scan, grown) = scan(&path, None).unwrap();
    let mut index = LineIndex::default();
    index.push(&text);
    assert_eq!((scan.index, grown, scan.stamp.len), (index, false, text.len() as u64));
    let sums: Vec<u64> = text.chunks(crate::text::windows::BLOCK as usize).map(Sum::of).collect();
    assert_eq!(scan.sums, sums);
}

// A6b draft (read off the loop), A6W-20: a file that only grew is read from its old end: the scan
// is the scan of the whole file, and says that it grew.
#[test]
fn an_append_extends_the_scan() {
    let text = long(1);
    let path = file_with("zendo-range-scan-append", &text);
    let (first, _) = scan(&path, None).unwrap();
    append(&path, &long(1));
    let (grown, extended) = scan(&path, Some(first)).unwrap();
    let (whole, _) = scan(&path, None).unwrap();
    assert!(extended);
    assert_eq!(grown, whole);
}

// A6b draft (read off the loop), A6W-20: a file whose old last block changed, a file put in its
// place, or a file that did not grow is scanned whole.
#[test]
fn a_change_before_the_old_end_scans_the_whole_file() {
    let text = long(1);
    let path = file_with("zendo-range-scan-changed", &text);
    let (first, _) = scan(&path, None).unwrap();
    let mut changed = text.clone();
    *changed.last_mut().unwrap() = b'y';
    changed.extend_from_slice(b"more\n");
    std::fs::write(&path, &changed).unwrap();
    let (again, extended) = scan(&path, Some(first.clone())).unwrap();
    assert!(!extended);
    assert_eq!(again, scan(&path, None).unwrap().0);
    std::fs::write(&path, &text).unwrap();
    assert!(!scan(&path, Some(first.clone())).unwrap().1, "a file of the same size");
    let other = path.with_file_name("other.md");
    std::fs::write(&other, [&text[..], b"more\n"].concat()).unwrap();
    std::fs::rename(&other, &path).unwrap();
    assert!(!scan(&path, Some(first)).unwrap().1, "another file");
}

// A6b draft (read off the loop), A6W-21, TICKET-10: a scan whose task the core cancelled stops.
#[test]
fn a_cancelled_scan_stops() {
    let path = file_with("zendo-range-scan-stop", &long(1));
    let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let answer = super::super::abort::running(Some(flag), || scan(&path, None));
    assert_eq!(answer, Err(Failure::Failed("the scan was cancelled".into())));
}
