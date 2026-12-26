//! The executor alone, with commands that the test holds until it lets them go.
use crate::core::shared::agent::api::Light;
use crate::core::shared::backup_io;
use crate::core::shared::disk::{Look, Seen, Source};
use crate::core::shared::find_io;
use crate::core::shared::library_io;
use crate::core::shared::tree_io;
use crate::core::shared::writes_io;
use std::time::{Duration, Instant};

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::agent::AgentHandle;
use crate::core::app::{Cmd, Msg, Own, Task};
use crate::core::media::{self, music};
use crate::core::screen::tips;
use crate::core::shared::agent;
use crate::core::shared::agent::api::Api;
use crate::core::shared::telemetry as shared_telemetry;
use crate::core::{agent as core_agent, app, docs};
use crate::keys;
use crate::runtime::perform::Context;
use crate::runtime::platform::digest;
use crate::runtime::sink::Sink;
use crate::runtime::{Executor, Router};
use crate::telemetry;
use crate::text::markdown;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::{env, fs, iter, thread};
use tokio::time;
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits::{Signal, WITHIN, wait_until};
use zendo_test_support::testing::{over, within_three_runs_now};

/// A write that answers with its text; a write whose text is `held:<key>`, and a read of the state
/// of the root `<key>`, wait while the test holds `<key>` (`hold`). A read of the state answers
/// nothing: it is a command that only gives an answer.
fn slow(command: Cmd, _: &Context) -> Vec<Msg> {
    match command {
        Cmd::Write { file, text } => {
            let text = text.made();
            text.strip_prefix("held:").into_iter().for_each(held_here);
            vec![Msg::Wrote {
                file,
                failure: Some(text),
            }]
        }
        Cmd::LoadState { root } => {
            held_here(&root.to_string_lossy());
            Vec::new()
        }
        command => panic!("not a write: {command:?}"),
    }
}

/// The limit of the exit in a test where each command ends long before it.
const LIMIT: Duration = WITHIN;

fn write(text: &str) -> Cmd {
    Cmd::Write {
        file: Own::State,
        text: text.to_string().into(),
    }
}

/// A write that waits while the test holds `key`; it answers with the text `held:<key>`.
fn held_write(key: &str) -> Cmd {
    hold(key);
    write(&format!("held:{key}"))
}

/// A read of the state, a command that only gives an answer, which waits while the test holds
/// `key`.
fn held_read(key: &str) -> Cmd {
    hold(key);
    Cmd::LoadState { root: key.into() }
}

fn text(msg: Option<Msg>) -> String {
    match msg {
        Some(Msg::Wrote {
            failure: Some(text),
            ..
        }) => text,
        other => panic!("not the answer of a write: {other:?}"),
    }
}

#[tokio::test]
async fn a_command_does_not_hold_its_caller() {
    // ASYNC-1, COMMAND-6: `run` returns while the command still runs, and the result comes later
    // as a message.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, Context::default(), results);
    executor.run(held_write("caller"));
    started("caller");
    assert!(answers.try_recv().is_err(), "the command ended at once");
    let_go("caller");
    assert_eq!(text(answers.recv().await), "held:caller");
    executor.finish(LIMIT);
}

#[tokio::test]
async fn writes_end_in_the_order_of_their_requests() {
    // WRITE-1: the first write is held until the two after it were asked for, and its answer still
    // comes first.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, Context::default(), results);
    executor.run(held_write("order"));
    ["second", "third"]
        .into_iter()
        .for_each(|text| executor.run(write(text)));
    started("order");
    let_go("order");
    let order = [
        text(answers.recv().await),
        text(answers.recv().await),
        text(answers.recv().await),
    ];
    assert_eq!(order, ["held:order", "second", "third"]);
    executor.finish(LIMIT);
}

/// The read of `a_blocking_call_does_not_hold_the_executor` lets go of its thread once the test
/// opens this gate.
static READ_GATE: Signal = Signal::new();

