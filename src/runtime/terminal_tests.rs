//! The loop of the program on test terminals, with a fake disk: the exit and the way out of an
//! error, as the program runs them (R2C-8). Each loop writes the frame of the mouse of the process:
//! the tests are serial with the test that reads it.
use super::*;
use crate::core::app::Cmd;
use crate::runtime::frames::Hold;
use crate::runtime::perform::Context;
use ratatui::backend::{ClearType, TestBackend, WindowSize};
use ratatui::buffer::Cell;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Position, Size};

/// A disk whose writes of documents never end in the time of a test.
fn never(command: Cmd, _: &Context) -> Vec<Msg> {
    if matches!(command, Cmd::WriteNote { .. }) {
        std::thread::sleep(Duration::from_secs(30));
    }
    Vec::new()
}

/// The executor of a test: the disk `never`, and the first commands of the start.
fn begin_never(_: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let executor = Executor::start_with(never, Context::default(), results);
    executor_run(&executor, std::mem::take(&mut start.first));
    executor
}

/// An app with a write of a document that runs at the start, and the start that holds it.
fn writing() -> (App, Start) {
    let mut app = crate::core::app::new::tests::app();
    let ((), cmds) = crate::core::app::step::run(&mut app, |app, cmds| crate::core::app::files::write_doc(app, cmds, std::path::PathBuf::from("/loop/a.md"), "a\n".into()));
    (app, Start { first: cmds, ..Start::default() })
}

/// The quit key, read now.
pub(super) fn quit_key() -> Input {
    Input { event: Event::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL)), read: Instant::now() }
}

// WRITE-7, R2C-8 (S76-2, E3, Q2c): a quit of the loop with a write that never ends ends within one
// time limit, though the steps of the quit make the loop call the exit twice: a terminal of the
// model makes the quit ask the runtime for the facts of the terminals after the first wait. The
// exit names what it gave up.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_quit_of_the_loop_ends_within_one_limit() {
    let (mut app, mut start) = writing();
    // A shell in the model, with no program: its command to start is not done.
    let ((), _start_the_shell) = crate::core::app::step::run(&mut app, |app, cmds| drop(crate::core::app::events::agent_update(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::OpenShell { i: 0, root: std::path::PathBuf::from("/loop") }))));
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    keys_tx.send(quit_key()).unwrap();
    let begun = Instant::now();
    let run = run_on((ratatui::Terminal::new(TestBackend::new(80, 24)).unwrap(), std::io::sink(), Hold::EachFrame), &mut app, &mut keys, &mut start, begin_never);
    let ended = tokio::time::timeout(EXIT_LIMIT + Duration::from_secs(3), run).await.expect("the loop ends");
    assert!(ended.is_ok(), "{ended:?}");
    assert!(begun.elapsed() < EXIT_LIMIT + Duration::from_millis(1500), "one limit for the quit: {:?}", begun.elapsed());
    assert!(start.given_up.as_deref().is_some_and(|why| why.contains("a.md")), "{:?}", start.given_up);
}

/// The frames that a terminal of a test got: the time, the text, the cursor and the cells of each.
pub(super) type Flushes = std::sync::Arc<std::sync::Mutex<Vec<(Instant, String, Option<Position>, ratatui::buffer::Buffer)>>>;

/// A terminal whose writes take a time, and then panic or draw; it keeps the time of each frame.
pub(super) struct Odd(pub(super) TestBackend, pub(super) Duration, pub(super) bool, pub(super) Flushes);

impl ratatui::backend::Backend for Odd {
    type Error = <TestBackend as ratatui::backend::Backend>::Error;

