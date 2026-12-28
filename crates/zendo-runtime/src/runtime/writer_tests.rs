//! The queues of the writer with the keys of the router of the app and a fake disk that holds a
//! write as long as the test says. The tests of the writer alone are in the platform.
use crate::core::app::testing;
use crate::core::shared::backup_io;
use crate::core::shared::library_io;
use crate::core::shared::note::Note;
use crate::core::shared::writes_io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::{Duration, Instant};

use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use crate::core::app::{App, BaseHash, Cmd, Msg, step};
use crate::core::docs;
use crate::core::docs::{LibraryPlain, PlainMsg};
use crate::runtime;
use crate::runtime::Router;
use crate::runtime::perform;
use crate::runtime::perform::keys::WRITES;
use crate::runtime::platform::clock;
use crate::runtime::platform::writer::{Does, Keys, Told, Writer};
use crate::runtime::sink::Sink;
use crate::runtime::test_app;
use std::{fs, iter, thread};
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

/// The longest time that a test waits for a write.
const LONG: Duration = waits::WITHIN;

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
    /// A write started: the condition of `started`.
    changed: Condvar,
    /// The test let the held writes go: the condition of `open`. A condition waits with one mutex
    /// only; macOS refuses a second one.
    opened: Condvar,
}

impl Disk {
    fn write(&self, command: Cmd) -> Vec<Msg> {
        let (path, body, base, new) = match command {
            Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write {
                path,
                body,
                base,
                new,
                ..
            })) => (path, body.to_string(), base, new),
            Cmd::Docs(docs::Cmd::Conflicts(r)) => (
                r.path()
                    .cloned()
                    .expect("a command of a backup names its file"),
                "reconcile".to_string(),
                None,
                false,
            ),
            command => panic!("not a write of a document: {command:?}"),
        };
        self.new.lock().unwrap().push(new);
        self.started
            .lock()
            .unwrap()
            .push((path.clone(), body.clone(), base));
        let mut running = self.running.lock().unwrap();
        *self.overlapped.lock().unwrap() |= running.contains(&path);
        running.push(path.clone());
        drop(running);
        self.changed.notify_all();
        if body.starts_with("held") {
            let open = self.open.lock().unwrap();
            drop(
                self.opened
                    .wait_timeout_while(open, LONG * 2, |open| !*open)
                    .unwrap(),
            );
        }
        self.running.lock().unwrap().retain(|p| *p != path);
        let result = if body.starts_with("fail") {
            Err(format!("{body}: no room"))
        } else {
            Ok(body.into())
        };
        vec![Msg::docs(writes_io::News::Written {
            path,
            result,
            request: 0,
        })]
    }

    fn let_go(&self) {
        *self.open.lock().unwrap() = true;
        self.opened.notify_all();
    }

    /// Waits until `count` writes started, at most `LONG`.
    fn started(&self, count: usize) -> Vec<(PathBuf, String, Option<BaseHash>)> {
        let started = self.started.lock().unwrap();
        let (started, waited) = self
            .changed
            .wait_timeout_while(started, LONG, |started| started.len() < count)
            .unwrap();
        assert!(
            !waited.timed_out(),
            "not within {LONG:?}: {count} writes start"
        );
        started.clone()
    }
}

fn writer() -> (Arc<Disk>, Writer<Router>, UnboundedReceiver<Msg>) {
    let disk = Arc::new(Disk::default());
    let (results, answers) = unbounded_channel();
    let does: Does<Router> = {
        let disk = Arc::clone(&disk);
        Arc::new(move |command| disk.write(command))
    };
    (
        disk,
        Writer::start(does, Box::new(Sink::new(&results)), WRITES),
        answers,
    )
}

/// A write that the core built on the file with the text `base`.
fn write(path: &Path, body: &str, base: Option<&str>) -> Cmd {
    Cmd::docs(writes_io::Cmd::Write {
        path: path.to_path_buf(),
        body: body.into(),
        base: base.map(BaseHash::of),
        queued: false,
        new: false,
    })
}

