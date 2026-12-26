//! The executor alone, on the commands of the test program (`test_route`), which the test holds
//! until it lets them go: the lane, the queues of the writer, the exit, the aborts and the stop
//! (ADR 0049). The tests of the executor with the commands of the app are at the runtime root.
use super::super::digest;
use super::super::test_route::{Cmd, Msg, SAVE, Services, TestRoute, doc};
use super::unless_stopped;
use crate::core::shared::writes_io;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use std::{iter, thread};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use tokio::time;
use zendo_test_support::testing::waits::{WITHIN, wait_until};
use zendo_test_support::testing::{over, within_three_runs_now};

type Executor = super::Executor<TestRoute>;

/// The limit of the exit in a test where each command ends long before it.
const LIMIT: Duration = WITHIN;

/// The work of the test program: a save, a move or a load waits while the test holds its text,
/// and answers with its text; a write or a backup of a document waits while the test holds its
/// path, and tells that it ran; a request waits while the test holds `request-<text>`.
fn slow(command: Cmd, _: &()) -> Vec<Msg> {
    match command {
        Cmd::Save(text) | Cmd::Move(text) => {
            text.strip_prefix("held:").into_iter().for_each(held_here);
            vec![Msg::Did(text)]
        }
        Cmd::Load(key) => {
            held_here(&key);
            Vec::new()
        }
        Cmd::Write(path, body) => {
            held_here(&path.to_string_lossy());
            disk().started.push(format!("{} written", path.display()));
            vec![Msg::Did(format!(
                "{}:{body}",
                path.file_stem().unwrap_or_default().to_string_lossy()
            ))]
        }
        Cmd::Backup(path, _) => {
            disk().started.push(format!("backup {}", path.display()));
            CHANGED.notify_all();
            Vec::new()
        }
        Cmd::Request(_, text) => {
            held_here(&format!("request-{text}"));
            vec![Msg::Did(text)]
        }
        other => panic!("not a command of the test: {other:?}"),
    }
}

fn save(text: &str) -> Cmd {
    Cmd::Save(text.to_string())
}

/// A save that waits while the test holds `key`; it answers with the text `held:<key>`.
fn held_save(key: &str) -> Cmd {
    hold(key);
    save(&format!("held:{key}"))
}

/// A load, a command in order that only gives an answer, which waits while the test holds `key`.
fn held_load(key: &str) -> Cmd {
    hold(key);
    Cmd::Load(key.to_string())
}

/// A write of the document `name` that waits until the test lets its path go.
fn held_write(name: &str, body: &str) -> Cmd {
    hold(&doc(name).to_string_lossy());
    Cmd::Write(doc(name), body.to_string())
}

fn text(msg: Option<Msg>) -> String {
    match msg {
        Some(Msg::Did(text)) => text,
        other => panic!("not the answer of a command: {other:?}"),
    }
}

/// The texts of the answers that are there now, without the news of the writer.
fn answered(answers: &mut UnboundedReceiver<Msg>) -> Vec<String> {
    iter::from_fn(|| answers.try_recv().ok())
        .filter(|msg| !matches!(msg, Msg::Writes(_)))
        .map(|msg| text(Some(msg)))
        .collect()
}