    fn draw<'a, I: Iterator<Item = (u16, u16, &'a Cell)>>(&mut self, content: I) -> Result<(), Self::Error> {
        std::thread::sleep(self.1);
        assert!(!self.2, "the terminal of the test breaks");
        self.0.draw(content)
    }
    fn hide_cursor(&mut self) -> Result<(), Self::Error> {
        self.0.hide_cursor()
    }
    fn show_cursor(&mut self) -> Result<(), Self::Error> {
        self.0.show_cursor()
    }
    fn get_cursor_position(&mut self) -> Result<Position, Self::Error> {
        self.0.get_cursor_position()
    }
    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> Result<(), Self::Error> {
        self.0.set_cursor_position(position)
    }
    fn clear(&mut self) -> Result<(), Self::Error> {
        self.0.clear()
    }
    fn clear_region(&mut self, clear_type: ClearType) -> Result<(), Self::Error> {
        self.0.clear_region(clear_type)
    }
    fn size(&self) -> Result<Size, Self::Error> {
        self.0.size()
    }
    fn window_size(&mut self) -> Result<WindowSize, Self::Error> {
        self.0.window_size()
    }
    fn flush(&mut self) -> Result<(), Self::Error> {
        let text = self.0.buffer().content().iter().map(Cell::symbol).collect();
        let cursor = self.0.cursor_visible().then(|| self.0.cursor_position());
        self.3.lock().unwrap().push((Instant::now(), text, cursor, self.0.buffer().clone()));
        self.0.flush()
    }
}

// WRITE-7, FRAME-1, R2C-8 (S76-10, E9, S81-12): a writer of the frames that stops ends the loop at
// once, with no key; the way out ends the executor within the limit and names the write that it
// gave up, so that the last sync of the notes waits.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_writer_that_stops_ends_the_loop_within_the_limit() {
    let (mut app, mut start) = writing();
    // No key comes: the end of the writer wakes the loop (S81-12).
    let (_keys_tx, mut keys) = mpsc::unbounded_channel::<Input>();
    let begun = Instant::now();
    let run = run_on((ratatui::Terminal::new(Odd(TestBackend::new(80, 24), Duration::ZERO, true, Flushes::default())).unwrap(), std::io::sink(), Hold::EachFrame), &mut app, &mut keys, &mut start, begin_never);
    let ended = tokio::time::timeout(EXIT_LIMIT + Duration::from_secs(3), run).await.expect("the loop ends");
    assert!(ended.is_err(), "the loop ends with the failure");
    assert!(begun.elapsed() < EXIT_LIMIT + Duration::from_millis(1500), "{:?}", begun.elapsed());
    assert!(start.given_up.as_deref().is_some_and(|why| why.contains("a.md")), "{:?}", start.given_up);
}

// FRAME-1 (S81-12): the end of the writer of the frames wakes the loop, which has nothing else
// to do then: no key, no timer, no write.
#[tokio::test]
#[serial_test::serial(shown)]
async fn the_end_of_the_writer_wakes_the_loop() {
    let mut app = crate::core::app::new::tests::app();
    let mut start = Start::default();
    let (_keys_tx, mut keys) = mpsc::unbounded_channel::<Input>();
    let run = run_on((ratatui::Terminal::new(Odd(TestBackend::new(80, 24), Duration::from_millis(500), true, Flushes::default())).unwrap(), std::io::sink(), Hold::EachFrame), &mut app, &mut keys, &mut start, begin_never);
    let ended = tokio::time::timeout(Duration::from_secs(3), run).await.expect("the loop ends when its writer ends");
    assert!(ended.is_err(), "the loop ends with the failure");
}

/// The data folder of the telemetry of `begin_stats`, of the test of this thread: the loop runs on
/// it. A folder of each test, not of the process: the end of the thread of one test removes its
/// folder, which a later test in the same process must not use.
fn stats() -> std::path::PathBuf {
    crate::runtime::test_folder::temp("zendo-loop-stats")
}

/// The executor of a test with the telemetry on, in `stats()`.
fn begin_stats(app: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let executor = begin_never(app, start, results);
    executor.set_telemetry(crate::telemetry::Telemetry::start(&stats(), 7));
    executor
}

