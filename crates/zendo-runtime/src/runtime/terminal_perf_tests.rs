//! The acceptance test of the time budget (BUDGET-1) in the loop of the program: the real loop,
//! executor and disk, a test terminal, and generated data in a folder of the test. The user opens
//! and browses large documents, writes in them and saves, browses a long transcript in the chat,
//! and opens a large tree. The budget of zero makes each cycle and each `update` a record of the
//! telemetry.
//!
//! Each step of the user has a reference, its longest cycle on `main` rounded up to the next whole
//! millisecond, and a gate 20 % above it (`terminal_perf_reference_tests.rs`). The test runs at
//! most three times; each step keeps its best of the runs so far, the least longest cycle, and is
//! a bound of its own: the test passes after the first run at which no step is above its gate,
//! also when no single run had each step within it. A step with no reference fails. The step
//! `start` is the loop from its first commands up to its first frame, after the data are loaded
//! (for the transcript, after its events were applied): it has no gate, and its numbers are
//! information. The budget of 8 ms for a cycle and the 4 ms of a slow `update` are printed for
//! each step and fail no step: on `main` the open of the chat on a long transcript and the open of
//! every folder of a large tree (`*`) are over them.
//!
//! A step ends when the loop waits again with no frame on its way to the terminal. The harness
//! does not see the commands of the step that still run: a thread of a command, the ordered lane,
//! a service, or a source of a subscription. Their answers can come in the next step, and their
//! cycles then count there.
//!
//! A build with debug checks is slower than the program, so a debug build skips the runs:
//! `cargo test --release --lib -- runtime::terminal::perf --nocapture --test-threads=1`
//! runs them and prints the numbers of each step; `.githooks/perf-compare.sh` compares two
//! revisions.
use super::start::begin_with;
use super::{Start, run_on, tests};
use crate::core::app;
use crate::core::app::{Msg, info, new, query, step};
use crate::runtime::Engine;
use crate::runtime::Executor;
use crate::runtime::perform::Context;
use crate::runtime::platform::budget::{BUDGET, Budget};
use crate::runtime::platform::clock;
use crate::runtime::platform::frames::Hold;
use crate::runtime::platform::program::Program;
use crate::runtime::platform::{budget, syntax_load};
use crate::setup::config;
use crate::setup::config::layers;
use crate::{runtime, telemetry};
use ratatui::backend::TestBackend;
use reference::{Bound, Verdict, bound, change, listed};
use serde_json::Value;
use std::cell::RefCell;
use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use std::{env, fs, io, panic, process, thread};
use tokio::sync::mpsc;
use tokio::{task, time};
use user::{Frames, HEIGHT, Step, User, WIDTH, Watched};
use zendo_test_support::test_folder;
use zendo_test_support::testing;

#[path = "terminal_perf_data_tests.rs"]
mod data;
#[path = "terminal_perf_reference_tests.rs"]
mod reference;
#[path = "terminal_perf_steps_tests.rs"]
mod steps;
#[path = "terminal_perf_user_tests.rs"]
mod user;

/// The step of the loop from its first commands up to its first frame, after the data are loaded
/// (for the transcript, after its events were applied): no gate.
const START: &str = "start";

/// The budget of a cycle, and half of it, where an `update` gets a record of its own, in
/// microseconds: information for each step.
const BUDGET_MICROS: u64 = BUDGET.as_micros() as u64;
const UPDATE_MICROS: u64 = BUDGET_MICROS / 2;

thread_local! {
    /// The data folder of the telemetry of the run of this thread, for `begin_perf`.
    static DATA: RefCell<PathBuf> = const { RefCell::new(PathBuf::new()) };
}

/// The channel of the messages of the services of the loop that runs: one loop runs at a time
/// (`serial(shown)`).
static RESULTS: Mutex<Option<mpsc::UnboundedSender<Msg>>> = Mutex::new(None);