/// A disk whose read blocks its thread until the test lets it go, and a fake agent that answers
/// the check of the light model at once.
fn blocking_read(command: Cmd, _: &Context) -> Vec<Msg> {
    match command {
        Cmd::Read { .. } => {
            READ_GATE.set_within(WITHIN * 2);
            vec![Msg::Wrote {
                file: Own::State,
                failure: Some("read".into()),
            }]
        }
        Cmd::Agent(ask) if matches!(ask.light(), Some(Light::Check(_))) => {
            vec![Msg::agent(core_agent::LightModel::checked(None))]
        }
        other => panic!("not a command of the test: {other:?}"),
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_blocking_call_does_not_hold_the_executor() {
    // ASYNC-3: on a runtime with one thread, a read that blocks its thread does not hold the
    // answer of the agent, which comes to the core while the read still blocks.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(blocking_read, Context::default(), results);
    let file = PathBuf::from("/blocked/a.md");
    executor.run(Cmd::Read {
        why: app::Why::Tab(file.clone()),
        source: Source::IsFile(file),
    });
    let api = Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    executor.run(Cmd::agent(Light::Check(api)));
    let first = time::timeout(WITHIN, answers.recv()).await;
    assert!(
        matches!(&first, Ok(Some(Msg::Agent(m))) if format!("{m:?}") == format!("{:?}", core_agent::Msg::from(core_agent::LightModel::checked(None)))),
        "the answer of the agent comes first: {first:?}"
    );
    READ_GATE.set();
    assert_eq!(
        text(answers.recv().await),
        "read",
        "the read ends after the gate opens"
    );
    executor.finish(LIMIT);
}

/// A thread that lets `key` go once the exit called the close of the lane the `close`th time: the
/// command, which started before, ends only after the exit began to wait for it, so an exit that
/// does not wait finds it running.
fn let_go_at_close(executor: &Executor, key: &str, close: usize) -> JoinHandle<()> {
    let (key, closes) = (key.to_string(), executor.lane.closes());
    thread::spawn(move || {
        started(&key);
        wait_until(
            &format!("the exit closes the lane the {close}th time"),
            || closes() >= close,
        );
        let_go(&key);
    })
}

#[test]
fn the_exit_waits_for_the_writes() {
    // WRITE-7: `finish` returns when each write that was asked for is done.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, Context::default(), results);
    executor.run(held_write("exit-waits"));
    executor.run(write("0"));
    started("exit-waits");
    let gate = let_go_at_close(&executor, "exit-waits", 1);
    executor.finish(LIMIT);
    assert_eq!(
        [text(answers.try_recv().ok()), text(answers.try_recv().ok())],
        ["held:exit-waits", "0"]
    );
    gate.join().unwrap();
}

/// The next look at the disk among the results, within `WITHIN`: the source looks each second.
async fn next_look(answers: &mut UnboundedReceiver<Msg>) -> Option<Seen> {
    let end = time::Instant::now() + WITHIN;
    loop {
        match time::timeout_at(end, answers.recv()).await {
            Ok(Some(Msg::Docs(docs::News::Library(library_io::News::Seen(seen))))) => {
                return Some(*seen);
            }
            Ok(Some(_)) => {}
            _ => return None,
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_look_of_the_core_and_the_source_of_the_disk_tell_one_sequence() {
    // SUB-3, TICKET-1: the source of the disk looks first; then a note comes, and a look that the
    // core asked for tells two notes. The note goes: the source tells it, because it compares the
    // disk with the last fact that the core got, also from a look of the core.
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-executor-looks-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    let look = Look {
        root: root.clone(),
        notes: root.join("docs"),
        number: 1,
        ..Default::default()
    };
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start(Context::new(root.clone()), results);
    executor.subscribe(&[app::Sub::Disk(look.clone())]);
    let first = next_look(&mut answers)
        .await
        .expect("the first look of the source");
    assert_eq!(first.notes.0, 1);
    fs::write(root.join("docs/b.md"), "# B\n").unwrap();
    executor.run(Cmd::docs(library_io::Cmd::LookAtDisk(look)));
    let by_core = next_look(&mut answers).await.expect("the look of the core");
    assert_eq!(by_core.notes.0, 2);
    fs::remove_file(root.join("docs/b.md")).unwrap();
    let told = next_look(&mut answers).await;
    executor.subscribe(&[]);
    executor.finish(LIMIT);
    let _ = fs::remove_dir_all(&root);
    assert_eq!(
        told.map(|seen| seen.notes.0),
        Some(1),
        "the source tells that the note is gone"
    );
}

/// A write and a read of the state as `slow`; each other command answers with its name.
fn hangs(command: Cmd, context: &Context) -> Vec<Msg> {
    match command {
        Cmd::Write { .. } | Cmd::LoadState { .. } => slow(command, context),
        other => vec![Msg::Wrote {
            file: Own::State,
            failure: Some(format!("{other:?}")),
        }],
    }
}

/// The texts of the answers of the writes that are there now.
fn answered(answers: &mut UnboundedReceiver<Msg>) -> Vec<String> {
    iter::from_fn(|| answers.try_recv().ok())
        .map(|msg| text(Some(msg)))
        .collect()
}

/// The texts of the next `count` answers of the writes, each within `WITHIN`.
fn next_answers(answers: &mut UnboundedReceiver<Msg>, count: usize) -> Vec<String> {
    let mut got = Vec::new();
    wait_until(&format!("{count} answers of writes"), || {
        got.extend(answered(answers));
        got.len() >= count
    });
    got
}

#[test]
fn the_exit_has_a_time_limit_and_loses_no_write() {
    // WRITE-7: a command that only gives an answer hangs in front of two writes. The exit ends
    // within its limit and names the write that did not end in it (S76-2); the writes are done,
    // in their order, on a thread of their own. The limit is a time: each run of the three has
    // commands of its own.
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let (read, first) = (format!("limit-read-{run}"), format!("limit-write-{run}"));
        let (results, mut answers) = unbounded_channel();
        let mut executor = Executor::start_with(hangs, Context::default(), results);
        executor.run(held_read(&read));
        executor.run(held_write(&first));
        executor.run(write("0"));
        started(&read);
        let asked = Instant::now();
        assert_eq!(
            executor.finish(Duration::from_millis(300)),
            Some("the write of the state of zendo")
        );
        let took = asked.elapsed();
        let_go(&first);
        assert_eq!(
            next_answers(&mut answers, 2),
            [format!("held:{first}"), "0".to_string()],
            "the writes behind the read are done, in their order"
        );
        let_go(&read);
        executor.give_up();
        over(
            "the exit with a read that hangs",
            took,
            Duration::from_millis(1000),
        )
    });
}

#[test]
fn the_exit_does_not_start_a_read_whose_answer_nobody_takes() {
    // WRITE-7: at the exit, a read that waits behind a write is not done; the write is. The write
    // ends only after the exit closed the lane.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(hangs, Context::default(), results);
    executor.run(held_write("before-read"));
    executor.run(held_read("not-read"));
    executor.run(write("0"));
    started("before-read");
    let gate = let_go_at_close(&executor, "before-read", 1);
    assert_eq!(executor.finish(LIMIT), None);
    gate.join().unwrap();
    assert!(!was_started("not-read"), "the exit started the read");
    let_go("not-read");
    assert_eq!(answered(&mut answers), ["held:before-read", "0"]);
}

#[test]
fn the_exit_does_not_give_up_a_write_that_runs() {
    // WRITE-7: a write that still runs after the limit is not lost: the exit names it, so that
    // the screen can say it, and the drop waits for it within the limit. The limits are times:
    // each run of the three has a write of its own.
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let key = format!("runs-{run}");
        let (results, mut answers) = unbounded_channel();
        let mut executor = Executor::start_with(hangs, Context::default(), results);
        executor.run(held_write(&key));
        executor.run(write("0"));
        let asked = Instant::now();
        assert_eq!(
            executor.finish(Duration::from_millis(100)),
            Some("the write of the state of zendo")
        );
        let took = asked.elapsed();
        assert!(answered(&mut answers).is_empty(), "the write still runs");
        // The drop waits for them within the limit: its exit is the second close of the lane.
        let gate = let_go_at_close(&executor, &key, 2);
        drop(executor);
        let done = answered(&mut answers);
        gate.join().unwrap();
        over("the limit of the exit", took, Duration::from_millis(700))?;
        (done == [format!("held:{key}"), "0".to_string()])
            .then_some(())
            .ok_or_else(|| {
                format!("the drop did not wait for the writes within its limit: {done:?}")
            })
    });
}

#[test]
fn an_executor_that_is_dropped_does_its_writes() {
    // WRITE-7: a way out of the loop with no `finish`, as an error of the draw, loses no write.
    // The drop waits within the limit of the exit, a time: each run of the three has a write of
    // its own.
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let key = format!("dropped-{run}");
        let (results, mut answers) = unbounded_channel();
        let executor = Executor::start_with(slow, Context::default(), results);
        executor.run(held_write(&key));
        executor.run(write("0"));
        started(&key);
        let gate = let_go_at_close(&executor, &key, 1);
        drop(executor);
        let done = answered(&mut answers);
        gate.join().unwrap();
        (done == [format!("held:{key}"), "0".to_string()])
            .then_some(())
            .ok_or_else(|| format!("the drop did not do the writes within its limit: {done:?}"))
    });
}