// FRAME-8, WRITE-7 (S81-6): the quit ends the writer of the frames before the telemetry ends: a
// slow write that still runs is a record, and the quit does not wait for the terminal.
#[tokio::test]
#[serial_test::serial(shown)]
async fn the_last_slow_write_is_in_the_telemetry() {
    let _ = std::fs::remove_dir_all(stats());
    let mut app = crate::core::app::new::tests::app();
    let mut start = Start::default();
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    keys_tx.send(quit_key()).unwrap();
    let begun = Instant::now();
    let run = run_on((ratatui::Terminal::new(Odd(TestBackend::new(80, 24), Duration::from_secs(3), false, Flushes::default())).unwrap(), std::io::sink(), Hold::EachFrame), &mut app, &mut keys, &mut start, begin_stats);
    let ended = tokio::time::timeout(Duration::from_secs(10), run).await.expect("the loop ends");
    assert!(ended.is_ok(), "{ended:?}");
    assert!(begun.elapsed() < Duration::from_secs(2), "the quit does not wait for the terminal: {:?}", begun.elapsed());
    // The writer of the log may end its last write after the limit of the exit (TELEM-9).
    let slow = |line: &serde_json::Value| line["kind"] == "slow_frame_write";
    let records: Vec<serde_json::Value> = crate::telemetry::read_when(&stats(), Duration::from_secs(30), |lines| lines.iter().any(slow)).into_iter().filter(slow).collect();
    assert!(records.iter().any(|record| record["ended"] == false), "{records:?}");
    let _ = std::fs::remove_dir_all(stats());
}

/// A key with `modifiers`, read now.
pub(super) fn key_of(code: KeyCode, modifiers: KeyModifiers) -> Input {
    Input { event: Event::Key(KeyEvent::new(code, modifiers)), read: Instant::now() }
}

// FRAME-1: a terminal that blocks its write does not stop the loop: three keys come to `update`,
// and the model has their changes, while the write of the first frame still blocks.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_blocked_terminal_does_not_stop_the_loop() {
    let mut app = crate::core::app::new::tests::app();
    let tree = app.state.tree;
    let mut start = Start::default();
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    (0..3).for_each(|_| keys_tx.send(key_of(KeyCode::Char('b'), KeyModifiers::ALT)).unwrap());
    keys_tx.send(quit_key()).unwrap();
    let begun = Instant::now();
    let run = run_on((ratatui::Terminal::new(Odd(TestBackend::new(80, 24), Duration::from_secs(10), false, Flushes::default())).unwrap(), std::io::sink(), Hold::EachFrame), &mut app, &mut keys, &mut start, begin_never);
    let ended = tokio::time::timeout(Duration::from_secs(5), run).await.expect("the loop does not wait for the terminal");
    assert!(ended.is_ok(), "{ended:?}");
    assert!(begun.elapsed() < Duration::from_secs(3), "the write still blocks: {:?}", begun.elapsed());
    assert_eq!(app.state.tree, !tree, "three toggles of the tree came to the model");
}

/// The executor of a test with the telemetry on, in `stats()`, and a budget of zero: each cycle and
/// each `update` gets a record with its time.
fn begin_measured(app: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let executor = begin_stats(app, start, results);
    executor.set_budget(crate::runtime::budget::Budget::each_cycle());
    executor
}