/// The executor of the program on the disk, with the telemetry in `DATA` and a budget of zero: each
/// cycle and each `update` is a record with its time.
fn begin_perf(app: &Engine, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    *RESULTS.lock().unwrap() = Some(results.clone());
    let executor = begin_with(app, start, results, |app, results| {
        Executor::start(Context::new(query::root(app).to_path_buf()), results)
    });
    executor.set_telemetry(telemetry::Telemetry::start(
        &DATA.with(|data| data.borrow().clone()),
        process::id(),
    ));
    executor.set_budget(Budget::each_cycle());
    executor
}

/// The folder of a run, which an earlier run left nothing in: `.git` and the config of the app,
/// with no music and no tips. The end of the thread of the test removes it.
fn root(name: &str) -> PathBuf {
    let root = test_folder::temp(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join(".git/objects")).unwrap();
    fs::create_dir_all(root.join(".git/refs")).unwrap();
    fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::write(
        root.join("zendo-config.toml"),
        "music = false\ntips = false\n",
    )
    .unwrap();
    root
}

/// The app of the program in `root`, with the agent `/bin/false` or `offline`, and its first
/// commands, with the size of the terminal.
fn app_at(root: &Path, offline: bool) -> (Engine, Vec<app::Cmd>) {
    let user_config = root.join("zendo-config.toml");
    let config = app::Config {
        root: root.to_path_buf(),
        notes_dir: root.join("docs/notes"),
        agent: "/bin/false".into(),
        agent_env: Default::default(),
        offline,
        notes_repo: None,
        notes_off: None,
        user_config,
        programs: Default::default(),
    };
    let locks = Context::new(root.to_path_buf()).locks;
    let user = layers::load_in(&locks, &config.user_config, &Default::default()).cfg;
    syntax_load::init(
        user.highlight.as_ref(),
        &config.user_config.with_file_name("syntaxes"),
    );
    let (mut app, first) = new::init(
        config,
        &config::settings_of(&user, &locks),
        runtime::terminal::machine(),
        clock::now(),
        runtime::terminal::app_identity(),
        false,
    );
    let sized = step::update(
        &mut app,
        Msg::Resize {
            width: WIDTH,
            height: HEIGHT,
        },
        clock::now(),
    );
    (Engine::new(app), first.into_iter().chain(sized).collect())
}

/// The loop of `app` from the commands `first`, with the user of `script`, until the script ends
/// and quits: the steps of the script, and the records of the telemetry in `root`.
async fn drive(
    app: &mut Engine,
    first: Vec<app::Cmd>,
    root: &Path,
    script: impl FnOnce(&mut User) + Send + 'static,
) -> (Vec<Step>, Vec<Value>) {
    let data = root.join("telemetry-data");
    DATA.with(|cell| *cell.borrow_mut() = data.clone());
    // The loop runs on this thread: its cycles leave out the waits for a CPU of a loaded machine.
    budget::without_stalls(testing::stalled);
    tests::forget_the_waits();
    let mut start = Start {
        first,
        ..Start::default()
    };
    tests::plays_nothing(&mut start);
    let (frames, (keys_tx, mut keys)) = (Frames::default(), mpsc::unbounded_channel());
    let (watched, began) = (frames.clone(), (Instant::now(), chrono::Utc::now()));
    let user = thread::spawn(move || {
        // The loop has its channel of the services when its first frame is out.
        let mut user = User::new(keys_tx.clone(), watched, began);
        user.step(START, |user| {
            user.shows(began.0, "the first frame", |_| true)
        });
        user.with_results(RESULTS.lock().unwrap().clone());
        let done = panic::catch_unwind(AssertUnwindSafe(|| script(&mut user)));
        let _ = keys_tx.send(tests::quit_key());
        done.map(|()| user.steps)
    });
    let terminal =
        ratatui::Terminal::new(Watched(TestBackend::new(WIDTH, HEIGHT), frames)).unwrap();
    let ran = run_on(
        (terminal, io::sink(), Hold::EachFrame),
        app,
        &mut keys,
        &mut start,
        begin_perf,
    );
    let ended = time::timeout(tests::ENDS_WITHIN.saturating_mul(5), ran)
        .await
        .expect("the loop ends");
    let steps = task::spawn_blocking(move || user.join())
        .await
        .unwrap()
        .expect("the user thread");
    let steps = steps.unwrap_or_else(|panic| panic::resume_unwind(panic));
    assert!(ended.is_ok(), "{ended:?}");
    let last = steps
        .last()
        .map(|step| step.to - chrono::Duration::milliseconds(1));
    let records = telemetry::read_when(&data, tests::WITHIN, |records| {
        records
            .iter()
            .any(|record| at_of(record).is_some_and(|at| last.is_none_or(|last| at >= last)))
    });
    (steps, records)
}