/// The texts of the next `count` answers, each within `WITHIN`.
fn next_answers(answers: &mut UnboundedReceiver<Msg>, count: usize) -> Vec<String> {
    let mut got = Vec::new();
    wait_until(&format!("{count} answers"), || {
        got.extend(answered(answers));
        got.len() >= count
    });
    got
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

#[tokio::test]
async fn a_command_does_not_hold_its_caller() {
    // ASYNC-1, COMMAND-6: `run` returns while the command still runs, and the result comes later
    // as a message.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, (), results);
    executor.run(held_save("caller"));
    started("caller");
    assert!(answers.try_recv().is_err(), "the command ended at once");
    let_go("caller");
    let answer = time::timeout(WITHIN, answers.recv()).await;
    assert_eq!(
        text(answer.expect("the answer of the held save comes")),
        "held:caller"
    );
    executor.finish(LIMIT);
}

#[tokio::test]
async fn writes_end_in_the_order_of_their_requests() {
    // WRITE-1: the first save is held until the two after it were asked for, and its answer still
    // comes first.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, (), results);
    executor.run(held_save("order"));
    ["second", "third"]
        .into_iter()
        .for_each(|text| executor.run(save(text)));
    started("order");
    let_go("order");
    let mut order = Vec::new();
    for name in ["held:order", "second", "third"] {
        let answer = time::timeout(WITHIN, answers.recv()).await;
        order.push(text(
            answer.unwrap_or_else(|_| panic!("the answer of {name} comes")),
        ));
    }
    assert_eq!(order, ["held:order", "second", "third"]);
    executor.finish(LIMIT);
}

#[test]
fn the_exit_waits_for_the_writes() {
    // WRITE-7: `finish` returns when each save that was asked for is done.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, (), results);
    executor.run(held_save("exit-waits"));
    executor.run(save("0"));
    started("exit-waits");
    let gate = let_go_at_close(&executor, "exit-waits", 1);
    executor.finish(LIMIT);
    assert_eq!(answered(&mut answers), ["held:exit-waits", "0"]);
    gate.join().unwrap();
}

#[test]
fn the_exit_has_a_time_limit_and_loses_no_write() {
    // WRITE-7: a command that only gives an answer hangs in front of two saves. The exit ends
    // within its limit and names the save that did not end in it (S76-2); the saves are done, in
    // their order, on a thread of their own. The limit is a time: each run of the three has
    // commands of its own.
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let (load, first) = (format!("limit-load-{run}"), format!("limit-save-{run}"));
        let (results, mut answers) = unbounded_channel();
        let mut executor = Executor::start_with(slow, (), results);
        executor.run(held_load(&load));
        executor.run(held_save(&first));
        executor.run(save("0"));
        started(&load);
        let asked = Instant::now();
        assert_eq!(executor.finish(Duration::from_millis(300)), Some(SAVE));
        let took = asked.elapsed();
        let_go(&first);
        assert_eq!(
            next_answers(&mut answers, 2),
            [format!("held:{first}"), "0".to_string()],
            "the saves behind the load are done, in their order"
        );
        let_go(&load);
        executor.give_up();
        over(
            "the exit with a load that hangs",
            took,
            Duration::from_millis(1000),
        )
    });
}

#[test]
fn the_exit_does_not_start_a_read_whose_answer_nobody_takes() {
    // WRITE-7: at the exit, a load that waits behind a save is not done; the save is. The save
    // ends only after the exit closed the lane.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, (), results);
    executor.run(held_save("before-load"));
    executor.run(held_load("not-loaded"));
    executor.run(save("0"));
    started("before-load");
    let gate = let_go_at_close(&executor, "before-load", 1);
    assert_eq!(executor.finish(LIMIT), None);
    gate.join().unwrap();
    assert!(!was_started("not-loaded"), "the exit started the load");
    let_go("not-loaded");
    assert_eq!(answered(&mut answers), ["held:before-load", "0"]);
}

#[test]
fn the_exit_does_not_give_up_a_write_that_runs() {
    // WRITE-7: a save that still runs after the limit is not lost: the exit names it, so that the
    // screen can say it, and the drop waits for it within the limit. The limits are times: each
    // run of the three has a save of its own.
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let key = format!("runs-{run}");
        let (results, mut answers) = unbounded_channel();
        let mut executor = Executor::start_with(slow, (), results);
        executor.run(held_save(&key));
        executor.run(save("0"));
        let asked = Instant::now();
        assert_eq!(executor.finish(Duration::from_millis(100)), Some(SAVE));
        let took = asked.elapsed();
        assert!(answered(&mut answers).is_empty(), "the save still runs");
        // The drop waits for them within the limit: its exit is the second close of the lane.
        let gate = let_go_at_close(&executor, &key, 2);
        drop(executor);
        let done = answered(&mut answers);
        gate.join().unwrap();
        over("the limit of the exit", took, Duration::from_millis(700))?;
        (done == [format!("held:{key}"), "0".to_string()])
            .then_some(())
            .ok_or_else(|| {
                format!("the drop did not wait for the saves within its limit: {done:?}")
            })
    });
}

