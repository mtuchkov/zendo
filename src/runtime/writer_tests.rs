//! The queues of the writer with a fake disk that holds a write as long as the test says.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use super::{Does, Writer};
use crate::core::app::{BaseHash, Cmd, Msg};

/// The longest time that a test waits for a write.
const LONG: Duration = Duration::from_secs(10);

/// A disk that holds each write whose body is "held" until the test lets it go, and keeps the
/// writes in the order in which they start: the path, the body, the base.
#[derive(Default)]
struct Disk {
    started: Mutex<Vec<(PathBuf, String, Option<BaseHash>)>>,
    /// The `new` flag of each write that started.
    new: Mutex<Vec<bool>>,
    running: Mutex<Vec<PathBuf>>,
    /// Two writes of one path ran at one time.
    overlapped: Mutex<bool>,
    open: Mutex<bool>,
    changed: Condvar,
}

impl Disk {
    fn write(&self, command: Cmd) -> Vec<Msg> {
        let (path, body, base, new) = match command {
            Cmd::WriteNote { path, body, base, new, .. } => (path, body, base, new),
            Cmd::Reconcile(r) => (r.path().clone(), "reconcile".to_string(), None, false),
            command => panic!("not a write of a document: {command:?}"),
        };
        self.new.lock().unwrap().push(new);
        self.started.lock().unwrap().push((path.clone(), body.clone(), base));
        let mut running = self.running.lock().unwrap();
        *self.overlapped.lock().unwrap() |= running.contains(&path);
        running.push(path.clone());
        drop(running);
        self.changed.notify_all();
        if body.starts_with("held") {
            let open = self.open.lock().unwrap();
            drop(self.changed.wait_timeout_while(open, LONG, |open| !*open).unwrap());
        }
        self.running.lock().unwrap().retain(|p| *p != path);
        let result = if body.starts_with("fail") { Err(format!("{body}: no room")) } else { Ok(body) };
        vec![Msg::NoteWritten { path, result }]
    }

    fn let_go(&self) {
        *self.open.lock().unwrap() = true;
        self.changed.notify_all();
    }

    /// Waits until `count` writes started.
    fn started(&self, count: usize) -> Vec<(PathBuf, String, Option<BaseHash>)> {
        let started = self.started.lock().unwrap();
        let started = self.changed.wait_timeout_while(started, LONG, |started| started.len() < count).unwrap().0;
        started.clone()
    }
}

fn writer() -> (Arc<Disk>, Writer, UnboundedReceiver<Msg>) {
    let disk = Arc::new(Disk::default());
    let (results, answers) = unbounded_channel();
    let does: Does = { let disk = Arc::clone(&disk); Arc::new(move |command| disk.write(command)) };
    (disk, Writer::start(does, results), answers)
}

/// A write that the core built on the file with the text `base`.
fn write(path: &Path, body: &str, base: Option<&str>) -> Cmd {
    Cmd::WriteNote { path: path.to_path_buf(), body: body.into(), base: base.map(BaseHash::of), queued: false, new: false }
}

/// A write that the core built on the body `before` of the write before it, which waits or runs.
fn after(path: &Path, body: &str, before: &str) -> Cmd {
    Cmd::WriteNote { path: path.to_path_buf(), body: body.into(), base: Some(BaseHash::of(before)), queued: true, new: false }
}

/// The bodies of the answers that are there now; the counts of the ended requests aside.
fn answered(answers: &mut UnboundedReceiver<Msg>) -> Vec<String> {
    std::iter::from_fn(|| answers.try_recv().ok())
        .filter(|msg| !matches!(msg, Msg::WritesEnded { .. }))
        .map(|msg| match msg {
            Msg::NoteWritten { result: Ok(body), .. } => body,
            other => panic!("not the answer of a write: {other:?}"),
        })
        .collect()
}