// BUDGET-2, FRAME-5, FRAME-9: with a terminal that takes 50 ms for each write, the time of a cycle
// is the time of the core to the filled buffer, not the write; the 50 ms of each write are in
// their own measurement, the digest of the writes. The checks hold on a loaded machine too: a
// write that waits for a CPU is longer, and the run with it.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_slow_terminal_is_not_in_the_budget() {
    let _ = std::fs::remove_dir_all(stats());
    // The loop runs on this thread: its cycles leave out the waits for a CPU of a loaded machine.
    crate::runtime::budget::without_stalls();
    let mut app = crate::core::app::new::tests::app();
    let mut start = Start::default();
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    std::thread::spawn(move || {
        let _ = keys_tx.send(key_of(KeyCode::Down, KeyModifiers::NONE));
        std::thread::sleep(Duration::from_millis(300));
        let _ = keys_tx.send(quit_key());
        std::thread::sleep(Duration::from_secs(5));
    });
    let flushes = Flushes::default();
    let begun = Instant::now();
    let run = run_on((ratatui::Terminal::new(Odd(TestBackend::new(80, 24), Duration::from_millis(50), false, flushes.clone())).unwrap(), std::io::sink(), Hold::EachFrame), &mut app, &mut keys, &mut start, begin_measured);
    let ended = tokio::time::timeout(Duration::from_secs(10), run).await.expect("the loop ends");
    assert!(ended.is_ok(), "{ended:?}");
    let ran = begun.elapsed();
    // The digest of the writes goes out last, at the exit; the writer of the log may end that write
    // after the limit of the exit.
    let records = crate::telemetry::read_when(&stats(), Duration::from_secs(30), |records| records.iter().any(|record| record["kind"] == "frame_writes"));
    let of = |kind: &str| records.iter().filter(|record| record["kind"] == kind).collect::<Vec<_>>();
    let cycles: Vec<u64> = of("slow_cycle").iter().filter_map(|record| record["micros"].as_u64()).collect();
    // The clock without stalls leaves out the wait for a CPU, not a wait for the disk: a major page
    // fault of a machine that swaps still counts. Linux tells that wait for a thread only with
    // delay accounting, which is off by default (`kernel.task_delayacct`), so the bound assumes no
    // swap stall of 50 ms or more in a cycle. A cycle of this test takes about 2 ms, and the write
    // that the bound keeps out takes 50 ms or more, so the bound still tells them apart.
    assert!(!cycles.is_empty() && cycles.iter().all(|micros| *micros < 50_000), "no cycle has the write: {cycles:?}");
    // A slow loop can take the quit in the cycle of the first key.
    assert!(of("slow_cycle").iter().any(|record| record["messages"]["Key"]["count"].as_u64() >= Some(1)), "the cycle of the key has its `update`");
    // S81-16: the view is timed, and a cycle holds its view and its `update` calls.
    for record in of("slow_cycle") {
        let view = record["view_micros"].as_u64().unwrap_or_default();
        let updates: u64 = record["messages"].as_object().map(|messages| messages.values().filter_map(|calls| calls["micros"].as_u64()).sum()).unwrap_or_default();
        assert!(view > 0 && record["micros"].as_u64() >= Some(view + updates), "{record}");
    }
    assert!(!of("slow_update").is_empty(), "each `update` is a record with a budget of zero");
    // Each write in the digest is a write of the terminal, and its centroids hold each write once,
    // with its 50 ms. That the time of a write is the write itself, and not more, is
    // `frames::tests::the_time_of_a_write_is_the_write_itself`: here the sum of the writes only
    // gets a sanity bound, the run.
    let digests = of("frame_writes");
    let centroids: Vec<(f64, u64)> = digests.iter().flat_map(|record| record["centroids"].as_array().cloned().unwrap_or_default()).filter_map(|centroid| Some((centroid[0].as_f64()?, centroid[1].as_u64()?))).collect();
    let counted: u64 = digests.iter().filter_map(|record| record["count"].as_u64()).sum();
    let terminal = flushes.lock().unwrap().len() as u64;
    assert!((1..=terminal).contains(&counted), "{counted} writes in the digests, {terminal} on the terminal: {digests:?}");
    assert_eq!(centroids.iter().map(|(_, count)| count).sum::<u64>(), counted, "the centroids hold each write: {digests:?}");
    assert!(centroids.iter().all(|(mean, _)| *mean >= 50_000.0), "the writes are in their own measurement: {digests:?}");
    let sum: f64 = centroids.iter().map(|(mean, count)| mean * *count as f64).sum();
    assert!(sum <= ran.as_micros() as f64, "the writes took {sum} micros in a run of {ran:?}: {digests:?}");
    let _ = std::fs::remove_dir_all(stats());
}