#[test]
fn an_executor_that_is_dropped_does_its_writes() {
    // WRITE-7: a way out of the loop with no `finish`, as an error of the draw, loses no save.
    // The drop waits within the limit of the exit, a time: each run of the three has a save of
    // its own.
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let key = format!("dropped-{run}");
        let (results, mut answers) = unbounded_channel();
        let executor = Executor::start_with(slow, (), results);
        executor.run(held_save(&key));
        executor.run(save("0"));
        started(&key);
        let gate = let_go_at_close(&executor, &key, 1);
        drop(executor);
        let done = answered(&mut answers);
        gate.join().unwrap();
        (done == [format!("held:{key}"), "0".to_string()])
            .then_some(())
            .ok_or_else(|| format!("the drop did not do the saves within its limit: {done:?}"))
    });
}

#[test]
fn an_ordered_command_waits_for_the_writes_of_documents_before_it() {
    // WRITE-1, FILES-13, JUMP-3: the writes of two documents run side by side; a command in
    // order that the program asked for after them runs when both are done. The test holds the
    // write of the first document until the second answered.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, (), results);
    executor.run(held_write("ordered-a", "a"));
    executor.run(Cmd::Write(doc("ordered-b"), "b".into()));
    executor.run(Cmd::Move("0".into()));
    started(&doc("ordered-a").to_string_lossy());
    let mut got = Vec::new();
    wait_until(
        "the answer of the second document, which did not wait for the first",
        || {
            got.extend(answered(&mut answers));
            !got.is_empty()
        },
    );
    assert_eq!(got, ["ordered-b:b"], "the command in order did not wait");
    let_go(&doc("ordered-a").to_string_lossy());
    assert_eq!(executor.finish(LIMIT), None);
    assert_eq!(answered(&mut answers), ["ordered-a:a", "0"]);
}

#[test]
fn the_exit_waits_for_the_writes_of_documents() {
    // WRITE-7: the writes of documents run in queues of their own; `finish` waits for them, and
    // names one that still runs after the limit; the drop waits for it within the limit. The
    // limits are times: each run of the three has a document of its own.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, (), results);
    executor.run(held_write("exit-a", "a"));
    let path = doc("exit-a").to_string_lossy().to_string();
    started(&path);
    let gate = let_go_at_close(&executor, &path, 1);
    assert_eq!(executor.finish(LIMIT), None);
    assert_eq!(answered(&mut answers), ["exit-a:a"]);
    gate.join().unwrap();

    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let name = format!("exit-runs-{run}");
        let path = doc(&name).to_string_lossy().to_string();
        let (results, mut answers) = unbounded_channel();
        let mut executor = Executor::start_with(slow, (), results);
        executor.run(held_write(&name, "a"));
        started(&path);
        assert_eq!(
            executor.finish(Duration::from_millis(100)),
            Some(WRITE_ENDS)
        );
        assert!(answered(&mut answers).is_empty(), "the write still runs");
        // The drop waits for them within the limit: its exit is the second close of the lane.
        let gate = let_go_at_close(&executor, &path, 2);
        drop(executor);
        let done = answered(&mut answers);
        gate.join().unwrap();
        (done == [format!("{name}:a")])
            .then_some(())
            .ok_or_else(|| {
                format!("the drop did not wait for the write within its limit: {done:?}")
            })
    });
}

/// What the exit names when the writer did not end within its limit.
const WRITE_ENDS: &str = "the write of a document";