#[test]
fn writes_to_one_path_run_one_at_a_time() {
    // WRITE-1, WRITE-2: the disk holds the write A of a note; the writes B and C of the same note
    // wait, and only C runs when A ends. C was built on B, so it goes over the file that A left.
    let (disk, writer, mut answers) = writer();
    let note = Path::new("/notes/a.md");
    writer.push(write(note, "held A", None));
    disk.started(1);
    writer.push(after(note, "B", "held A"));
    std::thread::sleep(Duration::from_millis(50));
    writer.push(after(note, "C", "B"));
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(disk.started.lock().unwrap().len(), 1, "a second write of the note ran while A ran");
    disk.let_go();
    assert!(writer.settle(Some(Instant::now() + LONG)), "the writes did not end");
    let started: Vec<(String, Option<BaseHash>)> = disk.started(2).into_iter().map(|(_, body, base)| (body, base)).collect();
    assert_eq!(started, [("held A".to_string(), None), ("C".to_string(), Some(BaseHash::of("held A")))], "A and then C, never B");
    assert!(!*disk.overlapped.lock().unwrap(), "two writes of the note at one time");
    assert_eq!(answered(&mut answers), ["held A", "C"]);
}

#[test]
fn two_paths_do_not_wait_for_each_other() {
    // WRITE-1: a write of a note that the disk holds does not hold the write of another note.
    let (disk, writer, mut answers) = writer();
    writer.push(write(Path::new("/notes/a.md"), "held A", None));
    disk.started(1);
    writer.push(write(Path::new("/notes/b.md"), "B", None));
    let end = Instant::now() + LONG;
    let mut got = Vec::new();
    while got.is_empty() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
        got = answered(&mut answers);
    }
    assert_eq!(got, ["B"], "the second note waited for the first");
    assert!(!writer.settle(Some(Instant::now())), "the first write still runs");
    disk.let_go();
    assert!(writer.settle(Some(Instant::now() + LONG)));
    assert_eq!(answered(&mut answers), ["held A"]);
}

#[test]
fn a_write_built_on_a_change_from_outside_keeps_its_base() {
    // WRITE-2, WRITE-10: B waits; then the core merges a change from outside, D, and asks for M
    // over D. M takes the place of B with its own base: the base of B would name a file that is
    // gone, and the write of M would never come.
    let (disk, writer, _answers) = writer();
    let note = Path::new("/notes/a.md");
    writer.push(write(note, "held A", None));
    disk.started(1);
    writer.push(after(note, "B", "held A"));
    std::thread::sleep(Duration::from_millis(50));
    writer.push(write(note, "M", Some("D")));
    std::thread::sleep(Duration::from_millis(100));
    disk.let_go();
    assert!(writer.settle(Some(Instant::now() + LONG)));
    let started: Vec<(String, Option<BaseHash>)> = disk.started(2).into_iter().map(|(_, body, base)| (body, base)).collect();
    assert_eq!(started, [("held A".to_string(), None), ("M".to_string(), Some(BaseHash::of("D")))]);
}

#[test]
fn a_merged_write_with_the_text_of_the_waiting_one_keeps_its_base() {
    // WRITE-2, WRITE-10 (S71-13): another program wrote exactly the body B that waits, and the
    // core asks for M over that file. M was built on the file, not on B: it keeps its own base,
    // whatever the text of B is.
    let (disk, writer, _answers) = writer();
    let note = Path::new("/notes/a.md");
    writer.push(write(note, "held A", None));
    disk.started(1);
    writer.push(after(note, "B", "held A"));
    std::thread::sleep(Duration::from_millis(50));
    writer.push(write(note, "M", Some("B")));
    std::thread::sleep(Duration::from_millis(100));
    disk.let_go();
    assert!(writer.settle(Some(Instant::now() + LONG)));
    let started: Vec<(String, Option<BaseHash>)> = disk.started(2).into_iter().map(|(_, body, base)| (body, base)).collect();
    assert_eq!(started, [("held A".to_string(), None), ("M".to_string(), Some(BaseHash::of("B")))]);
}

#[test]
fn a_new_note_stays_new_when_its_write_is_replaced() {
    // NOTE-35, WRITE-2: the write of a new note waits and a later write takes its place; the
    // write that runs still takes no file that is there.
    let (disk, writer, _answers) = writer();
    let note = Path::new("/notes/a.md");
    writer.push(write(note, "held A", None));
    disk.started(1);
    writer.push(Cmd::WriteNote { path: note.to_path_buf(), body: "B".into(), base: None, queued: false, new: true });
    std::thread::sleep(Duration::from_millis(50));
    writer.push(after(note, "C", "B"));
    std::thread::sleep(Duration::from_millis(100));
    disk.let_go();
    assert!(writer.settle(Some(Instant::now() + LONG)));
    let started = disk.started(2);
    let c = started.iter().position(|(_, body, _)| body == "C").expect("C ran");
    assert!(disk.new.lock().unwrap()[c], "the write of C lost the new flag of B");
}

