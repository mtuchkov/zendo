use std::time::{Duration, SystemTime};

use super::Draft;
use crate::core::shared::large_read::{Scan, Stamp};
use crate::text::windows::LineIndex;

/// A scan of `text` with blocks of 64 bytes; the sum of a block is the sum of its bytes, which the
/// change of a letter changes.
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
            modified: Some(SystemTime::UNIX_EPOCH),
            ..Stamp::default()
        },
    }
}

fn text() -> String {
    (0..100).map(|n| format!("line {n}\n")).collect()
}

// A6b (user, 2026-12-09), A6W-102: the edits of a draft count the lines of its scan, and keep its
// bytes: an edit changes the lines of the document, not the lines of the file that they are over.
#[test]
fn a_draft_keeps_the_scan_of_its_edits() {
    let scan = scan_of(&text());
    let mut draft = Draft::new(&scan);
    assert_eq!(
        (
            draft.edits().file_lines(),
            draft.base().stamp().len,
            draft.base().block()
        ),
        (100, scan.stamp.len, 64)
    );
    assert_eq!(draft.base().sums(), scan.sums.as_slice());
    draft.edits_mut().replace(0..10, Vec::new());
    assert_eq!(
        (draft.edits().lines(), draft.edits().file_lines()),
        (90, 100)
    );
    assert!(draft.memory() >= scan.sums.len() * 8);
}

// A6b (user, 2026-12-09), A6W-102, WRITE-10: a new scan of a file that changed outside, also with
// as many lines and bytes as before, is not the scan of the draft: its edits are a conflict. A scan
// of the same bytes is, whatever its times.
#[test]
fn a_draft_is_over_its_scan_only() {
    let scan = scan_of(&text());
    let draft = Draft::new(&scan);
    assert!(draft.is_over(&scan));
    let touched = Scan {
        stamp: Stamp {
            modified: Some(SystemTime::UNIX_EPOCH + Duration::from_secs(5)),
            ..scan.stamp
        },
        ..scan.clone()
    };
    assert!(draft.is_over(&touched), "a touch changes no byte");
    let changed = scan_of(&text().replace("line 50\n", "line 5x\n"));
    assert_eq!(
        (changed.index.lines(), changed.stamp.len),
        (scan.index.lines(), scan.stamp.len)
    );
    assert!(!draft.is_over(&changed), "the same lines, other bytes");
    let grown = scan_of(&(text() + "line 100\n"));
    assert!(!draft.is_over(&grown));
    let mut other_block = scan.clone();
    other_block.index = LineIndex::new(128);
    other_block.index.push(text().as_bytes());
    assert!(!draft.is_over(&other_block));
}