// WRITE-29, WRITE-1: the router gives a command of a backup to the writer, in the queue of the
// path of its file: it runs after the write of that file, and does not wait for the write of
// another file, which the test still holds.
#[test]
fn a_command_of_a_backup_waits_only_for_the_writes_of_its_file() {
    let (a, b) = (doc("backup-a"), doc("backup-b"));
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, (), results);
    executor.run(held_write("backup-a", "a"));
    executor.run(held_write("backup-b", "b"));
    started(&a.to_string_lossy());
    started(&b.to_string_lossy());
    executor.run(Cmd::Backup(a.clone(), "look".into()));
    wait_until(
        "the command of the backup waits in the queue of its file",
        || executor.writer.waiting(&a) == 1,
    );
    let_go(&a.to_string_lossy());
    started(&format!("backup {}", a.display()));
    let order = disk().started.clone();
    let at = |key: String| order.iter().position(|started| *started == key);
    let (written, backup) = (
        at(format!("{} written", a.display())),
        at(format!("backup {}", a.display())),
    );
    assert!(
        written.zip(backup).is_some_and(|(w, k)| w < k),
        "the command of the backup ran after the write of its file: {order:?}"
    );
    assert_eq!(
        at(format!("{} written", b.display())),
        None,
        "the write of the other file still waits"
    );
    let_go(&b.to_string_lossy());
    assert_eq!(executor.finish(LIMIT), None);
    let mut got = answered(&mut answers);
    got.sort();
    assert_eq!(got, ["backup-a:a", "backup-b:b"]);
}

/// The records of the kind `kind` that the services of the test program took.
fn records(executor: &Executor, kind: &str) -> Vec<serde_json::Value> {
    let services = executor.services.borrow();
    let records = services.records.lock().unwrap();
    records
        .iter()
        .filter(|record| record["kind"] == kind)
        .cloned()
        .collect()
}

// FRAME-9 (S81-19, 8.5): a minute of writes is due at its end, and goes to the services at the
// wake of the loop then, not at the next write; the minute that runs goes at the end, also of a
// way out by an error or a panic, which all end the executor.
#[tokio::test]
async fn the_digest_of_a_minute_goes_out_at_the_tick_and_at_the_end() {
    let (results, _answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, (), results);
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
    let digests = records(&executor, "frame_writes");
    assert_eq!(
        digests
            .iter()
            .map(|record| record["count"].as_u64())
            .collect::<Vec<_>>(),
        [Some(1), Some(1)],
        "{digests:?}"
    );
}

#[tokio::test]
async fn a_cancelled_request_gives_no_answer() {
    // TICKET-6, TICKET-8 (B4A-2): the cancel of a request that a newer one replaced aborts its
    // task: the task that runs keeps its handle and gives no answer, and the newer one answers.
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(slow, (), results);
    hold("request-first");
    executor.run(Cmd::Request(7001, "first".into()));
    started("request-first");
    assert_eq!(
        executor.aborts.len(),
        1,
        "the request that runs has its abort handle"
    );
    executor.run(Cmd::Cancel(7001));
    executor.run(Cmd::Request(7002, "second".into()));
    let_go("request-first");
    let mut got = Vec::new();
    executor
        .drain(&mut answers, |msg| got.push(text(Some(msg))))
        .await;
    assert_eq!(got, ["second"], "only the newer request answers");
    assert_eq!(executor.aborts.len(), 0, "the ended tasks leave no handle");
}

/// The requests that started in the test of the request that waits.
static WAITED: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[test]
fn a_cancelled_request_that_waits_does_not_start() {
    // TICKET-7, TICKET-8 (B4A-2): a task that waits in the lane behind a save, whose request
    // ended, does not start.
    fn queued(command: Cmd, cx: &()) -> Vec<Msg> {
        match command {
            Cmd::Queued(_, text) => {
                WAITED.lock().unwrap().push(text);
                Vec::new()
            }
            other => slow(other, cx),
        }
    }
    let (results, _answers) = unbounded_channel();
    let executor = Executor::start_with(queued, (), results);
    executor.run(held_save("before-request"));
    executor.run(Cmd::Queued(7003, "the request that waits".into()));
    executor.run(Cmd::Cancel(7003));
    let_go("before-request");
    wait_until("the lane does the save and comes to the request", || {
        executor.idle()
    });
    assert!(
        WAITED.lock().unwrap().is_empty(),
        "the request did not start"
    );
    assert_eq!(executor.aborts.len(), 0, "the request left no handle");
}

/// Whether the test of the stop said that zendo ends by a panic: only that test sets it.
static ENDS_BY_A_PANIC: AtomicBool = AtomicBool::new(false);

