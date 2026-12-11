//! The reads of the files of an answer from disk (ADR 0037; part of NAV-2: the columns of a place):
//! each file gives its text as it ends, and a read that hangs costs one thread, not one per answer.

use super::*;
use crate::testing::waits::{Signal, WITHIN};
use std::time::Instant;

/// The read of `slow.rs` of a test reader hangs until the test opens `gate`, as on a mount that does
/// not answer; every other file is `éx` at once. A test that never opens it ends: the read waits at
/// most twice `WITHIN`.
fn held(path: &Path, gate: &Signal) -> Option<Arc<str>> {
    if path.ends_with("slow.rs") {
        gate.set_within(WITHIN * 2);
    }
    Some(Arc::from("éx"))
}

/// Opens the gate of a test at its end, also when it fails: the runtime of the test waits for the
/// read on its thread for blocking work.
struct Open(&'static Signal);

impl Drop for Open {
    fn drop(&mut self) {
        self.0.set();
    }
}

fn names(texts: &[(PathBuf, Arc<str>)]) -> Vec<String> {
    texts.iter().map(|(p, _)| p.file_name().unwrap().to_string_lossy().into_owned()).collect()
}

static KEEPS: Signal = Signal::new();

fn keeps_reader(path: &Path) -> Option<Arc<str>> {
    held(path, &KEEPS)
}

#[tokio::test]
async fn a_slow_file_keeps_the_texts_that_came_before_the_limit() {
    let _open = Open(&KEEPS);
    let disk = Disk::with(keeps_reader, (Duration::from_secs(2), Duration::from_secs(2)));
    let got = disk.answer(vec!["/r/a.rs".into(), "/r/slow.rs".into(), "/r/b.rs".into()]).await;
    assert_eq!(names(&got), ["a.rs"], "the file before the slow one gives its text");
}

static RUNS: Signal = Signal::new();

fn runs_reader(path: &Path) -> Option<Arc<str>> {
    held(path, &RUNS)
}

#[tokio::test]
async fn a_read_that_still_runs_leaves_the_disk_alone() {
    let open = Open(&RUNS);
    let disk = Disk::with(runs_reader, (Duration::from_secs(2), Duration::from_secs(2)));
    disk.answer(vec!["/r/slow.rs".into()]).await;
    assert_eq!(names(&disk.answer(vec!["/r/a.rs".into()]).await), Vec::<String>::new(), "no second read while the first runs");
    assert_eq!(disk.request("/r/a.rs".as_ref()).await, None, "nor for the file of a request");
    drop(open);
    let end = Instant::now() + WITHIN;
    loop {
        let got = disk.answer(vec!["/r/a.rs".into()]).await;
        if !got.is_empty() {
            assert_eq!(names(&got), ["a.rs"]);
            break;
        }
        assert!(Instant::now() < end, "not within {WITHIN:?}: the disk is free again after the slow read ended");
        tokio::time::sleep(Duration::from_millis(10)).await;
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
static SHORT: Signal = Signal::new();

fn short_reader(path: &Path) -> Option<Arc<str>> {
    held(path, &SHORT)
}

#[tokio::test]
async fn the_file_of_a_request_has_the_shorter_limit() {
    let _open = Open(&SHORT);
    let disk = Disk::with(short_reader, (Duration::from_millis(500), Duration::from_secs(60)));
    let start = Instant::now();
    assert_eq!(disk.request("/r/slow.rs".as_ref()).await, None);
    assert!(start.elapsed() < Duration::from_secs(5), "{:?}", start.elapsed());
    assert_eq!(Disk::default().request("/zendo-disk-none/a.rs".as_ref()).await, None);
}