/// Services and a disk that answer each request after 5 seconds: the agent, git, the board and
/// the files, as the commands of the executor reach them.
fn slow(_: Cmd, _: &Context) -> Vec<Msg> {
    std::thread::sleep(Duration::from_secs(5));
    Vec::new()
}

/// The executor of a test whose services are `slow`, with a budget of zero: each cycle gets a
/// record with its time.
fn begin_slow(_: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let executor = Executor::start_with(slow, Context::default(), results);
    // The look at the disk and the walk of the find panel answer after 5 seconds too (S81-31).
    let look = |_: &crate::docs::disk::Look| {
        std::thread::sleep(Duration::from_secs(5));
        crate::docs::disk::Seen::default()
    };
    let walk = |_: &[std::path::PathBuf]| {
        std::thread::sleep(Duration::from_secs(5));
        Vec::new()
    };
    executor.slow_services(look, walk);
    executor_run(&executor, std::mem::take(&mut start.first));
    executor.set_telemetry(crate::telemetry::Telemetry::start(&stats(), 9));
    executor.set_budget(crate::runtime::budget::Budget::each_cycle());
    executor
}

/// An app with the notes a and b in its library, and a open.
pub(super) fn two_notes() -> App {
    let mut app = crate::core::app::new::tests::app();
    let (a, b) = (std::path::PathBuf::from("/loop/docs/notes/2026-11-20-a.md"), std::path::PathBuf::from("/loop/docs/notes/2026-11-21-b.md"));
    let note = |path: &std::path::Path, body: &str| crate::docs::notes::Note::of(path, body.to_string(), chrono::Local::now());
    let ((), cmds) = crate::core::app::step::run(&mut app, crate::core::app::files::reload);
    let ticket = cmds.iter().find_map(|cmd| if let Cmd::LoadNotes { ticket, .. } = cmd { Some(*ticket) } else { None }).expect("a load");
    let ((), _) = crate::core::app::step::run(&mut app, |app, cmds| crate::core::app::files::notes_loaded(app, cmds, ticket, vec![note(&b, "# B\n\nbeta\n"), note(&a, "# A\n\none\ntwo\nthree\n")], &[], Vec::new()));
    let ((), _) = crate::core::app::step::run(&mut app, |app, cmds| crate::core::app::files::open_file(app, cmds, a));
    // The question of the music at the first start was answered.
    let ((), _) = crate::core::app::step::run(&mut app, |app, cmds| crate::core::app::music::music_msg(app, cmds, crate::core::music::Msg::Answer(false)));
    // b was open before: the find panel offers it first.
    app.cfg.root = std::path::PathBuf::from("/loop");
    app.cfg.notes_dir = std::path::PathBuf::from("/loop/docs/notes");
    app.state.recent = vec![crate::setup::state::Opened { path: "docs/notes/2026-11-21-b.md".into(), at: chrono::Local::now() }];
    app
}