// FAIL-9 (ADR 0044): once zendo ends by a panic, no command is performed: a save that waits in
// the lane behind a save that runs is not started, and neither is a save that the loop asks for
// then. The save that ran at the panic ends.
#[tokio::test]
async fn no_command_starts_once_zendo_ends_by_a_panic() {
    fn stopped() -> bool {
        ENDS_BY_A_PANIC.load(Ordering::SeqCst)
    }
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_served((slow, stopped), (), results, Services::default());
    executor.run(held_save("stop-first"));
    executor.run(save("waits in the lane"));
    started("stop-first");
    ENDS_BY_A_PANIC.store(true, Ordering::SeqCst);
    executor.run(save("asked after the panic"));
    let_go("stop-first");
    let first = time::timeout(WITHIN, answers.recv()).await.ok().flatten();
    executor.finish(LIMIT);
    assert_eq!(text(first), "held:stop-first", "the save that ran ends");
    let later = answered(&mut answers);
    assert!(
        later.is_empty(),
        "a command started after the panic: {later:?}"
    );
}

// FAIL-9 (ADR 0044): once zendo ends by a panic, the executor starts no command that it does on
// the thread of the loop either: a cancel aborts no task, and a service gets no command. A
// command that reaches `perform` on a thread of its own is not performed.
#[tokio::test]
async fn no_command_of_the_loop_starts_once_zendo_ends_by_a_panic() {
    fn stopped() -> bool {
        true
    }
    fn performs(command: Cmd, _: &()) -> Vec<Msg> {
        panic!("performed after the stop: {command:?}")
    }
    let (results, mut answers) = unbounded_channel();
    let mut executor =
        Executor::start_served((performs, stopped), (), results, Services::default());
    executor.aborts.keep(Some(7));
    let task = executor
        .aborts
        .take(Some(7))
        .expect("the task of the request");
    executor.run(Cmd::Cancel(7));
    executor.run(Cmd::Serve("record".into()));
    let taken = executor.services.borrow().taken.lock().unwrap().clone();
    executor.finish(LIMIT);
    assert!(!task.aborted(), "the cancel ran after the stop");
    assert!(taken.is_empty(), "a service took a command after the stop");
    let done = unless_stopped::<TestRoute>(stopped, performs, save("late"), &());
    assert!(done.is_empty() && answers.try_recv().is_err());
}

/// The asks of the test of the own thread whether zendo ends by a panic, so far.
static ASKED_IF_STOPPED: AtomicUsize = AtomicUsize::new(0);

/// A command was performed in the test of the own thread.
static PERFORMED_ON_A_THREAD: AtomicBool = AtomicBool::new(false);

/// A command was performed in the test of the late command.
static PERFORMED_LATE: AtomicBool = AtomicBool::new(false);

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
    fn marks(_: Cmd, _: &()) -> Vec<Msg> {
        PERFORMED_ON_A_THREAD.store(true, Ordering::SeqCst);
        Vec::new()
    }
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_served((marks, stopped), (), results, Services::default());
    executor.run(Cmd::Request(1, "on its own thread".into()));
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
    fn marks(_: Cmd, _: &()) -> Vec<Msg> {
        PERFORMED_LATE.store(true, Ordering::SeqCst);
        Vec::new()
    }
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_served((marks, stopped), (), results, Services::default());
    executor.do_late(vec![Cmd::Move("late".into())], Instant::now() + LIMIT);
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

// ADR 0043, WRITE-2: the writer tells the end of the requests of a path through the outlet that
// carries the queue of the answers too: the end comes after the answer of the write.
#[test]
fn the_end_of_the_writes_of_a_path_comes_after_their_answer() {
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, (), results);
    executor.run(Cmd::Write(doc("ends"), "a".into()));
    assert_eq!(executor.finish(LIMIT), None);
    let got: Vec<Msg> = iter::from_fn(|| answers.try_recv().ok()).collect();
    assert!(
        matches!(
            &got[..],
            [Msg::Did(text), Msg::Writes(writes_io::News::Ended { path, done: 1 })]
                if text == "ends:a" && *path == doc("ends")
        ),
        "the answer of the write, then its end: {got:?}"
    );
}
