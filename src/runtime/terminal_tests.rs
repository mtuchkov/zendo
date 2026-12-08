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
fn quit_key() -> Input {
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

/// A terminal whose writes take a time, and then panic or draw.
struct Odd(TestBackend, Duration, bool);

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
    let run = run_on((ratatui::Terminal::new(Odd(TestBackend::new(80, 24), Duration::ZERO, true)).unwrap(), std::io::sink(), Hold::EachFrame), &mut app, &mut keys, &mut start, begin_never);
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
    let run = run_on((ratatui::Terminal::new(Odd(TestBackend::new(80, 24), Duration::from_millis(500), true)).unwrap(), std::io::sink(), Hold::EachFrame), &mut app, &mut keys, &mut start, begin_never);
    let ended = tokio::time::timeout(Duration::from_secs(3), run).await.expect("the loop ends when its writer ends");
    assert!(ended.is_err(), "the loop ends with the failure");
}

/// The data folder of the telemetry of `begin_stats`, one for each process of a test; the tests
/// that use it are serial.
static STATS: std::sync::LazyLock<std::path::PathBuf> = std::sync::LazyLock::new(|| crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-loop-stats-{}", crate::runtime::test_folder::tag()))));

/// The executor of a test with the telemetry on, in `STATS`.
fn begin_stats(app: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let executor = begin_never(app, start, results);
    executor.set_telemetry(crate::telemetry::Telemetry::start(&STATS, 7));
    executor
}

// FRAME-8, WRITE-7 (S81-6): the quit ends the writer of the frames before the telemetry ends: a
// slow write that still runs is a record, and the quit does not wait for the terminal.
#[tokio::test]
#[serial_test::serial(shown)]
async fn the_last_slow_write_is_in_the_telemetry() {
    let _ = std::fs::remove_dir_all(&*STATS);
    let mut app = crate::core::app::new::tests::app();
    let mut start = Start::default();
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    keys_tx.send(quit_key()).unwrap();
    let begun = Instant::now();
    let run = run_on((ratatui::Terminal::new(Odd(TestBackend::new(80, 24), Duration::from_secs(3), false)).unwrap(), std::io::sink(), Hold::EachFrame), &mut app, &mut keys, &mut start, begin_stats);
    let ended = tokio::time::timeout(Duration::from_secs(10), run).await.expect("the loop ends");
    assert!(ended.is_ok(), "{ended:?}");
    assert!(begun.elapsed() < Duration::from_secs(2), "the quit does not wait for the terminal: {:?}", begun.elapsed());
    let records: Vec<serde_json::Value> = crate::telemetry::read(&STATS).into_iter().filter(|line| line["kind"] == "slow_frame_write").collect();
    assert!(records.iter().any(|record| record["ended"] == false), "{records:?}");
    let _ = std::fs::remove_dir_all(&*STATS);
}

/// A key with `modifiers`, read now.
fn key_of(code: KeyCode, modifiers: KeyModifiers) -> Input {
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
    let run = run_on((ratatui::Terminal::new(Odd(TestBackend::new(80, 24), Duration::from_secs(10), false)).unwrap(), std::io::sink(), Hold::EachFrame), &mut app, &mut keys, &mut start, begin_never);
    let ended = tokio::time::timeout(Duration::from_secs(5), run).await.expect("the loop does not wait for the terminal");
    assert!(ended.is_ok(), "{ended:?}");
    assert!(begun.elapsed() < Duration::from_secs(3), "the write still blocks: {:?}", begun.elapsed());
    assert_eq!(app.state.tree, !tree, "three toggles of the tree came to the model");
}

/// The executor of a test with the telemetry on, in `STATS`, and a budget of zero: each cycle and
/// each `update` gets a record with its time.
fn begin_measured(app: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let executor = begin_stats(app, start, results);
    executor.set_budget(crate::runtime::budget::Budget::with_limit(Duration::ZERO));
    executor
}

// BUDGET-2, FRAME-5, FRAME-9: with a terminal that takes 50 ms for each write, the time of a cycle
// is the time of the core to the filled buffer, not the write; the 50 ms of each write are in
// their own measurement, the digest of the writes.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_slow_terminal_is_not_in_the_budget() {
    let _ = std::fs::remove_dir_all(&*STATS);
    let mut app = crate::core::app::new::tests::app();
    let mut start = Start::default();
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    std::thread::spawn(move || {
        let _ = keys_tx.send(key_of(KeyCode::Down, KeyModifiers::NONE));
        std::thread::sleep(Duration::from_millis(300));
        let _ = keys_tx.send(quit_key());
        std::thread::sleep(Duration::from_secs(5));
    });
    let run = run_on((ratatui::Terminal::new(Odd(TestBackend::new(80, 24), Duration::from_millis(50), false)).unwrap(), std::io::sink(), Hold::EachFrame), &mut app, &mut keys, &mut start, begin_measured);
    let ended = tokio::time::timeout(Duration::from_secs(10), run).await.expect("the loop ends");
    assert!(ended.is_ok(), "{ended:?}");
    let records = crate::telemetry::read(&STATS);
    let of = |kind: &str| records.iter().filter(|record| record["kind"] == kind).collect::<Vec<_>>();
    let cycles: Vec<u64> = of("slow_cycle").iter().filter_map(|record| record["micros"].as_u64()).collect();
    assert!(!cycles.is_empty() && cycles.iter().all(|micros| *micros < 50_000), "no cycle has the write: {cycles:?}");
    assert!(of("slow_cycle").iter().any(|record| record["messages"]["Key"]["count"] == 1), "the cycle of the key has its `update`");
    let digests = of("frame_writes");
    let means: Vec<f64> = digests.iter().flat_map(|record| record["centroids"].as_array().cloned().unwrap_or_default()).filter_map(|centroid| centroid[0].as_f64()).collect();
    assert!(!means.is_empty() && means.iter().all(|mean| *mean >= 50_000.0), "the writes are in their own measurement: {digests:?}");
    let _ = std::fs::remove_dir_all(&*STATS);
}