/// The numbers of a step: its cycles, the longest cycle and the longest `update`, in microseconds,
/// with what they held, and its time.
struct Numbers {
    step: String,
    cycles: usize,
    cycle: u64,
    update: u64,
    what: String,
    took: Duration,
}

/// The time of a record of the telemetry.
fn at_of(record: &Value) -> Option<chrono::DateTime<chrono::Utc>> {
    record["at"]
        .as_str()
        .and_then(|at| chrono::DateTime::parse_from_rfc3339(at).ok())
        .map(|at| at.with_timezone(&chrono::Utc))
}

fn micros(record: &Value) -> u64 {
    record["micros"].as_u64().unwrap_or(0)
}

/// The numbers of each step from the records of its time.
fn numbers(steps: &[Step], records: &[Value]) -> Vec<Numbers> {
    let of = |step: &Step, kind: &str| -> Vec<&Value> {
        // A record has the millisecond of its time; a step starts in a millisecond of its own.
        let from = step.from.timestamp_millis();
        let inside = |record: &&Value| {
            at_of(record).is_some_and(|at| at.timestamp_millis() >= from && at <= step.to)
        };
        records
            .iter()
            .filter(|record| record["kind"] == kind)
            .filter(inside)
            .collect()
    };
    let numbers = |step: &Step| {
        let (cycles, updates) = (of(step, "slow_cycle"), of(step, "slow_update"));
        let longest = cycles.iter().max_by_key(|record| micros(record));
        let slowest = updates.iter().max_by_key(|record| micros(record));
        let what = format!(
            "cycle {}, update {}",
            longest.map_or(Value::Null, |record| record["messages"].clone()),
            slowest.map_or(Value::Null, |record| record["message"].clone())
        );
        Numbers {
            step: step.name.clone(),
            cycles: cycles.len(),
            cycle: longest.map_or(0, |record| micros(record)),
            update: slowest.map_or(0, |record| micros(record)),
            what,
            took: step.took,
        }
    };
    steps.iter().map(numbers).collect()
}

/// The report of the best numbers of a step against its bound, with the budget as information.
fn report(n: &Numbers, bound: Bound, verdict: Verdict) -> String {
    let ms = |micros: u64| format!("{:.3} ms", micros as f64 / 1_000.0);
    let budget = |value: u64, of: u64| {
        if value <= of {
            format!("within {}", ms(of))
        } else {
            format!("over {}", ms(of))
        }
    };
    format!(
        "{}: cycle {} (reference {}, gate {}, {:+.1} %): {}; information: cycle {} of the budget, update {} {} of a slow update; {} cycles, {} ms; {}",
        n.step,
        ms(n.cycle),
        ms(bound.reference),
        ms(bound.gate),
        change(bound.reference, n.cycle),
        verdict.word(),
        budget(n.cycle, BUDGET_MICROS),
        ms(n.update),
        budget(n.update, UPDATE_MICROS),
        n.cycles,
        n.took.as_millis(),
        n.what
    )
}

/// Prints the numbers `numbers` of the run `run` of `test` against their bounds, and checks them:
/// each step has its cycles and its reference, and no longest cycle is above its gate. The budget
/// fails no step.
fn checked(test: &str, run: usize, numbers: &[Numbers]) -> Result<(), String> {
    let empty: Vec<&str> = numbers
        .iter()
        .filter(|n| n.cycles == 0)
        .map(|n| n.step.as_str())
        .collect();
    assert!(empty.is_empty(), "a step with no cycle: {empty:?}");
    let failed: Vec<String> = numbers
        .iter()
        .filter_map(|n| {
            let Some(bound) = bound(test, &n.step) else {
                eprintln!(
                    "{test} after run {run}: {}: cycle {:.3} ms, no gate; {} cycles, {} ms; {}",
                    n.step,
                    n.cycle as f64 / 1_000.0,
                    n.cycles,
                    n.took.as_millis(),
                    n.what
                );
                return (n.step != START).then(|| format!("{}: no reference", n.step));
            };
            let verdict = Verdict::of(bound, n.cycle);
            let line = report(n, bound, verdict);
            eprintln!("{test} after run {run}: {line}");
            (verdict == Verdict::Over).then_some(line)
        })
        .collect();
    failed
        .is_empty()
        .then_some(())
        .ok_or_else(|| format!("{test}, after run {run}, over the gate: {failed:#?}"))
}