/// A write that the core built on the body `before` of the write before it, which waits or runs.
fn after(path: &Path, body: &str, before: &str) -> Cmd {
    Cmd::docs(writes_io::Cmd::Write {
        path: path.to_path_buf(),
        body: body.into(),
        base: Some(BaseHash::of(before)),
        queued: true,
        new: false,
    })
}

/// The bodies of the answers that are there now; the counts of the ended requests aside.
fn answered(answers: &mut UnboundedReceiver<Msg>) -> Vec<String> {
    iter::from_fn(|| answers.try_recv().ok())
        .filter(|msg| {
            !matches!(
                msg,
                Msg::Docs(docs::News::Writes(writes_io::News::Ended { .. }))
            )
        })
        .map(|msg| match msg {
            Msg::Docs(docs::News::Writes(writes_io::News::Written {
                result: Ok(body), ..
            })) => body.to_string(),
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
    assert_eq!(writer.waiting(note), 1, "B waits for A");
    writer.push(after(note, "C", "B"));
    assert_eq!(writer.waiting(note), 1, "C waits for A, in the place of B");
    assert_eq!(
        disk.started.lock().unwrap().len(),
        1,
        "a second write of the note ran while A ran"
    );
    disk.let_go();
    assert!(
        writer.settle(Some(Instant::now() + LONG)),
        "the writes did not end"
    );
    let started: Vec<(String, Option<BaseHash>)> = disk
        .started(2)
        .into_iter()
        .map(|(_, body, base)| (body, base))
        .collect();
    assert_eq!(
        started,
        [
            ("held A".to_string(), None),
            ("C".to_string(), Some(BaseHash::of("held A")))
        ],
        "A and then C, never B"
    );
    assert!(
        !*disk.overlapped.lock().unwrap(),
        "two writes of the note at one time"
    );
    assert_eq!(answered(&mut answers), ["held A", "C"]);
}

#[test]
fn a_write_that_stands_for_several_requests_tells_the_last_of_them() {
    // WRITE-2, WRITE-3, S76-21: the write A runs while B and C wait, and C takes the place of B.
    // C fails: its answer tells request 3, the last one that it stood for, so the core knows that
    // the failure is of the last request.
    let (disk, writer, mut answers) = writer();
    let note = Path::new("/notes/a.md");
    writer.push(write(note, "held A", None));
    disk.started(1);
    writer.push(after(note, "fail B", "held A"));
    writer.push(after(note, "fail C", "fail B"));
    disk.let_go();
    assert!(
        writer.settle(Some(Instant::now() + LONG)),
        "the writes did not end"
    );
    let told: Vec<(String, u64)> = iter::from_fn(|| answers.try_recv().ok())
        .filter_map(|msg| match msg {
            Msg::Docs(docs::News::Writes(writes_io::News::Written {
                result, request, ..
            })) => Some((result.map_or_else(|e| e, |body| body.to_string()), request)),
            _ => None,
        })
        .collect();
    assert_eq!(
        told,
        [
            ("held A".to_string(), 1),
            ("fail C: no room".to_string(), 3)
        ]
    );
}

#[test]
fn two_paths_do_not_wait_for_each_other() {
    // WRITE-1: a write of a note that the disk holds does not hold the write of another note.
    let (disk, writer, mut answers) = writer();
    writer.push(write(Path::new("/notes/a.md"), "held A", None));
    disk.started(1);
    writer.push(write(Path::new("/notes/b.md"), "B", None));
    let mut got = Vec::new();
    waits::wait_until(
        "the answer of the second note, which does not wait for the first",
        || {
            got = answered(&mut answers);
            !got.is_empty()
        },
    );
    assert_eq!(got, ["B"], "the second note waited for the first");
    assert!(
        !writer.settle(Some(Instant::now())),
        "the first write still runs"
    );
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
    assert_eq!(writer.waiting(note), 1, "B waits for A");
    writer.push(write(note, "M", Some("D")));
    assert_eq!(writer.waiting(note), 1, "M waits for A, in the place of B");
    disk.let_go();
    assert!(writer.settle(Some(Instant::now() + LONG)));
    let started: Vec<(String, Option<BaseHash>)> = disk
        .started(2)
        .into_iter()
        .map(|(_, body, base)| (body, base))
        .collect();
    assert_eq!(
        started,
        [
            ("held A".to_string(), None),
            ("M".to_string(), Some(BaseHash::of("D")))
        ]
    );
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
    assert_eq!(writer.waiting(note), 1, "B waits for A");
    writer.push(write(note, "M", Some("B")));
    assert_eq!(writer.waiting(note), 1, "M waits for A, in the place of B");
    disk.let_go();
    assert!(writer.settle(Some(Instant::now() + LONG)));
    let started: Vec<(String, Option<BaseHash>)> = disk
        .started(2)
        .into_iter()
        .map(|(_, body, base)| (body, base))
        .collect();
    assert_eq!(
        started,
        [
            ("held A".to_string(), None),
            ("M".to_string(), Some(BaseHash::of("B")))
        ]
    );
}

#[test]
fn a_new_note_stays_new_when_its_write_is_replaced() {
    // NOTE-35, WRITE-2: the write of a new note waits and a later write takes its place; the
    // write that runs still takes no file that is there.
    let (disk, writer, _answers) = writer();
    let note = Path::new("/notes/a.md");
    writer.push(write(note, "held A", None));
    disk.started(1);
    writer.push(Cmd::docs(writes_io::Cmd::Write {
        path: note.to_path_buf(),
        body: "B".into(),
        base: None,
        queued: false,
        new: true,
    }));
    assert_eq!(writer.waiting(note), 1, "B waits for A");
    writer.push(after(note, "C", "B"));
    assert_eq!(writer.waiting(note), 1, "C waits for A, in the place of B");
    disk.let_go();
    assert!(writer.settle(Some(Instant::now() + LONG)));
    let started = disk.started(2);
    let c = started
        .iter()
        .position(|(_, body, _)| body == "C")
        .expect("C ran");
    assert!(
        disk.new.lock().unwrap()[c],
        "the write of C lost the new flag of B"
    );
}

/// `wait_for` on a thread, with the answer within `LONG`: none when it still waits.
fn waited(w: &Writer<Router>, path: &Path, number: u64) -> Option<Result<(), String>> {
    let (w, path, (tx, rx)) = (w.clone(), path.to_path_buf(), mpsc::channel());
    thread::spawn(move || drop(tx.send(w.wait_for(&path, number))));
    rx.recv_timeout(LONG).ok()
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
    assert_eq!(
        waited(&w, path, 3),
        Some(Err("fail three: no room".into())),
        "the last request ended"
    );
    assert_eq!(
        waited(&w, path, 2),
        Some(Err("fail three: no room".into())),
        "the replaced request failed with it"
    );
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
    writer.push(Cmd::docs(backup_io::Cmd::Look { path: path.into() }));
    writer.push(write(path, "two", Some("held one")));
    writer.push(write(path, "three", Some("two")));
    assert_eq!(
        writer.waiting(path),
        2,
        "the command of the backup and the write after it wait for the write that runs"
    );
    assert_eq!(
        disk.started(1).len(),
        1,
        "the command of the backup waits for the write"
    );
    disk.let_go();
    assert!(writer.settle(Some(Instant::now() + LONG)));
    let bodies: Vec<String> = disk
        .started(3)
        .into_iter()
        .map(|(_, body, _)| body)
        .collect();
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
    writer.push(Cmd::docs(backup_io::Cmd::Look { path: path.into() }));
    writer.push(write(path, "three", Some("two")));
    disk.let_go();
    assert!(writer.settle(Some(Instant::now() + LONG)));
    let bodies: Vec<String> = disk
        .started(4)
        .into_iter()
        .map(|(_, body, _)| body)
        .collect();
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
    let ends: Vec<u64> = iter::from_fn(|| answers.try_recv().ok())
        .filter_map(|msg| {
            if let Msg::Docs(docs::News::Writes(writes_io::News::Ended { done, .. })) = msg {
                Some(done)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(ends, [1, 3], "two writes for three requests");
}

/// The commands of `msgs`, each a message of a test at the time of now, one after the other: the
/// tests drive the core with messages (CORE-3).
fn sent(app: &mut App, msgs: impl IntoIterator<Item = Msg>) -> Vec<Cmd> {
    msgs.into_iter()
        .flat_map(|msg| step::update(app, msg, clock::now()))
        .collect()
}

/// A core whose library holds the note `old` alone, with the commands of the load.
fn one_note(old: &Path) -> (App, Vec<Cmd>) {
    let mut app = test_app::app();
    let loads = sent(
        &mut app,
        [Msg::docs(PlainMsg::Library(LibraryPlain::Reload))],
    );
    let ticket = loads
        .iter()
        .find_map(|command| {
            if let Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { ticket, .. })) =
                command
            {
                Some(*ticket)
            } else {
                None
            }
        })
        .expect("a load");
    let note = Note::of(old, "# A\n".to_string(), chrono::Local::now());
    let loaded = library_io::News::Loaded {
        ticket,
        notes: vec![note],
        gone: Vec::new(),
        busy: Vec::new(),
    };
    let cmds = sent(&mut app, [Msg::docs(loaded)]);
    (app, cmds)
}

/// The core and a real executor on real files: each command of `commands` goes to the executor,
/// and each answer to the core, until no command runs and no answer waits. A load of the notes
/// does not run: the library of the test is the one that it set.
async fn pump(
    app: &mut App,
    executor: &runtime::Executor,
    answers: &mut UnboundedReceiver<Msg>,
    commands: Vec<Cmd>,
) {
    let run = |commands: Vec<Cmd>| {
        commands
            .into_iter()
            .filter(|command| {
                !matches!(
                    command,
                    Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { .. }))
                )
            })
            .for_each(|command| executor.run(command))
    };
    run(commands);
    executor
        .drain(answers, |msg| run(step::update(app, msg, clock::now())))
        .await;
}

#[tokio::test]
async fn a_new_note_at_the_old_name_does_not_write_over_the_moved_note() {
    // WRITE-10, NOTE-35 (S76-30): the executor with its real writer on real files. The core asks
    // for the move of a note, and the first save of a new note names the old name before the
    // answer: the new note has no base, so the moved note keeps its text, and the new note goes
    // to a file of its own.
    let root = test_folder::temp("zendo-new-note-moving");
    let _ = fs::remove_dir_all(&root);
    let notes = root.join("docs/notes");
    fs::create_dir_all(&notes).unwrap();
    let (old, moved) = (
        notes.join("2026-12-08-note.md"),
        notes.join("2026-12-08-title.md"),
    );
    fs::write(&old, "# A\n").unwrap();
    let (mut app, _) = one_note(&old);
    let (results, mut answers) = unbounded_channel();
    let executor = runtime::Executor::start(perform::Context::new(root.clone()), results);
    // The move of the title of a closed float (FLOAT-20), which no message asks for.
    let mut commands = testing::move_as_title(&mut app, &old, &moved, clock::now());
    // The first save of the new note, which only the core decides (WRITE-13).
    let body = "# New\n\nnew words\n";
    commands.extend(testing::write(
        &mut app,
        old.clone(),
        body,
        true,
        clock::now(),
    ));
    pump(&mut app, &executor, &mut answers, commands).await;
    drop(executor);
    assert_eq!(
        fs::read_to_string(&moved).ok().as_deref(),
        Some("# A\n"),
        "the moved note keeps its text"
    );
    let texts: Vec<(String, String)> = fs::read_dir(&notes)
        .unwrap()
        .flatten()
        .map(|e| {
            (
                e.file_name().to_string_lossy().into_owned(),
                fs::read_to_string(e.path()).unwrap_or_default(),
            )
        })
        .collect();
    assert!(
        texts
            .iter()
            .any(|(name, text)| text.contains("new words") && notes.join(name) != moved),
        "{texts:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// ADR 0043, COMP-6: the writer tells the end of the requests of a path through the sink of the
// writes; the answers of `does`, which the dispatch of `perform` made, go into the queue of
// that sink, so that they keep their order (WRITE-2).
/// The outlet of the writes of a test, which carries the queue of the root.
type ToldOfRoot = Box<dyn Told<Msg>>;
const _: fn(Does<Router>, ToldOfRoot, Keys<Router>) -> Writer<Router> = Writer::start;
const _: fn(Sink<writes_io::News>) -> ToldOfRoot = |sink| Box::new(sink);