#[tokio::test]
async fn a_scan_of_the_tree_goes_to_the_source_of_the_tree() {
    // SUB-3, TICKET-1: the executor gives a scan of the tree that the core asked for to the
    // sources, which keep one sequence of the facts of the tree; no thread of a command does it.
    use crate::core::shared::tree::{Scan, Want};
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-executor-scan-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    let scan = Scan {
        root: root.clone(),
        want: Want::Under {
            under: root.clone(),
            text: false,
        },
        notes: None,
        named: Vec::new(),
    };
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(hangs, Context::new(root.clone()), results);
    executor.run(Cmd::docs(tree_io::Cmd::ScanTree(scan)));
    let answer = time::timeout(WITHIN, answers.recv()).await;
    executor.finish(LIMIT);
    let _ = fs::remove_dir_all(&root);
    let Ok(Some(Msg::Docs(docs::News::Tree(tree_io::News::Scanned(found))))) = answer else {
        panic!("not the answer of the sources: {answer:?}")
    };
    assert_eq!(found.files, vec![PathBuf::from("docs/a.md")]);
}

#[tokio::test]
async fn the_music_output_comes_to_the_core_by_itself() {
    // LOFI-3, ASYNC-1 (8.5), COMP-6: the core hears that the output of the music opened, with no
    // tick of the loop, as a message of the music that the root wraps.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(hangs, Context::default(), results);
    executor.run(Cmd::Sound(media::Cmd::Music(music::Cmd::Start(
        music::Output::Test,
    ))));
    let told = answers.try_recv().ok();
    executor.finish(LIMIT);
    assert!(
        matches!(
            told,
            Some(Msg::Sound(media::Msg::Music(music::Msg::Output(true))))
        ),
        "{told:?}"
    );
}

// DOC-3, TICKET-10 (D25-5): the highlight goes through the dedupe of the executor: a frame whose
// window has no checkpoint parses from the top with the text of its ask and colors the window in
// one answer, and the same frame again, which the cache has, starts no parse and gives no answer.
#[tokio::test]
async fn the_highlight_of_a_window_starts_a_parse_only_when_the_cache_needs_one() {
    use crate::text::decor::{Highlight, asks};
    let (results, mut answers) = unbounded_channel();
    let context = Context::default();
    let decor = Arc::clone(&context.decor);
    let mut executor = Executor::start(context, results);
    let lines: String = (0..2_000)
        .map(|i| format!("let x{i} = {i}; // n\n"))
        .collect();
    let mut kept = markdown::Kept::code("rs");
    kept.update(&markdown::plain(&lines), 80, None);
    let ask = || Cmd::Highlight(Box::new(Highlight::Frame(asks(&kept, 1_950..2_000))));
    executor.run(ask());
    assert!(
        matches!(answers.recv().await, Some(Msg::Highlighted)),
        "the window has its colors"
    );
    executor.run(ask());
    // Each command that the ask started ended, and none answered.
    let mut told = Vec::new();
    executor
        .drain(&mut answers, |msg| told.push(format!("{msg:?}")))
        .await;
    assert!(
        told.is_empty(),
        "the cache has the window: no answer: {told:?}"
    );
    assert_eq!(decor.lock().unwrap().parses(), 0, "no parse runs");
    executor.finish(LIMIT);
}

/// A write of a document that answers with its body, and waits while the test holds its path;
/// each other command as `slow`.
fn slow_notes(command: Cmd, context: &Context) -> Vec<Msg> {
    let Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { path, body, .. })) = command else {
        return slow(command, context);
    };
    held_here(&path.to_string_lossy());
    vec![Msg::docs(writes_io::News::Written {
        path,
        result: Ok(body),
    })]
}

fn write_note(name: &str, body: &str) -> Cmd {
    Cmd::docs(writes_io::Cmd::Write {
        path: PathBuf::from(format!("/notes/{name}.md")),
        body: body.into(),
        base: None,
        queued: false,
        new: false,
    })
}

/// A write of the note `name` that waits until the test lets `/notes/<name>.md` go.
fn held_write_note(name: &str, body: &str) -> Cmd {
    hold(&format!("/notes/{name}.md"));
    write_note(name, body)
}

/// The answers that are there now: the body of a write of a document, the text of another write.
fn answers_now(answers: &mut UnboundedReceiver<Msg>) -> Vec<String> {
    iter::from_fn(|| answers.try_recv().ok())
        .filter(|msg| {
            !matches!(
                msg,
                Msg::Docs(docs::News::Writes(writes_io::News::Ended { .. }))
            )
        })
        .map(|msg| match msg {
            Msg::Docs(docs::News::Writes(writes_io::News::Written {
                path,
                result: Ok(body),
            })) => format!(
                "{}:{body}",
                path.file_stem().unwrap_or_default().to_string_lossy()
            ),
            other => text(Some(other)),
        })
        .collect()
}

#[test]
fn an_ordered_command_waits_for_the_writes_of_documents_before_it() {
    // WRITE-1, FILES-13, JUMP-3: the writes of two documents run side by side; a command in
    // order that the core asked for after them runs when both are done. The test holds the write
    // of the first document until the second answered.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow_notes, Context::default(), results);
    executor.run(held_write_note("ordered-a", "a"));
    executor.run(write_note("ordered-b", "b"));
    executor.run(write("0"));
    started("/notes/ordered-a.md");
    let mut got = Vec::new();
    wait_until(
        "the answer of the second document, which did not wait for the first",
        || {
            got.extend(answers_now(&mut answers));
            !got.is_empty()
        },
    );
    assert_eq!(got, ["ordered-b:b"], "the command in order did not wait");
    let_go("/notes/ordered-a.md");
    assert_eq!(executor.finish(LIMIT), None);
    assert_eq!(answers_now(&mut answers), ["ordered-a:a", "0"]);
}

#[test]
fn the_exit_waits_for_the_writes_of_documents() {
    // WRITE-7: the writes of documents run in queues of their own; `finish` waits for them, and
    // names one that still runs after the limit; the drop waits for it within the limit. The
    // limits are times: each run of the three has a document of its own.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow_notes, Context::default(), results);
    executor.run(held_write_note("exit-a", "a"));
    started("/notes/exit-a.md");
    let gate = let_go_at_close(&executor, "/notes/exit-a.md", 1);
    assert_eq!(executor.finish(LIMIT), None);
    assert_eq!(answers_now(&mut answers), ["exit-a:a"]);
    gate.join().unwrap();

    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let name = format!("exit-runs-{run}");
        let (results, mut answers) = unbounded_channel();
        let mut executor = Executor::start_with(slow_notes, Context::default(), results);
        executor.run(held_write_note(&name, "a"));
        started(&format!("/notes/{name}.md"));
        assert_eq!(
            executor.finish(Duration::from_millis(100)),
            Some("the write of a document")
        );
        assert!(answers_now(&mut answers).is_empty(), "the write still runs");
        // The drop waits for them within the limit: its exit is the second close of the lane.
        let gate = let_go_at_close(&executor, &format!("/notes/{name}.md"), 2);
        drop(executor);
        let done = answers_now(&mut answers);
        gate.join().unwrap();
        (done == [format!("{name}:a")])
            .then_some(())
            .ok_or_else(|| {
                format!("the drop did not wait for the write within its limit: {done:?}")
            })
    });
}