/// Prints the line of each step of a run for `.githooks/perf-compare.sh`: test, step, longest
/// cycle, longest `update`, cycles, time in ms, run, reference and gate, separated by tabs.
fn printed(test: &str, run: usize, numbers: &[Numbers]) {
    for n in numbers {
        let bound = bound(test, &n.step).unwrap_or(Bound {
            reference: 0,
            gate: 0,
        });
        println!(
            "PERF\t{test}\t{}\t{}\t{}\t{}\t{}\t{run}\t{}\t{}",
            n.step,
            n.cycle,
            n.update,
            n.cycles,
            n.took.as_millis(),
            bound.reference,
            bound.gate
        );
    }
}

/// Keeps in `best` the least longest cycle and the least longest `update` of each step of `numbers`.
fn kept(best: &mut Vec<Numbers>, numbers: Vec<Numbers>) {
    for n in numbers {
        match best.iter_mut().find(|b| b.step == n.step) {
            Some(b) if n.cycle < b.cycle => {
                *b = Numbers {
                    update: n.update.min(b.update),
                    ..n
                }
            }
            Some(b) => b.update = b.update.min(n.update),
            None => best.push(n),
        }
    }
}

/// The number of runs that `ZENDO_PERF_RUNS` asks for: 1, 2 or 3; none for any other value.
fn runs_asked(value: Option<&str>) -> Option<usize> {
    value
        .and_then(|value| value.parse().ok())
        .filter(|runs| (1..=3).contains(runs))
}

/// Runs `run` one time after the other and keeps the best numbers of each step. With
/// `ZENDO_PERF_RUNS` (`.githooks/perf-compare.sh`), exactly that many runs, and then the check of
/// the best of them; else at most three runs (AGENTS.md, Tests), and the test passes after the
/// first run at which no step is over its gate. First the reference table of the test, for the
/// script.
async fn best_of_three<F: Future<Output = Vec<Numbers>>>(test: &str, mut run: impl FnMut() -> F) {
    if cfg!(debug_assertions) {
        eprintln!(
            "{test}: skipped in a debug build; run it with `cargo test --release --lib -- runtime::terminal::perf --nocapture --test-threads=1`"
        );
        return;
    }
    for (step, bound) in listed(test) {
        println!(
            "PERF-REF\t{test}\t{step}\t{}\t{}",
            bound.reference, bound.gate
        );
    }
    let best = RefCell::new(Vec::new());
    let mut count = 0;
    let mut one = || {
        count += 1;
        let (number, ran, best) = (count, run(), &best);
        async move {
            let numbers = ran.await;
            printed(test, number, &numbers);
            let mut best = best.borrow_mut();
            kept(&mut best, numbers);
            checked(test, number, &best)
        }
    };
    let Some(runs) = runs_asked(env::var("ZENDO_PERF_RUNS").ok().as_deref()) else {
        return testing::within_three_runs(one).await;
    };
    let mut last = Ok(());
    for _ in 0..runs {
        last = one().await;
    }
    last.unwrap_or_else(|over| panic!("the best of {runs} runs: {over}"));
}

/// A run of the document of `bytes` bytes: the app starts with no document; the user opens it with
/// the find panel, browses it in read mode and in write mode, writes in it and saves.
async fn document_run(test: &str, bytes: usize) -> Vec<Numbers> {
    let root = root(test);
    let file = root.join("large.md");
    fs::write(&file, data::markdown(bytes)).unwrap();
    let (mut app, first) = app_at(&root, true);
    let (steps, records) = drive(&mut app, first, &root, move |user| {
        steps::document(user, &file)
    })
    .await;
    let _ = fs::remove_dir_all(&root);
    numbers(&steps, &records)
}