// BUDGET-1, FRAME-1: with services that answer each request after 5 seconds, keys that start a
// search, move the cursor and open a file each change the screen: the frame after each key comes
// at once, built within the budget, and no key waits for a service.
#[tokio::test]
#[serial_test::serial(shown)]
async fn keys_change_the_screen_while_services_are_slow() {
    let _ = std::fs::remove_dir_all(stats());
    // The loop runs on this thread: its cycles leave out the waits for a CPU of a loaded machine.
    crate::runtime::budget::without_stalls();
    let mut app = two_notes();
    let mut start = Start::default();
    let flushes = Flushes::default();
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    let plain = |code| key_of(code, KeyModifiers::NONE);
    // Each key, and what the frame after it shows: a text, or the cursor one row lower (S81-32).
    let steps = [(plain(KeyCode::Char('/')), Some("FIND")), (plain(KeyCode::Char('b')), Some("/ b")), (plain(KeyCode::Esc), Some("READ")), (plain(KeyCode::Char('j')), None), (plain(KeyCode::Char('/')), Some("FIND")), (key_of(KeyCode::BackTab, KeyModifiers::SHIFT), Some("2026-11-21-b.md")), (plain(KeyCode::Enter), Some("READ"))];
    let wants: Vec<Option<&str>> = steps.iter().map(|(_, want)| *want).collect();
    let sent: std::sync::Arc<std::sync::Mutex<Vec<Instant>>> = std::sync::Arc::default();
    let stamps = std::sync::Arc::clone(&sent);
    std::thread::spawn(move || {
        for (input, _) in steps {
            std::thread::sleep(Duration::from_millis(200));
            stamps.lock().unwrap().push(Instant::now());
            let _ = keys_tx.send(input);
        }
        std::thread::sleep(Duration::from_millis(200));
        let _ = keys_tx.send(quit_key());
        std::thread::sleep(Duration::from_secs(10));
    });
    let terminal = ratatui::Terminal::new(Odd(TestBackend::new(80, 24), Duration::ZERO, false, std::sync::Arc::clone(&flushes))).unwrap();
    let run = run_on((terminal, std::io::sink(), Hold::EachFrame), &mut app, &mut keys, &mut start, begin_slow);
    let ended = tokio::time::timeout(Duration::from_secs(15), run).await.expect("the loop ends");
    assert!(ended.is_ok(), "{ended:?}");
    let flushes = flushes.lock().unwrap().clone();
    // A frame that was on its way when the key came can come first; the frame of the key comes
    // within 250 ms on a loaded machine, long before a service answers (S81-30).
    for (key, want) in sent.lock().unwrap().iter().zip(wants) {
        let row = |cursor: &Option<Position>| cursor.map(|at| at.y);
        let before = flushes.iter().rfind(|(flush, ..)| flush < key).and_then(|(_, _, cursor, _)| row(cursor));
        let shows = |text: &String, cursor: &Option<Position>| want.map_or_else(|| before.is_some() && row(cursor) == before.map(|y| y + 1), |want| text.contains(want));
        let shown = flushes.iter().find(|(flush, text, cursor, _)| flush >= key && shows(text, cursor));
        let after = shown.map(|(at, ..)| at.duration_since(*key));
        assert!(after.is_some_and(|after| after < Duration::from_millis(250)), "the frame that shows {want:?} came after {after:?}");
    }
    assert!(flushes.last().is_some_and(|(_, text, ..)| text.contains("/loop/docs/notes/2026-11-21-b.md")), "the file opens while its service answers");
    // The cycles of the keys, from the first message to the filled buffer, with the work of the
    // loop; a build with debug checks is slower than the budget allows the program (S81-34).
    let budget = crate::runtime::budget::BUDGET * if cfg!(debug_assertions) { 3 } else { 1 };
    // The writer of the log may end its last write after the limit of the exit (TELEM-9).
    let of_key = |record: &&serde_json::Value| record["kind"] == "slow_cycle" && record["messages"]["Key"]["count"].as_u64() > Some(0);
    let records = crate::telemetry::read_when(&stats(), Duration::from_secs(30), |records| records.iter().filter(of_key).count() >= 7);
    let cycles: Vec<u64> = records.iter().filter(of_key).filter_map(|record| record["micros"].as_u64()).collect();
    assert!(cycles.len() >= 7 && cycles.iter().all(|micros| u128::from(*micros) <= budget.as_micros()), "{cycles:?}");
    let _ = std::fs::remove_dir_all(stats());
}

/// The data folder of the telemetry of `begin_idle`, of the test of this thread, as `stats`.
fn idle_stats() -> std::path::PathBuf {
    crate::runtime::test_folder::temp("zendo-loop-idle")
}

/// The executor of a test with the telemetry on, in `idle_stats()`, which writes 300 ms after a
/// record; each cycle is a record (a budget of zero).
fn begin_idle(app: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let executor = begin_never(app, start, results);
    executor.set_telemetry(crate::telemetry::Telemetry::start(&idle_stats(), 11).every(Duration::from_millis(300)));
    executor.set_budget(crate::runtime::budget::Budget::each_cycle());
    executor
}

