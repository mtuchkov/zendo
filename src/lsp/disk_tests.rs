//! The reads of the files of an answer from disk (ADR 0037; part of NAV-2: the columns of a place):
//! each file gives its text as it ends, and a read that hangs costs one thread, not one per answer.

use super::*;
use std::time::Instant;

/// A reader of the tests: `slow.rs` takes 6 s, every other file is `éx` at once.
fn slow_reader(path: &Path) -> Option<Arc<str>> {
    if path.ends_with("slow.rs") {
        std::thread::sleep(Duration::from_secs(6));
    }
    Some(Arc::from("éx"))
}

fn names(texts: &[(PathBuf, Arc<str>)]) -> Vec<String> {
    texts.iter().map(|(p, _)| p.file_name().unwrap().to_string_lossy().into_owned()).collect()
}

#[tokio::test]
async fn a_slow_file_keeps_the_texts_that_came_before_the_limit() {
    let disk = Disk::with(slow_reader, (Duration::from_secs(2), Duration::from_secs(2)));
    let got = disk.answer(vec!["/r/a.rs".into(), "/r/slow.rs".into(), "/r/b.rs".into()]).await;
    assert_eq!(names(&got), ["a.rs"], "the file before the slow one gives its text");
}

#[tokio::test]
async fn a_read_that_still_runs_leaves_the_disk_alone() {
    let disk = Disk::with(slow_reader, (Duration::from_secs(2), Duration::from_secs(2)));
    disk.answer(vec!["/r/slow.rs".into()]).await;
    assert_eq!(names(&disk.answer(vec!["/r/a.rs".into()]).await), Vec::<String>::new(), "no second read while the first runs");
    assert_eq!(disk.request("/r/a.rs".as_ref()).await, None, "nor for the file of a request");
    let start = Instant::now();
    loop {
        let got = disk.answer(vec!["/r/a.rs".into()]).await;
        if !got.is_empty() {
            assert_eq!(names(&got), ["a.rs"]);
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "the disk is free again after the slow read");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[tokio::test]
async fn the_default_reader_takes_only_small_regular_files() {
    let dir = crate::test_folder::temp("zendo-disk-default");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
    let got = Disk::default().answer(vec![dir.join("a.rs"), dir.clone(), dir.join("none.rs")]).await;
    assert_eq!(got, [(dir.join("a.rs"), Arc::from("fn a() {}\n"))]);
}

// The file of a request waits for a shorter limit than the files of an answer: the loop of the
// session waits for it before the request goes out.
#[tokio::test]
async fn the_file_of_a_request_has_the_shorter_limit() {
    let disk = Disk::with(slow_reader, (Duration::from_millis(500), Duration::from_secs(60)));
    let start = Instant::now();
    assert_eq!(disk.request("/r/slow.rs".as_ref()).await, None);
    assert!(start.elapsed() < Duration::from_secs(5), "{:?}", start.elapsed());
    assert_eq!(Disk::default().request("/zendo-disk-none/a.rs".as_ref()).await, None);
}