// BUDGET-1: a document of 10 MB opens, scrolls with the wheel and by pages, goes to its
// end and its top, in read mode and in write mode, takes typed keys and saves, with the longest
// cycle of each step within its gate. Serial with the loops of the other tests: one loop at a time
// uses `RESULTS`, the wait of the loop and the shown frame of the process.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_document_of_10_mb_stays_within_its_gates() {
    let test = "perf-document-10-mb";
    best_of_three(test, || document_run(test, 10 << 20)).await;
}

// BUDGET-1: as for 10 MB, with a document of 50 MB. Serial with the loops of the other tests: one
// loop at a time uses `RESULTS`, the wait of the loop and the shown frame of the process.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_document_of_50_mb_stays_within_its_gates() {
    let test = "perf-document-50-mb";
    best_of_three(test, || document_run(test, 50 << 20)).await;
}

/// A run of the transcript of the largest real session: the events come to the core as the agent
/// sends them, then the user opens the chat and browses the transcript while more events come.
async fn transcript_run(test: &str) -> Vec<Numbers> {
    let root = root(test);
    let (mut app, mut first) = app_at(&root, false);
    let key = info::key(&app);
    for event in data::transcript(&key, &data::LARGEST) {
        first.extend(app.update(Msg::agent(event), clock::now()));
    }
    let more = data::transcript(
        &key,
        &data::Shape {
            users: 20,
            answers: 40,
            tools: 40,
        },
    );
    let (steps, records) = drive(&mut app, first, &root, move |user| {
        steps::transcript(user, more)
    })
    .await;
    let _ = fs::remove_dir_all(&root);
    numbers(&steps, &records)
}

// BUDGET-1: the chat opens on a transcript of the size and the shape of the largest real
// session, takes more events of the agent, scrolls with the wheel and by pages, and goes to the top
// and the end of the transcript, with the longest cycle of each step within its gate. Serial with
// the loops of the other tests: one loop at a time uses `RESULTS`, the wait of the loop and the
// shown frame of the process.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_long_transcript_stays_within_its_gates() {
    let test = "perf-transcript";
    best_of_three(test, || transcript_run(test)).await;
}

/// A run of the tree of 5,000 files: the tree opens and scans, opens each folder, and goes to its
/// end and its top.
async fn tree_run(test: &str) -> Vec<Numbers> {
    let root = root(test);
    data::tree(&root, 50);
    let (mut app, first) = app_at(&root, true);
    let (steps, records) = drive(&mut app, first, &root, steps::tree).await;
    let _ = fs::remove_dir_all(&root);
    numbers(&steps, &records)
}

// BUDGET-1: the tree of a folder of 5,000 files opens, scans, opens each folder, and goes
// to its end and its top, with the longest cycle of each step within its gate. Serial with the
// loops of the other tests: one loop at a time uses `RESULTS`, the wait of the loop and the shown
// frame of the process.
#[tokio::test]
#[serial_test::serial(shown)]
async fn the_scan_of_a_large_tree_stays_within_its_gates() {
    let test = "perf-tree";
    best_of_three(test, || tree_run(test)).await;
}