/// The loop of `app` with `begin`, until `script` ends and sends the quit; what `script` saw.
async fn idle_loop<T: Send + 'static>(app: &mut App, start: &mut Start, begin: Begin, script: impl FnOnce(&mpsc::UnboundedSender<Input>) -> T + Send + 'static) -> T {
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    let seen = std::thread::spawn(move || {
        let seen = script(&keys_tx);
        let _ = keys_tx.send(quit_key());
        seen
    });
    let terminal = ratatui::Terminal::new(Odd(TestBackend::new(80, 24), Duration::ZERO, false, Flushes::default())).unwrap();
    let run = run_on((terminal, std::io::sink(), Hold::EachFrame), app, &mut keys, start, begin);
    let ended = tokio::time::timeout(Duration::from_secs(30), run).await.expect("the loop ends");
    assert!(ended.is_ok(), "{ended:?}");
    tokio::task::spawn_blocking(move || seen.join().unwrap()).await.unwrap()
}

// ASYNC-1 (S3-2, 8.5): a loop whose model waits for no time and whose services have no news does
// not wake: after the start, no turn in 1.5 s of idle time, but the one of the end of a minute of frame writes,
// whose digest goes to the log then (FRAME-9). A wake of the end of a minute can come a little
// late, just after the first read: the minutes count from one second before it (S81-63).
#[tokio::test]
#[serial_test::serial(shown)]
async fn an_idle_loop_does_not_wake() {
    let mut app = two_notes();
    let mut start = Start::default();
    let minute = || crate::runtime::digest::minute_of(chrono::Utc::now());
    let (turns, minutes) = idle_loop(&mut app, &mut start, begin_never, move |_| {
        // The start ended: no turn for a second, within 15 s, also on a loaded machine.
        let turns = || TURNS.load(std::sync::atomic::Ordering::SeqCst);
        let until = Instant::now() + Duration::from_secs(15);
        let mut quiet = (turns(), Instant::now());
        while quiet.1.elapsed() < Duration::from_secs(1) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(50));
            if turns() != quiet.0 {
                quiet = (turns(), Instant::now());
            }
        }
        let first = crate::runtime::digest::minute_of(chrono::Utc::now() - chrono::Duration::seconds(1));
        let before = TURNS.load(std::sync::atomic::Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(1500));
        (TURNS.load(std::sync::atomic::Ordering::SeqCst) - before, minute() - first)
    })
    .await;
    assert!(turns <= u64::try_from(minutes).unwrap_or(0), "the idle loop woke {turns} times");
}

// TELEM-8, ASYNC-1 (8.5): the records of the log go to its writer at their time also while no
// key and no message comes: the loop wakes for the log. The record is the cycle of a key.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_telemetry_write_comes_while_idle() {
    // The folder of this test: the script reads it on a thread of its own.
    let dir = idle_stats();
    let _ = std::fs::remove_dir_all(&dir);
    let mut app = two_notes();
    let mut start = Start::default();
    let read = dir.clone();
    let written = idle_loop(&mut app, &mut start, begin_idle, move |keys| {
        let _ = keys.send(key_of(KeyCode::Char('j'), KeyModifiers::NONE));
        let wrote = |lines: &[serde_json::Value]| lines.iter().any(|line| line["kind"] == "slow_cycle" && line["messages"]["Key"]["count"] == 1);
        wrote(&crate::telemetry::read_when(&read, Duration::from_secs(10), wrote))
    })
    .await;
    assert!(written, "the record of the key went to the log before the quit");
    let _ = std::fs::remove_dir_all(idle_stats());
}