/// A write of a document that waits while the test holds its path, and then tells that it wrote;
/// a command of a backup that tells that it ran; each other command as `slow`.
fn backups(command: Cmd, context: &Context) -> Vec<Msg> {
    match command {
        Cmd::Docs(docs::Cmd::Conflicts(backup_io::Cmd::Look { path })) => {
            disk().started.push(format!("backup {}", path.display()));
            CHANGED.notify_all();
            Vec::new()
        }
        Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { path, body, .. })) => {
            held_here(&path.to_string_lossy());
            disk().started.push(format!("{} written", path.display()));
            vec![Msg::docs(writes_io::News::Written {
                path,
                result: Ok(body),
            })]
        }
        other => slow(other, context),
    }
}

// WRITE-29, WRITE-1: the router gives a command of a backup to the writer, in the queue of the
// path of its file: it runs after the write of that file, and does not wait for the write of
// another file, which the test still holds.
#[test]
fn a_command_of_a_backup_waits_only_for_the_writes_of_its_file() {
    let (a, b) = ("/notes/backup-a.md", "/notes/backup-b.md");
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(backups, Context::default(), results);
    executor.run(held_write_note("backup-a", "a"));
    executor.run(held_write_note("backup-b", "b"));
    started(a);
    started(b);
    executor.run(Cmd::docs(backup_io::Cmd::Look { path: a.into() }));
    wait_until(
        "the command of the backup waits in the queue of its file",
        || executor.writer.waiting(Path::new(a)) == 1,
    );
    let_go(a);
    started(&format!("backup {a}"));
    let order = disk().started.clone();
    let at = |key: String| order.iter().position(|started| *started == key);
    let (written, backup) = (at(format!("{a} written")), at(format!("backup {a}")));
    assert!(
        written.zip(backup).is_some_and(|(w, k)| w < k),
        "the command of the backup ran after the write of its file: {order:?}"
    );
    assert_eq!(
        at(format!("{b} written")),
        None,
        "the write of the other file still waits"
    );
    let_go(b);
    assert_eq!(executor.finish(LIMIT), None);
    let mut got = answers_now(&mut answers);
    got.sort();
    assert_eq!(got, ["backup-a:a", "backup-b:b"]);
}

/// The commands that a test holds until it lets them go, by their keys, and the keys whose
/// commands started. One mutex and one condition variable (S72-8); each test has keys of its own.
#[derive(Default)]
struct Held {
    held: Vec<String>,
    started: Vec<String>,
}

static DISK: Mutex<Held> = Mutex::new(Held {
    held: Vec::new(),
    started: Vec::new(),
});
static CHANGED: Condvar = Condvar::new();

fn disk() -> MutexGuard<'static, Held> {
    DISK.lock().unwrap()
}

/// The commands with `key` wait until the test lets them go.
fn hold(key: &str) {
    disk().held.push(key.to_string());
}

fn let_go(key: &str) {
    disk().held.retain(|held| held != key);
    CHANGED.notify_all();
}

/// A command with `key` starts, and waits while `key` is held, at most twice `WITHIN`.
fn held_here(key: &str) {
    disk().started.push(key.to_string());
    CHANGED.notify_all();
    drop(CHANGED.wait_timeout_while(disk(), WITHIN * 2, |disk| {
        disk.held.iter().any(|held| held == key)
    }));
}

/// Waits until a command with `key` started, at most `WITHIN`.
fn started(key: &str) {
    let (held, waited) = CHANGED
        .wait_timeout_while(disk(), WITHIN, |disk| {
            !disk.started.iter().any(|started| started == key)
        })
        .unwrap();
    drop(held);
    assert!(
        !waited.timed_out(),
        "not within {WITHIN:?}: the command {key} starts"
    );
}

fn was_started(key: &str) -> bool {
    disk().started.iter().any(|started| started == key)
}

/// A write of a document that waits while its path is held, and fails when its body is "fails".
fn held_notes(command: Cmd, context: &Context) -> Vec<Msg> {
    let Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { path, body, .. })) = command else {
        return slow(command, context);
    };
    held_here(&path.to_string_lossy());
    if body == "outside" {
        return vec![Msg::docs(writes_io::News::Outside {
            path,
            disk: "theirs".into(),
        })];
    }
    let result = if body == "fails" {
        Err(format!(
            "{}: no room",
            path.file_name().unwrap().to_string_lossy()
        ))
    } else {
        Ok(body)
    };
    vec![Msg::docs(writes_io::News::Written { path, result })]
}

fn note_path(name: &str) -> PathBuf {
    PathBuf::from(format!("/command-7/{name}.md"))
}

/// A write of the note `name` that waits until the test lets it go.
fn held_note(name: &str, body: &str) -> Cmd {
    hold(&note_path(name).to_string_lossy());
    Cmd::docs(writes_io::Cmd::Write {
        path: note_path(name),
        body: body.into(),
        base: None,
        queued: false,
        new: false,
    })
}

/// Lets the write of the note `name` go.
fn let_note_go(name: &str) {
    let_go(&note_path(name).to_string_lossy());
}

/// Waits until the write of the note `name` started.
fn note_started(name: &str) {
    started(&note_path(name).to_string_lossy());
}

/// A question of the thread `key` that reads the notes `reads`, which the core names.
fn prompt(key: &str, reads: &[&str]) -> Cmd {
    let reads = reads.iter().map(|name| note_path(name)).collect();
    Cmd::agent(agent::Cmd::Prompt {
        key: key.into(),
        known: None,
        text: "a question".into(),
        attach: Vec::new(),
        reads,
    })
}

fn cancel(key: &str) -> Cmd {
    Cmd::agent(agent::Cmd::Cancel { key: key.into() })
}

/// The executor with the fake disk and a fake agent, whose commands come to the second value.
fn with_agent() -> (
    Executor,
    UnboundedReceiver<agent::Cmd>,
    UnboundedReceiver<Msg>,
) {
    let (results, answers) = unbounded_channel();
    let executor = Executor::start_with(held_notes, Context::default(), results);
    let (agent, asked) = AgentHandle::fake();
    executor.adopt_agent(agent);
    (executor, asked, answers)
}