/// `wait_for` on a thread, with the answer within `LONG`: none when it still waits.
fn waited(w: &Writer, path: &Path, number: u64) -> Option<Result<(), String>> {
    let (w, path, (tx, rx)) = (w.clone(), path.to_path_buf(), std::sync::mpsc::channel());
    std::thread::spawn(move || drop(tx.send(w.wait_for(&path, number))));
    rx.recv_timeout(Duration::from_secs(2)).ok()
}

#[test]
fn a_replacing_request_ends_the_ones_that_it_replaced() {
    // WRITE-2, COMMAND-7 (S72-7, m1, m2): the requests of a path have numbers; a request that took
    // the place of others ends them too, with its outcome: a failed write fails each of them, and
    // the one before them stays written.
    let (disk, w, _answers) = writer();
    let path = Path::new("/w/numbers.md");
    let numbers: Vec<u64> = (0..3).map(|_| w.expect(path)).collect();
    assert_eq!(numbers, [1, 2, 3]);
    w.push(write(path, "held one", None));
    disk.started(1);
    w.push(write(path, "fail two", None));
    w.push(write(path, "fail three", None));
    assert_eq!(w.pending(path), Some(3));
    disk.let_go();
    assert_eq!(waited(&w, path, 3), Some(Err("fail three: no room".into())), "the last request ended");
    assert_eq!(waited(&w, path, 2), Some(Err("fail three: no room".into())), "the replaced request failed with it");
    assert_eq!(waited(&w, path, 1), Some(Ok(())));
    assert_eq!(w.pending(path), None);
}

// WRITE-1, WRITE-29: a command of a backup goes into the queue of its path: it waits for the write
// that runs, a later write does not take its place, and it runs before that write.
#[test]
fn a_command_of_a_backup_waits_in_the_queue_of_its_path() {
    let (disk, writer, _answers) = writer();
    let path = Path::new("/r/a.md");
    writer.push(write(path, "held one", None));
    disk.started(1);
    writer.push(Cmd::Reconcile(crate::core::app::conflicts::Reconcile::Look { path: path.into() }));
    writer.push(write(path, "two", Some("held one")));
    writer.push(write(path, "three", Some("two")));
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(disk.started(1).len(), 1, "the command of the backup waits for the write");
    disk.let_go();
    assert!(writer.settle(Some(Instant::now() + LONG)));
    let bodies: Vec<String> = disk.started(3).into_iter().map(|(_, body, _)| body).collect();
    assert_eq!(bodies, ["held one", "reconcile", "three"]);
    assert!(!*disk.overlapped.lock().unwrap());
}

// WRITE-1, WRITE-2 (S74-13, m4): a command of a backup pushed behind a write that waits does not
// take its place, and a later write waits behind it.
#[test]
fn a_command_of_a_backup_goes_behind_a_write_that_waits() {
    let (disk, writer, _answers) = writer();
    let path = Path::new("/r/b.md");
    writer.push(write(path, "held one", None));
    disk.started(1);
    writer.push(write(path, "two", Some("held one")));
    writer.push(Cmd::Reconcile(crate::core::app::conflicts::Reconcile::Look { path: path.into() }));
    writer.push(write(path, "three", Some("two")));
    disk.let_go();
    assert!(writer.settle(Some(Instant::now() + LONG)));
    let bodies: Vec<String> = disk.started(4).into_iter().map(|(_, body, _)| body).collect();
    assert_eq!(bodies, ["held one", "two", "reconcile", "three"]);
}

// WRITE-2 (S76-21): the writer tells the core how many requests of a path ended, also the ones
// that a later request took the place of.
#[test]
fn the_writer_counts_the_requests_that_ended() {
    let (disk, writer, mut answers) = writer();
    let note = Path::new("/notes/counted.md");
    writer.push(write(note, "held A", None));
    disk.started(1);
    writer.push(after(note, "B", "held A"));
    writer.push(after(note, "C", "B"));
    disk.let_go();
    assert!(writer.settle(Some(Instant::now() + LONG)));
    let ends: Vec<u64> = std::iter::from_fn(|| answers.try_recv().ok()).filter_map(|msg| if let Msg::WritesEnded { done, .. } = msg { Some(done) } else { None }).collect();
    assert_eq!(ends, [1, 3], "two writes for three requests");
}