// AGENTS.md, Boyscout review (part III): the reference of a step is its longest cycle on `main`
// rounded up to the next whole millisecond, and its gate is the reference +20 %: a step whose
// longest cycle is above its gate fails, a step at its gate passes, and a step with no reference
// fails. A step faster than its reference by a whole millisecond or more asks for a lower reference
// and passes. The budget of a cycle and of an `update` (BUDGET-1) is information and fails no step.
#[test]
fn a_step_over_its_gate_fails_the_check() {
    let expand = bound("perf-tree", "tree_expand").expect("a reference of tree_expand");
    assert_eq!(
        expand.gate,
        expand.reference * 6 / 5,
        "the gate is the reference +20 %"
    );
    assert_eq!(
        expand.reference % 1_000,
        0,
        "a reference is whole milliseconds"
    );
    let rows = bound("perf-tree", "tree_rows").expect("a reference of tree_rows");
    let two = Bound::of_millis(2);
    assert_eq!(
        [Verdict::of(two, 2_400), Verdict::of(two, 2_401)],
        [Verdict::Within, Verdict::Over],
        "the gate of 2 ms is 2.4 ms"
    );
    assert_eq!(
        [Verdict::of(two, 1_001), Verdict::of(two, 1_000)],
        [Verdict::Within, Verdict::Lower],
        "faster by a whole millisecond"
    );
    let step = |name: &str, (cycle, update): (u64, u64)| Numbers {
        step: name.into(),
        cycles: 1,
        cycle,
        update,
        what: String::new(),
        took: Duration::ZERO,
    };
    let check = |name: &str, numbers: (u64, u64)| checked("perf-tree", 1, &[step(name, numbers)]);
    assert!(
        check("tree_expand", (expand.gate, 9_000)).is_ok(),
        "at its gate, over the budget of a cycle and of an `update`"
    );
    assert!(
        check("tree_expand", (expand.gate + 1, 100)).is_err(),
        "over its gate"
    );
    assert!(
        check("tree_rows", (rows.gate + 1, 100)).is_err(),
        "over the gate of tree_rows"
    );
    assert!(
        check("tree_expand", (expand.reference - 1_000, 100)).is_ok(),
        "faster: lower the reference"
    );
    assert!(check("no_such_step", (100, 100)).is_err(), "no reference");
    assert!(
        check(START, (50_000, 100)).is_ok(),
        "the step start has no gate"
    );
}

// AGENTS.md, Boyscout review (part III): each step keeps its best of up to three runs: the least
// longest cycle and the least longest `update` of each step, from any run; a step of a later run
// only comes in.
#[test]
fn each_step_keeps_its_best_of_the_runs() {
    let step = |name: &str, cycle: u64, update: u64| Numbers {
        step: name.into(),
        cycles: 1,
        cycle,
        update,
        what: format!("{name} {cycle}"),
        took: Duration::ZERO,
    };
    let mut best = Vec::new();
    kept(
        &mut best,
        vec![step("open", 900, 50), step("rows", 700, 80)],
    );
    kept(
        &mut best,
        vec![
            step("open", 1_000, 40),
            step("rows", 600, 90),
            step("ends", 500, 10),
        ],
    );
    let kept: Vec<(&str, u64, u64, &str)> = best
        .iter()
        .map(|n| (n.step.as_str(), n.cycle, n.update, n.what.as_str()))
        .collect();
    assert_eq!(
        kept,
        [
            ("open", 900, 40, "open 900"),
            ("rows", 600, 80, "rows 600"),
            ("ends", 500, 10, "ends 500")
        ]
    );
}

// AGENTS.md, Boyscout review (part III): `.githooks/perf-compare.sh` asks for exactly three runs
// with ZENDO_PERF_RUNS=3, so that each step keeps its best of three; a value that is not 1, 2 or 3
// asks for nothing, and the test stops at the first run within its gates.
#[test]
fn the_runs_that_perf_compare_asks_for() {
    assert_eq!(
        [
            runs_asked(Some("3")),
            runs_asked(Some("1")),
            runs_asked(None)
        ],
        [Some(3), Some(1), None]
    );
    assert_eq!(
        [
            runs_asked(Some("0")),
            runs_asked(Some("4")),
            runs_asked(Some("three"))
        ],
        [None, None, None]
    );
}

// AGENTS.md, Boyscout review (part III): a test prints the reference table of its steps for
// `.githooks/perf-compare.sh`, which tells a removed step from a step with no number.
#[test]
fn a_test_lists_the_references_of_its_steps() {
    let tree: Vec<(&str, Bound)> = listed("perf-tree");
    assert_eq!(
        tree.iter().map(|(step, _)| *step).collect::<Vec<_>>(),
        [
            "tree_open",
            "tree_scan",
            "tree_expand",
            "tree_ends",
            "tree_rows"
        ]
    );
    assert_eq!(
        Some(tree[2].1),
        bound("perf-tree", "tree_expand"),
        "the listed bound is the bound of the table"
    );
    assert!(listed("no-such-test").is_empty());
}