/// The commands that the agent got by now: their kinds and threads.
fn sent(asked: &mut UnboundedReceiver<agent::Cmd>) -> Vec<String> {
    iter::from_fn(|| asked.try_recv().ok())
        .map(|c| {
            format!("{c:?}")
                .split([',', '}'])
                .next()
                .unwrap_or_default()
                .replace(" {", "")
                .trim()
                .to_string()
        })
        .collect()
}

/// The loop wakes when the writes of a question end, and the questions go (S72-7).
async fn woken(executor: &Executor) {
    assert!(
        time::timeout(WITHIN, executor.wake().notified())
            .await
            .is_ok(),
        "not within {WITHIN:?}: the loop wakes"
    );
    executor.service_messages();
}

#[tokio::test]
async fn a_question_goes_after_the_write_of_its_note() {
    // COMMAND-7 (S72-1, S72-4): a question waits for the last write of the note that it reads,
    // also of an earlier step; the commands of its thread wait behind it; the commands of another
    // thread and the answers to the agent go at once.
    let (mut executor, mut asked, _answers) = with_agent();
    executor.run(held_note("asks", "saved"));
    note_started("asks");
    executor.run(prompt("k", &["asks"]));
    executor.run(Cmd::agent(agent::Cmd::Model {
        key: "k".into(),
        model: "m".into(),
    }));
    executor.run(cancel("other"));
    executor.run(Cmd::agent(agent::Cmd::Answer {
        request: 1,
        option: None,
    }));
    assert_eq!(
        sent(&mut asked),
        ["Cancel key: \"other\"", "Answer request: 1"],
        "the question went before the write ended"
    );
    let_note_go("asks");
    woken(&executor).await;
    assert_eq!(sent(&mut asked), ["Prompt key: \"k\"", "Model key: \"k\""]);
    executor.finish(LIMIT);
}

#[tokio::test]
async fn a_question_waits_only_for_the_notes_that_it_reads() {
    // COMMAND-7 (S72-1, S72-2): a write of another note does not hold the question, and the
    // failure of that write does not stop it.
    let (mut executor, mut asked, _answers) = with_agent();
    executor.run(held_note("another", "fails"));
    note_started("another");
    executor.run(prompt("k", &["read"]));
    assert_eq!(sent(&mut asked), ["Prompt key: \"k\""]);
    let_note_go("another");
    executor.finish(LIMIT);
}

#[tokio::test]
async fn a_question_whose_note_was_not_saved_does_not_go() {
    // COMMAND-7 (C7-1, S72-3): a Forget of the thread drops the question that waits, and the
    // commands of the thread after it go; the write of the note fails: the question does not go,
    // and the core hears it with the failure, which names the note.
    let (mut executor, mut asked, mut answers) = with_agent();
    executor.run(held_note("fails", "fails"));
    executor.run(prompt("k", &["fails"]));
    executor.run(Cmd::agent(agent::Cmd::Forget { key: "k".into() }));
    executor.run(Cmd::agent(agent::Cmd::Open {
        key: "k".into(),
        known: None,
    }));
    let_note_go("fails");
    woken(&executor).await;
    assert_eq!(
        sent(&mut asked),
        ["Forget key: \"k\"", "Open key: \"k\""],
        "a Forget drops the question that waits"
    );
    let told: Vec<String> = iter::from_fn(|| answers.try_recv().ok())
        .map(|m| format!("{m:?}"))
        .collect();
    assert!(
        told.iter()
            .any(|m| m.contains("TurnEnd") && m.contains("cancelled")),
        "{told:?}"
    );
    executor.finish(LIMIT);

    let (mut executor, mut asked, mut answers) = with_agent();
    executor.run(held_note("fails-2", "fails"));
    executor.run(prompt("k", &["fails-2"]));
    let_note_go("fails-2");
    woken(&executor).await;
    assert!(sent(&mut asked).is_empty());
    let told: Vec<String> = iter::from_fn(|| answers.try_recv().ok())
        .map(|m| format!("{m:?}"))
        .collect();
    assert!(
        told.iter()
            .any(|m| m.contains("QuestionNotSent") && m.contains("fails-2.md: no room")),
        "{told:?}"
    );
    executor.finish(LIMIT);
}

#[tokio::test]
async fn a_cancel_drops_a_question_that_waits() {
    // COMMAND-7 (S72-3): `esc` while the question waits for its write: the agent gets nothing, and
    // the core hears the end of the turn as after a stop.
    let (mut executor, mut asked, mut answers) = with_agent();
    executor.run(held_note("stopped", "saved"));
    executor.run(prompt("k", &["stopped"]));
    executor.run(cancel("k"));
    let_note_go("stopped");
    executor.finish(LIMIT);
    executor.service_messages();
    assert!(sent(&mut asked).is_empty());
    let told: Vec<String> = iter::from_fn(|| answers.try_recv().ok())
        .map(|m| format!("{m:?}"))
        .collect();
    assert!(
        told.iter()
            .any(|m| m.contains("TurnEnd") && m.contains("cancelled")),
        "{told:?}"
    );
}

#[tokio::test]
async fn an_open_of_the_thread_waits_behind_its_question() {
    // COMMAND-7 (S72-11, G6): the Open of a thread goes after the question of the thread that waits.
    let (mut executor, mut asked, _answers) = with_agent();
    executor.run(held_note("open", "saved"));
    note_started("open");
    executor.run(prompt("k", &["open"]));
    executor.run(Cmd::agent(agent::Cmd::Open {
        key: "k".into(),
        known: None,
    }));
    assert!(
        sent(&mut asked).is_empty(),
        "the Open went before the question"
    );
    let_note_go("open");
    woken(&executor).await;
    assert_eq!(sent(&mut asked), ["Prompt key: \"k\"", "Open key: \"k\""]);
    executor.finish(LIMIT);
}

#[tokio::test]
async fn a_question_whose_note_changed_outside_does_not_go() {
    // COMMAND-7 (S72-11, G10): the write of the note met a change from outside and wrote nothing:
    // the question does not go, and the reason says so.
    let (mut executor, mut asked, mut answers) = with_agent();
    executor.run(held_note("changed", "outside"));
    executor.run(prompt("k", &["changed"]));
    let_note_go("changed");
    woken(&executor).await;
    assert!(sent(&mut asked).is_empty());
    let told: Vec<String> = iter::from_fn(|| answers.try_recv().ok())
        .map(|m| format!("{m:?}"))
        .collect();
    assert!(
        told.iter()
            .any(|m| m.contains("QuestionNotSent") && m.contains("changed outside zendo")),
        "{told:?}"
    );
    executor.finish(LIMIT);
}

