//! The reads of the disk for the core, with real files. The reads of git are tested in the root
//! `tests/tree_worktrees/disk_reads.rs`: a test that starts a program is there (ADR 0049).
use super::{Source, changed_files, read, recap_input};
use crate::atomic;
use crate::docs::notes;
use std::fs;
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

fn hash(text: &str) -> String {
    text.len().to_string()
}

// WRITE-17, WRITE-11 (S71-3): the reads of zendo of a document, the read of a file, the load of
// the notes, the input of a recap and the hash of the changed files, wait for a write of zendo
// that is halfway, and get the new text.
#[test]
fn the_reads_of_a_document_wait_for_a_write_of_zendo() {
    let root = test_folder::temp("zendo-disk-read-locked");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("notes")).unwrap();
    let (file, locks) = (root.join("notes/a.md"), root.join("locks"));
    fs::write(&file, "# a\n").unwrap();
    let reads: Vec<Box<dyn Fn() -> String + Send>> = vec![
        Box::new({
            let (file, locks) = (file.clone(), locks.clone());
            move || read(&locks, &Source::File(file.clone())).unwrap()
        }),
        Box::new({
            let (root, locks) = (root.clone(), locks.clone());
            move || {
                notes::load_all(&root.join("notes"), &locks).unwrap()[0]
                    .body()
                    .to_string()
            }
        }),
        Box::new({
            let (root, locks) = (root.clone(), locks.clone());
            move || {
                recap_input(&root, &locks, &[("notes/a.md".into(), None)], false, hash)
                    .unwrap()
                    .text
            }
        }),
        Box::new({
            let (root, locks) = (root.clone(), locks.clone());
            move || {
                changed_files(&root, &locks, &[("notes/a.md".into(), hash("half"))])
                    .len()
                    .to_string()
            }
        }),
    ];
    for (n, read) in reads.into_iter().enumerate() {
        let held = atomic::lock(&locks, &file).unwrap();
        fs::write(&file, "half").unwrap();
        // The read stops at its first pause between two tries of the lock until the test ends it.
        atomic::pause_by(waits::paused_by_test);
        let reader = waits::stepped(read);
        reader.paused(&format!("the read {n} did not wait for the write"));
        fs::write(&file, "# a\n\nthe new text\n").unwrap();
        drop(held);
        let text = reader.end();
        assert!(
            text.contains("the new text") || text == "1",
            "the read {n}: {text}"
        );
    }
}