// NOTESREP-17, ASYNC-1 (8.5): what the notes sync wants the user to know comes to the core while
// no key comes.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_sync_label_comes_while_idle() {
    let repo = crate::runtime::test_folder::temp("zendo-loop-sync");
    let _ = std::fs::remove_dir_all(&repo);
    let dir = repo.join("a");
    std::fs::create_dir_all(&dir).unwrap();
    let git = |args: &[&str]| assert!(std::process::Command::new("git").args(args).current_dir(&repo).output().unwrap().status.success());
    git(&["init", "-q"]);
    let worker = crate::setup::sync::Worker::new(repo.clone(), dir, "a", repo.join("sync.lock"));
    let mut start = Start { syncer: Some(crate::setup::sync::Syncer::start(worker, Duration::from_millis(200))), ..Start::default() };
    let mut app = two_notes();
    idle_loop(&mut app, &mut start, begin_never, |_| std::thread::sleep(Duration::from_secs(2))).await;
    assert_eq!(crate::core::app::info::sync_label(&app).as_deref(), Some("notes: no remote, local only"));
    drop(start.syncer.take().map(crate::setup::sync::Syncer::finish));
    let _ = std::fs::remove_dir_all(&repo);
}

/// The executor of a test whose log writes 300 ms after a record, and whose each write hangs for
/// 3 s; each cycle is a record.
fn begin_hanging_log(app: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let executor = begin_never(app, start, results);
    let hangs = |_: &std::path::Path, _: &str| {
        std::thread::sleep(Duration::from_secs(3));
        Ok(())
    };
    executor.set_telemetry(crate::telemetry::Telemetry::writing(&idle_stats(), 12, hangs).every(Duration::from_millis(300)));
    executor.set_budget(crate::runtime::budget::Budget::each_cycle());
    executor
}

// TELEM-8, ASYNC-1 (S81-55): while a write of the log hangs, the loop wakes for the log once each
// interval at most, not at each turn.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_hanging_log_write_does_not_spin_the_loop() {
    let _ = std::fs::remove_dir_all(idle_stats());
    let mut app = two_notes();
    let mut start = Start::default();
    let turns = idle_loop(&mut app, &mut start, begin_hanging_log, |keys| {
        let _ = keys.send(key_of(KeyCode::Char('j'), KeyModifiers::NONE));
        std::thread::sleep(Duration::from_millis(800));
        let before = TURNS.load(std::sync::atomic::Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(1500));
        TURNS.load(std::sync::atomic::Ordering::SeqCst) - before
    })
    .await;
    assert!(turns < 20, "the loop woke {turns} times while the write hung");
    let _ = std::fs::remove_dir_all(idle_stats());
}

// The tests run in parallel (AGENTS.md, Tests): in a test of the library each loop has a terminal
// of its own to give back, the one of the thread of its test, so that a write that a test leaves
// blocked holds no writer of a later test in the same process.
#[test]
fn each_test_thread_has_a_terminal_of_its_own() {
    let mine = Restore::given();
    assert!(std::sync::Arc::ptr_eq(&mine, &Restore::given()), "one terminal for the thread");
    let theirs = std::thread::spawn(Restore::given).join().unwrap();
    assert!(!std::sync::Arc::ptr_eq(&mine, &theirs), "another thread has another one");
}

// FAIL-8 (TIS-1, TIS-11): the way back gives back the terminal that the writer of the frames
// holds, and restores the terminal with its lock, so no write of a frame goes out during the
// restore; the writer writes nothing more.
#[test]
fn the_way_back_takes_the_terminal_of_the_writer() {
    std::thread::spawn(|| {
        let writer = Restore::given();
        let (mut back, mut locked) = (false, false);
        Restore::given_back(|| (back, locked) = (writer.is_back(), writer.is_held()));
        assert!(back, "the terminal of the writer went back before the restore");
        assert!(locked, "the restore runs with the lock of the terminal of the writer");
        assert!(!writer.is_held(), "the way back lets the lock go after the restore");
        assert!(writer.hold().is_none(), "the writer gets the terminal no more");
    })
    .join()
    .unwrap();
}
