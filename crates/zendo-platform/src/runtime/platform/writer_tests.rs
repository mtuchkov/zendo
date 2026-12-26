//! The queues of the writer alone, on the commands of the test program (`test_route`) and a fake
//! disk that holds a write as long as the test says (ADR 0049). The tests with the keys of the
//! router of the app are at the runtime root.
use super::super::route::Route;
use super::super::test_route::{Cmd, Msg, TestRoute, doc};
use super::{Does, Writer};
use crate::core::shared::writes_io;
use std::iter;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use zendo_test_support::testing::waits::{WITHIN, wait_until};

/// A disk that holds each write whose body starts with "held" until the test lets it go, and
/// keeps the bodies in the order in which they start.
#[derive(Default)]
struct Disk {
    started: Mutex<Vec<String>>,
    running: Mutex<Vec<PathBuf>>,
    /// Two writes of one path ran at one time.
    overlapped: Mutex<bool>,
    open: Mutex<bool>,
    /// A write started: the condition of `started`.
    changed: Condvar,
    /// The test let the held writes go: the condition of `open`.
    opened: Condvar,
}

impl Disk {
    fn write(&self, command: Cmd) -> Vec<Msg> {
        let (path, body) = match command {
            Cmd::Write(path, body) | Cmd::Backup(path, body) => (path, body),
            command => panic!("not a command of the writer: {command:?}"),
        };
        self.started.lock().unwrap().push(body.clone());
        let mut running = self.running.lock().unwrap();
        *self.overlapped.lock().unwrap() |= running.contains(&path);
        running.push(path.clone());
        drop(running);
        self.changed.notify_all();
        if body.starts_with("held") {
            let open = self.open.lock().unwrap();
            drop(
                self.opened
                    .wait_timeout_while(open, WITHIN * 2, |open| !*open),
            );
        }
        self.running.lock().unwrap().retain(|p| *p != path);
        vec![Msg::Did(body)]
    }

    fn let_go(&self) {
        *self.open.lock().unwrap() = true;
        self.opened.notify_all();
    }

    /// Waits until `count` writes started, at most `WITHIN`.
    fn started(&self, count: usize) -> Vec<String> {
        let started = self.started.lock().unwrap();
        let (started, waited) = self
            .changed
            .wait_timeout_while(started, WITHIN, |started| started.len() < count)
            .unwrap();
        assert!(
            !waited.timed_out(),
            "not within {WITHIN:?}: {count} writes start"
        );
        started.clone()
    }
}

fn writer() -> (Arc<Disk>, Writer<TestRoute>, UnboundedReceiver<Msg>) {
    let disk = Arc::new(Disk::default());
    let (results, answers) = unbounded_channel();
    let does: Does<TestRoute> = {
        let disk = Arc::clone(&disk);
        Arc::new(move |command| disk.write(command))
    };
    let writer = Writer::start(does, TestRoute::told(&results), TestRoute::WRITES);
    (disk, writer, answers)
}

fn write(path: &Path, body: &str) -> Cmd {
    Cmd::Write(path.to_path_buf(), body.to_string())
}

/// The bodies of the answers that are there now, and the counts of the ended requests.
fn answered(answers: &mut UnboundedReceiver<Msg>) -> (Vec<String>, Vec<u64>) {
    let (mut bodies, mut ends) = (Vec::new(), Vec::new());
    for msg in iter::from_fn(|| answers.try_recv().ok()) {
        match msg {
            Msg::Did(body) => bodies.push(body),
            Msg::Writes(writes_io::News::Ended { done, .. }) => ends.push(done),
            other => panic!("not an answer of the writer: {other:?}"),
        }
    }
    (bodies, ends)
}

#[test]
fn writes_to_one_path_run_one_at_a_time() {
    // WRITE-1, WRITE-2: the disk holds the write A of a document; the writes B and C of the same
    // document wait, and only C runs when A ends. The writer counts three requests that ended,
    // in two writes (S76-21).
    let (disk, writer, mut answers) = writer();
    let path = doc("one-at-a-time");
    writer.push(write(&path, "held A"));
    disk.started(1);
    writer.push(write(&path, "B"));
    assert_eq!(writer.waiting(&path), 1, "B waits for A");
    writer.push(write(&path, "C"));
    assert_eq!(writer.waiting(&path), 1, "C waits for A, in the place of B");
    assert_eq!(disk.started(1).len(), 1, "a second write ran while A ran");
    disk.let_go();
    assert!(
        writer.settle(Some(Instant::now() + WITHIN)),
        "the writes did not end"
    );
    assert_eq!(disk.started(2), ["held A", "C"], "A and then C, never B");
    assert!(!*disk.overlapped.lock().unwrap(), "two writes at one time");
    let (bodies, ends) = answered(&mut answers);
    assert_eq!(bodies, ["held A", "C"]);
    assert_eq!(ends, [1, 3], "two writes for three requests");
}

#[test]
fn two_paths_do_not_wait_for_each_other() {
    // WRITE-1: a write of a document that the disk holds does not hold the write of another one.
    let (disk, writer, mut answers) = writer();
    writer.push(write(&doc("first"), "held A"));
    disk.started(1);
    writer.push(write(&doc("second"), "B"));
    let mut got = Vec::new();
    wait_until(
        "the answer of the second document, which does not wait for the first",
        || {
            got = answered(&mut answers).0;
            !got.is_empty()
        },
    );
    assert_eq!(got, ["B"], "the second document waited for the first");
    assert!(
        !writer.settle(Some(Instant::now())),
        "the first write still runs"
    );
    disk.let_go();
    assert!(writer.settle(Some(Instant::now() + WITHIN)));
    assert_eq!(answered(&mut answers).0, ["held A"]);
}

// WRITE-1, WRITE-29: a command of a backup goes into the queue of its path: it waits for the write
// that runs, a later write does not take its place, and it runs before that write.
#[test]
fn a_command_of_a_backup_waits_in_the_queue_of_its_path() {
    let (disk, writer, _answers) = writer();
    let path = doc("backup");
    writer.push(write(&path, "held one"));
    disk.started(1);
    writer.push(Cmd::Backup(path.clone(), "reconcile".into()));
    writer.push(write(&path, "two"));
    writer.push(write(&path, "three"));
    assert_eq!(
        writer.waiting(&path),
        2,
        "the command of the backup and the write after it wait for the write that runs"
    );
    disk.let_go();
    assert!(writer.settle(Some(Instant::now() + WITHIN)));
    assert_eq!(disk.started(3), ["held one", "reconcile", "three"]);
    assert!(!*disk.overlapped.lock().unwrap());
}

// WRITE-2, COMMAND-7: the requests of a path have numbers; a request waits for the last one asked
// before it, and none is pending once they ended.
#[test]
fn the_requests_of_a_path_have_numbers() {
    let (disk, writer, _answers) = writer();
    let path = doc("numbers");
    let numbers: Vec<u64> = (0..2).map(|_| writer.expect(&path)).collect();
    assert_eq!(numbers, [1, 2]);
    writer.push(write(&path, "held one"));
    disk.started(1);
    writer.push(write(&path, "two"));
    assert_eq!(writer.pending(&path), Some(2));
    disk.let_go();
    assert_eq!(writer.wait_for(&path, 2), Ok(()));
    assert_eq!(writer.pending(&path), None);
}