/// An executor with the telemetry on, in a folder of the test `name`, and the folder.
fn measured(name: &str) -> (Executor, PathBuf) {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-executor-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    let (results, _answers) = unbounded_channel();
    let executor = Executor::start_with(|_, _| Vec::new(), Context::default(), results);
    executor.set_telemetry(telemetry::Telemetry::start(&dir, 11));
    (executor, dir)
}

/// The records of the kind `kind` in the log of `dir`.
fn records(dir: &Path, kind: &str) -> Vec<serde_json::Value> {
    telemetry::read(dir)
        .into_iter()
        .filter(|record| record["kind"] == kind)
        .collect()
}

// BUDGET-3, BUDGET-5 (S81-20): a cycle with a paste of 20 ms and two cursor keys of 1 ms each, and
// a second cycle of 2 ms: the telemetry log holds one record, of the first cycle, with the paste
// type with a count of 1 and 20 ms, and the cursor type with a count of 2.
#[tokio::test]
async fn a_slow_cycle_gets_a_record() {
    let (mut executor, dir) = measured("slow-cycle");
    let t = Instant::now();
    let at = |a: u64, b: u64| (t + Duration::from_millis(a), t + Duration::from_millis(b));
    executor.updated("Paste", at(0, 20));
    executor.updated("Key", at(20, 21));
    executor.updated("Key", at(21, 22));
    executor.viewed(at(22, 23));
    executor.updated("Key", at(100, 101));
    executor.viewed(at(101, 102));
    let _ = executor.finish(LIMIT);
    let cycles = records(&dir, "slow_cycle");
    assert_eq!(cycles.len(), 1, "{cycles:?}");
    assert_eq!(
        (
            cycles[0]["messages"]["Paste"]["count"].as_u64(),
            cycles[0]["messages"]["Paste"]["micros"].as_u64()
        ),
        (Some(1), Some(20_000))
    );
    assert_eq!(cycles[0]["messages"]["Key"]["count"].as_u64(), Some(2));
    assert_eq!(
        records(&dir, "slow_update").len(),
        1,
        "the paste is a slow update too (BUDGET-6)"
    );
    let _ = fs::remove_dir_all(&dir);
}

// FRAME-9 (S81-19, 8.5): a minute of writes is due at its end, and goes to the log at the wake of
// the loop then, not at the next write; the minute that runs goes at the end, also of a way out by
// an error or a panic, which all end the executor.
#[tokio::test]
async fn the_digest_of_a_minute_goes_out_at_the_tick_and_at_the_end() {
    let (mut executor, dir) = measured("minutes");
    let now = digest::minute_of(chrono::Utc::now());
    executor.wrote(now - 2, Duration::from_millis(3));
    assert!(
        executor.due().is_some_and(|at| at <= Instant::now()),
        "the minute that ended is due"
    );
    executor.housekeep();
    assert!(
        executor.minutes.borrow_mut().flush().is_none(),
        "the wake sent the minute that ended"
    );
    executor.wrote(now, Duration::from_millis(4));
    let due = executor
        .due()
        .expect("the minute that runs is due at its end");
    assert!(due <= Instant::now() + Duration::from_secs(61), "{due:?}");
    executor.housekeep();
    let _ = executor.finish(LIMIT);
    let digests = records(&dir, "frame_writes");
    assert_eq!(
        digests
            .iter()
            .map(|record| record["count"].as_u64())
            .collect::<Vec<_>>(),
        [Some(1), Some(1)],
        "{digests:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

// BUDGET-7 (S81-90): the end of the executor writes the count of the records that the limit dropped
// and that no later record counted.
#[tokio::test]
async fn the_end_writes_the_count_of_the_dropped_records() {
    let (mut executor, dir) = measured("dropped");
    let start = Instant::now();
    (0..13u32).for_each(|n| {
        executor.updated(
            "Key",
            (
                start + Duration::from_millis(u64::from(n) * 5),
                start + Duration::from_millis(u64::from(n) * 5 + 5),
            ),
        )
    });
    let _ = executor.finish(LIMIT);
    let dropped = records(&dir, "slow_dropped");
    assert_eq!(
        dropped
            .iter()
            .map(|record| record["dropped"].as_u64())
            .collect::<Vec<_>>(),
        [Some(3)],
        "{dropped:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_whole_exit_keeps_one_limit() {
    // WRITE-7, TELEM-9 (B4B-3): a telemetry whose write does not end and a write that does not end
    // in the lane: the exit ends within its one limit, not a limit for each part after the
    // telemetry. The limit is a time: each run of the three has a write and a folder of its own.
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let (key, log) = (format!("one-limit-{run}"), Arc::new(Signal::new()));
        let dir = test_folder::temp(&format!("zendo-exit-one-limit-{run}"));
        let _ = fs::remove_dir_all(&dir);
        let (results, _answers) = unbounded_channel();
        let mut executor = Executor::start_with(slow, Context::default(), results);
        let (writes, gate) = (Arc::clone(&log), Arc::new(Signal::new()));
        let held = Arc::clone(&gate);
        executor.set_telemetry(telemetry::Telemetry::writing(&dir, 1, move |_, _| {
            writes.set();
            held.set_within(WITHIN * 2);
            Ok(())
        }));
        executor.measure(serde_json::json!({ "kind": "probe" }));
        executor.run(held_write(&key));
        started(&key);
        let asked = Instant::now();
        let _ = executor.finish(Duration::from_millis(300));
        let took = asked.elapsed();
        log.wait("the exit gives the events to the telemetry, whose write does not end");
        executor.give_up();
        let_go(&key);
        gate.set();
        let _ = fs::remove_dir_all(&dir);
        over("the exit", took, Duration::from_millis(700))
    });
}

/// The previews that the fake service started, by the line that each asks for.
static PREVIEWS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// A preview of find that waits while the test holds `preview-<line>`, and a write as `slow`: a
/// fake slow service.
fn slow_preview(command: Cmd, context: &Context) -> Vec<Msg> {
    match command {
        Cmd::Docs(docs::Cmd::Find(find_io::Cmd::Preview { ticket, line, .. })) => {
            PREVIEWS.lock().unwrap().push(line);
            held_here(&format!("preview-{line}"));
            vec![Msg::docs(find_io::News::Preview {
                ticket,
                note: None,
                kept: None,
            })]
        }
        Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { dir, .. })) => {
            PREVIEWS.lock().unwrap().push(dir.to_string_lossy().len());
            Vec::new()
        }
        other => slow(other, context),
    }
}

fn preview(ticket: app::Ticket, line: usize) -> Cmd {
    Cmd::docs(find_io::Cmd::Preview {
        ticket,
        path: "a.md".into(),
        line,
        width: 80,
        height: 20,
    })
}

#[tokio::test]
async fn a_cancelled_request_gives_no_answer() {
    // TICKET-6, TICKET-8 (B4A-2): the cancel of a request that a newer one replaced aborts its
    // task: the task that runs gives no answer, and the newer one answers.
    let mut tickets = app::Latest::<()>::default();
    let ((first, _), (second, replaced)) = (tickets.start(), tickets.start());
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(slow_preview, Context::default(), results);
    hold("preview-7001");
    executor.run(preview(first, 7001));
    started("preview-7001");
    executor.run(Cmd::cancel(Task::Preview, replaced).expect("the replaced ticket"));
    executor.run(preview(second, 7002));
    let_go("preview-7001");
    let mut answered = Vec::new();
    executor
        .drain(&mut answers, |msg| {
            answered.extend(
                if let Msg::Docs(docs::News::Find(find_io::News::Preview { ticket, .. })) = msg {
                    Some(ticket)
                } else {
                    None
                },
            )
        })
        .await;
    assert_eq!(answered, [second], "only the newer request answers");
    assert_eq!(executor.aborts.len(), 0, "the ended tasks leave no handle");
}

#[test]
fn a_cancelled_request_that_waits_does_not_start() {
    // TICKET-7, TICKET-8 (B4A-2): a task that waits in the lane behind a write, whose request
    // ended, does not start.
    let mut tickets = app::Latest::<()>::default();
    let (ticket, _) = tickets.start();
    let (results, _answers) = unbounded_channel();
    let executor = Executor::start_with(slow_preview, Context::default(), results);
    executor.run(held_write("before-load"));
    // A folder whose name has 7,003 chars names this load in the list of the fake service.
    let dir = PathBuf::from("/".repeat(7003));
    executor.run(Cmd::docs(library_io::Cmd::LoadNotes {
        ticket,
        dir,
        extra: Vec::new(),
        open: None,
    }));
    executor.run(Cmd::cancel(Task::Notes, tickets.cancel()).expect("the ticket that waits"));
    // The lane does the write, then comes to the load.
    let_go("before-load");
    wait_until("the lane does the write and comes to the load", || {
        executor.idle()
    });
    assert!(
        !PREVIEWS.lock().unwrap().contains(&7003),
        "the load did not start"
    );
    assert_eq!(executor.aborts.len(), 0, "the load left no handle");
}

/// A read of the file of a step that waits while the test holds `step-<line>`, and the rest as
/// `slow_preview`: a fake slow disk.
fn slow_step_read(command: Cmd, context: &Context) -> Vec<Msg> {
    match command {
        Cmd::Read {
            why: why @ app::Why::Step { line, .. },
            ..
        } => {
            held_here(&format!("step-{}", line.unwrap_or_default()));
            vec![Msg::WasRead {
                why,
                text: Some(String::new()),
            }]
        }
        other => slow_preview(other, context),
    }
}

/// The read of the file of a step click on the line `line`.
fn step_read(ticket: app::Ticket, line: u32) -> Cmd {
    let why = app::Why::Step {
        place: "docs/a.md".into(),
        line: Some(line),
        output: None,
        ticket,
    };
    Cmd::Read {
        why,
        source: Source::File("/nowhere/docs/a.md".into()),
    }
}

#[tokio::test]
async fn a_cancelled_read_of_the_file_of_a_step_gives_no_answer() {
    // TICKET-6, TICKET-8 (A5R-2): the read of the file of a step click keeps an abort handle
    // while it runs; the cancel of a later click aborts it, and only the later read answers.
    let mut tickets = app::Latest::<()>::default();
    let ((first, _), (second, replaced)) = (tickets.start(), tickets.start());
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(slow_step_read, Context::default(), results);
    hold("step-1");
    executor.run(step_read(first, 1));
    started("step-1");
    assert_eq!(
        executor.aborts.len(),
        1,
        "the read that runs has its abort handle"
    );
    executor.run(Cmd::cancel(Task::Step, replaced).expect("the replaced ticket"));
    executor.run(step_read(second, 2));
    let_go("step-1");
    let ticket_of = |msg| {
        if let Msg::WasRead {
            why: app::Why::Step { ticket, .. },
            ..
        } = msg
        {
            Some(ticket)
        } else {
            None
        }
    };
    let mut answered = Vec::new();
    executor
        .drain(&mut answers, |msg| answered.extend(ticket_of(msg)))
        .await;
    assert_eq!(
        answered,
        [second],
        "only the read of the later click answers"
    );
    assert_eq!(executor.aborts.len(), 0, "the ended reads leave no handle");
}

// COMMAND-9: a command that only changes the memory of the runtime, or hands its work over to a
// worker, gets no answer: the cancel aborts the task of its ticket, the core follows the file of
// a new note, and the writer of the telemetry holds the event.
#[tokio::test]
async fn a_safe_command_gets_no_answer() {
    use crate::core::app::SafeCmd;
    let data = test_folder::own(
        env::temp_dir().join(format!("zendo-executor-safe-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&data);
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start(Context::default(), results);
    let ticket = app::Latest::<()>::default().start().0;
    let read = step_read(ticket, 1);
    executor.aborts.keep(read.task());
    let task = executor
        .aborts
        .take(read.task())
        .expect("the task of the read");
    let (asked, file) = (
        PathBuf::from("/r/docs/new.md"),
        PathBuf::from("/r/docs/new-2.md"),
    );
    executor
        .context
        .placed
        .lock()
        .unwrap()
        .insert(asked.clone(), file.clone());
    executor.services.borrow_mut().telemetry = telemetry::Telemetry::start(&data, 7);
    let event = shared_telemetry::Event {
        at: chrono::Utc::now(),
        pane: keys::Pane::Global,
        action: "quit",
        trigger: shared_telemetry::Trigger::Key,
        wait: None,
    };
    executor.run(Cmd::Safe(SafeCmd::Cancel(Task::Step, ticket)));
    executor.run(Cmd::Safe(SafeCmd::NoteFollowed {
        asked: asked.clone(),
    }));
    executor.run(Cmd::Safe(SafeCmd::Record(event.clone())));
    let held = executor.services.borrow().telemetry.waiting().to_vec();
    executor.finish(LIMIT);
    let _ = fs::remove_dir_all(&data);
    assert!(task.aborted(), "the task of the ticket is aborted");
    assert_eq!(
        executor.context.real(asked.clone()),
        asked,
        "the placed name is gone"
    );
    assert_eq!(held, [event], "the writer of the telemetry holds the event");
    assert!(answers.try_recv().is_err(), "no message comes");
}

/// Whether the test of the stop said that zendo ends by a panic: only that test sets it.
static ENDS_BY_A_PANIC: AtomicBool = AtomicBool::new(false);

// FAIL-9 (ADR 0044): once zendo ends by a panic, no command is performed: a write that waits in
// the lane behind a write that runs is not started, and neither is a write that the loop asks
// for then. The write that ran at the panic ends.
#[tokio::test]
async fn no_command_starts_once_zendo_ends_by_a_panic() {
    fn stopped() -> bool {
        ENDS_BY_A_PANIC.load(Ordering::SeqCst)
    }
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_stopping((slow, stopped), Context::default(), results);
    executor.run(held_write("stop-first"));
    executor.run(write("waits in the lane"));
    started("stop-first");
    ENDS_BY_A_PANIC.store(true, Ordering::SeqCst);
    executor.run(write("asked after the panic"));
    let_go("stop-first");
    let first = time::timeout(WITHIN, answers.recv()).await.ok().flatten();
    executor.finish(LIMIT);
    assert_eq!(text(first), "held:stop-first", "the write that ran ends");
    let later = answers_now(&mut answers);
    assert!(
        later.is_empty(),
        "a command started after the panic: {later:?}"
    );
}

// FAIL-9 (ADR 0044): once zendo ends by a panic, the executor starts no command that it does on
// the thread of the loop either: a cancel aborts no task, and the writer of the telemetry gets no
// event. A command that reaches `perform` on a thread of its own is not performed.
#[tokio::test]
async fn no_command_of_the_loop_starts_once_zendo_ends_by_a_panic() {
    use crate::core::app::SafeCmd;
    fn stopped() -> bool {
        true
    }
    fn performs(command: Cmd, _: &Context) -> Vec<Msg> {
        panic!("performed after the stop: {command:?}")
    }
    let data = test_folder::own(
        env::temp_dir().join(format!("zendo-executor-stopped-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&data);
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_stopping((performs, stopped), Context::default(), results);
    let ticket = app::Latest::<()>::default().start().0;
    let read = step_read(ticket, 1);
    executor.aborts.keep(read.task());
    let task = executor
        .aborts
        .take(read.task())
        .expect("the task of the read");
    executor.services.borrow_mut().telemetry = telemetry::Telemetry::start(&data, 7);
    let event = shared_telemetry::Event {
        at: chrono::Utc::now(),
        pane: keys::Pane::Global,
        action: "quit",
        trigger: shared_telemetry::Trigger::Key,
        wait: None,
    };
    executor.run(Cmd::Safe(SafeCmd::Cancel(Task::Step, ticket)));
    executor.run(Cmd::Safe(SafeCmd::Record(event)));
    let held = executor.services.borrow().telemetry.waiting().to_vec();
    executor.finish(LIMIT);
    let _ = fs::remove_dir_all(&data);
    assert!(!task.aborted(), "the cancel ran after the stop");
    assert!(
        held.is_empty(),
        "the telemetry took an event after the stop"
    );
    let command = Cmd::LoadState { root: "r".into() };
    let done = super::unless_stopped::<Router>(stopped, performs, command, &Context::default());
    assert!(done.is_empty() && answers.try_recv().is_err());
}

/// The asks of the test of the own thread whether zendo ends by a panic, so far.
static ASKED_IF_STOPPED: AtomicUsize = AtomicUsize::new(0);

/// A command was performed in the test of the own thread.
static PERFORMED_ON_A_THREAD: AtomicBool = AtomicBool::new(false);

/// A command was performed in the test of the late command.
static PERFORMED_LATE: AtomicBool = AtomicBool::new(false);

/// A command that is not in order and that no service takes: it goes to a thread of its own.
fn plain() -> Cmd {
    let command = Cmd::Tips {
        ask: tips::Cmd::Load(Default::default()),
        layers: Default::default(),
    };
    assert!(
        !command.in_order(),
        "the command of the test goes to the lane"
    );
    command
}

/// The answers until each sender of them is gone: each thread of a command is at its end then.
async fn threads_ended(answers: &mut UnboundedReceiver<Msg>) -> bool {
    let ended = async { while answers.recv().await.is_some() {} };
    time::timeout(WITHIN, ended).await.is_ok()
}

// FAIL-9 (ADR 0044): a panic that comes after the loop started a command on a thread of its own,
// and before that thread performs it: the command is not performed. The stop is false for the
// loop and true from then on; the thread is at its end when the last sender of the answers went.
#[tokio::test]
async fn a_command_on_its_own_thread_is_not_performed_after_the_stop() {
    fn stopped() -> bool {
        ASKED_IF_STOPPED.fetch_add(1, Ordering::SeqCst) > 0
    }
    fn marks(_: Cmd, _: &Context) -> Vec<Msg> {
        PERFORMED_ON_A_THREAD.store(true, Ordering::SeqCst);
        Vec::new()
    }
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_stopping((marks, stopped), Context::default(), results);
    executor.run(plain());
    executor.finish(LIMIT);
    drop(executor);
    assert!(
        threads_ended(&mut answers).await,
        "the thread of the command did not end"
    );
    assert_eq!(
        ASKED_IF_STOPPED.load(Ordering::SeqCst),
        2,
        "the loop and the thread ask"
    );
    assert!(
        !PERFORMED_ON_A_THREAD.load(Ordering::SeqCst),
        "performed after the stop"
    );
}

// FAIL-9 (ADR 0044): a command that the exit does late, on a thread of its own, is not performed
// once zendo ends by a panic.
#[tokio::test]
async fn a_late_command_is_not_performed_after_the_stop() {
    fn stopped() -> bool {
        true
    }
    fn marks(_: Cmd, _: &Context) -> Vec<Msg> {
        PERFORMED_LATE.store(true, Ordering::SeqCst);
        Vec::new()
    }
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_stopping((marks, stopped), Context::default(), results);
    executor.do_late(vec![plain()], Instant::now() + LIMIT);
    executor.finish(LIMIT);
    drop(executor);
    assert!(
        threads_ended(&mut answers).await,
        "the thread of the late command did not end"
    );
    assert!(
        !PERFORMED_LATE.load(Ordering::SeqCst),
        "performed after the stop"
    );
}

// ADR 0043, COMP-6: a message that the loop makes itself is the answer of one owner, whose type
// names the wrap: the agent group for a question that did not go, through the sink of the queue
// of the executor. A message of the root is no answer of an owner (the `compile_fail` test of
// `runtime::sink`).
const _: fn(&Sink<core_agent::NotSent>, core_agent::NotSent) -> bool = Sink::send;
const _: fn(&Executor) -> &UnboundedSender<Msg> = Executor::results;
