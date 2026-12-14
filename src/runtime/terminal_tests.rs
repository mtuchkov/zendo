//! The loop of the program on test terminals, with a fake disk: the exit and the way out of an
//! error, as the program runs them (R2C-8). Each loop writes the frame of the mouse of the process:
//! the tests are serial with the test that reads it.
use super::{
    App, Begin, Duration, EXIT_LIMIT, Event, Executor, Input, Instant, Msg, Restore, Result, Start,
    executor_run, mpsc, run_on,
};
use crate::core::app::Cmd;
use crate::runtime::frames::Hold;
use crate::runtime::perform::Context;
use ratatui::backend::{ClearType, TestBackend, WindowSize};
use ratatui::buffer::Cell;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Position, Size};

/// A service or a disk of a test that never answers in the time of a test: it answers only after
/// twice the deadline of a loop that ends, so that a loop that waited for it ends late and fails
/// its test, and does not hang.
fn never_answers_in_the_loop() {
    std::thread::sleep(ENDS_WITHIN * 2);
}

/// A disk whose writes of documents never end in the time of a test.
fn never(command: Cmd, _: &Context) -> Vec<Msg> {
    if matches!(
        command,
        Cmd::Docs(crate::core::docs::Cmd::Writes(
            crate::core::writes::Cmd::Write { .. }
        ))
    ) {
        never_answers_in_the_loop();
    }
    Vec::new()
}

/// The executor of a test: the disk `never`, and the first commands of the start.
pub(super) fn begin_never(
    _: &App,
    start: &mut Start,
    results: mpsc::UnboundedSender<Msg>,
) -> Executor {
    let executor = Executor::start_with(never, Context::default(), results);
    executor_run(&executor, std::mem::take(&mut start.first));
    executor
}

/// An app with a write of a document that runs at the start, and the start that holds it.
fn writing() -> (App, Start) {
    let mut app = crate::core::app::new::tests::app();
    let ((), cmds) = crate::core::app::step::run(&mut app, |app, cmds| {
        crate::core::app::files::write_doc(
            app,
            cmds,
            std::path::PathBuf::from("/loop/a.md"),
            "a\n".into(),
        )
    });
    (
        app,
        Start {
            first: cmds,
            ..Start::default()
        },
    )
}

/// The quit key, read now.
pub(super) fn quit_key() -> Input {
    Input {
        event: Event::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL)),
        read: Instant::now(),
    }
}

/// The waits of the tests, shared with the other tests of the crate.
pub(super) use crate::testing::waits::{WITHIN, wait_until, wait_until_telling};
pub(super) use crate::testing::within_three_runs;

/// The longest time of a run of the loop with a write that never ends: one limit of the exit, and
/// the work of the loop.
const ONE_LIMIT: Duration = EXIT_LIMIT.saturating_add(Duration::from_millis(1500));

/// The deadline of a loop that ends: above a chain of waits of its script, so that a script that
/// failed names its wait.
pub(super) const ENDS_WITHIN: Duration = WITHIN.saturating_mul(4);

/// The music of a test of the loop opens the output that plays nothing and opens at once: the
/// core asks for it, and the start is the same on a machine with a sound server and on one with
/// none, as a runner of CI, whose output tells nothing (LOFI-3).
pub(super) fn plays_nothing(start: &mut Start) {
    start.music = crate::core::music::Output::Test;
}

/// A run of the loop of `app` with `begin` until it ends: the result and the time it took.
async fn timed<B: ratatui::backend::Backend<Error: 'static> + Send + 'static>(
    term: ratatui::Terminal<B>,
    app: &mut App,
    (keys, start): (&mut mpsc::UnboundedReceiver<Input>, &mut Start),
    begin: Begin,
) -> (Result<()>, Duration) {
    let begun = Instant::now();
    plays_nothing(start);
    let run = run_on(
        (term, std::io::sink(), Hold::EachFrame),
        app,
        keys,
        start,
        begin,
    );
    (
        tokio::time::timeout(ENDS_WITHIN, run)
            .await
            .expect("the loop ends"),
        begun.elapsed(),
    )
}

// WRITE-7, R2C-8 (S76-2, E3, Q2c): a quit of the loop with a write that never ends ends within one
// time limit, though the steps of the quit make the loop call the exit twice: a terminal of the
// model makes the quit ask the runtime for the facts of the terminals after the first wait. The
// exit names what it gave up.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_quit_of_the_loop_ends_within_one_limit() {
    within_three_runs(|| async {
        let (mut app, mut start) = writing();
        // A shell in the model, with no program: its command to start is not done.
        let ((), _start_the_shell) = crate::core::app::step::run(&mut app, |app, cmds| {
            drop(crate::core::app::events::agent_update(
                app,
                cmds,
                crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::OpenShell {
                    i: 0,
                    root: std::path::PathBuf::from("/loop"),
                }),
            ))
        });
        let (keys_tx, mut keys) = mpsc::unbounded_channel();
        keys_tx.send(quit_key()).unwrap();
        let (ended, took) = timed(
            ratatui::Terminal::new(TestBackend::new(80, 24)).unwrap(),
            &mut app,
            (&mut keys, &mut start),
            begin_never,
        )
        .await;
        assert!(ended.is_ok(), "{ended:?}");
        assert!(
            start
                .given_up
                .as_deref()
                .is_some_and(|why| why.contains("a.md")),
            "{:?}",
            start.given_up
        );
        (took < ONE_LIMIT)
            .then_some(())
            .ok_or_else(|| format!("one limit for the quit: {took:?}"))
    })
    .await;
}

/// The frames that a terminal of a test got: the time, the text, the cursor and the cells of each.
pub(super) type Flushes = std::sync::Arc<
    std::sync::Mutex<Vec<(Instant, String, Option<Position>, ratatui::buffer::Buffer)>>,
>;

/// How long a write of a terminal of a test takes.
pub(super) enum Takes {
    /// This time: a slow terminal.
    Time(Duration),
    /// This time, and each write keeps the time that it really took: a sleep of a busy machine
    /// can take longer than it asks.
    Timed(Duration, std::sync::Arc<std::sync::Mutex<Vec<Duration>>>),
    /// Until the test lets it go (`Gate`): the write tells `started` that it began, and waits for
    /// the end of the sender of `go`; after that end no write waits. A write that the test did not
    /// let go within twice `WITHIN` goes on and tells `overdue`: the loop waited for the write. The
    /// timeout of a run (`ENDS_WITHIN`) stops a loop that awaits the write; a loop that blocks on
    /// it, which no timeout of tokio stops, ends when the write goes on, and the gate tells it.
    Held {
        started: std::sync::mpsc::Sender<()>,
        go: std::sync::mpsc::Receiver<()>,
        overdue: std::sync::Arc<std::sync::atomic::AtomicBool>,
    },
}

/// What lets the writes of `Takes::Held` go.
pub(super) struct Gate {
    lets_go: std::sync::mpsc::Sender<()>,
    overdue: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Gate {
    /// The test lets each write go: true when no write went on before.
    pub(super) fn open(self) -> bool {
        drop(self.lets_go);
        !self.overdue.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// The test lets one write go; the next one waits again.
    pub(super) fn one(&self) {
        let _ = self.lets_go.send(());
    }
}

/// Writes that are held until the test opens the gate, and the signal that a write began.
pub(super) fn held() -> (Takes, std::sync::mpsc::Receiver<()>, Gate) {
    let ((started, begins), (lets_go, go)) =
        (std::sync::mpsc::channel(), std::sync::mpsc::channel());
    let overdue = std::sync::Arc::default();
    (
        Takes::Held {
            started,
            go,
            overdue: std::sync::Arc::clone(&overdue),
        },
        begins,
        Gate { lets_go, overdue },
    )
}

/// A terminal whose writes take a time, and then panic or draw; it keeps the time of each frame.
pub(super) struct Odd(
    pub(super) TestBackend,
    pub(super) Takes,
    pub(super) bool,
    pub(super) Flushes,
);

impl ratatui::backend::Backend for Odd {
    type Error = <TestBackend as ratatui::backend::Backend>::Error;

    fn draw<'a, I: Iterator<Item = (u16, u16, &'a Cell)>>(
        &mut self,
        content: I,
    ) -> Result<(), Self::Error> {
        match &self.1 {
            Takes::Time(time) => std::thread::sleep(*time),
            Takes::Timed(time, took) => {
                let start = Instant::now();
                std::thread::sleep(*time);
                took.lock().unwrap().push(start.elapsed());
            }
            Takes::Held {
                started,
                go,
                overdue,
            } => {
                let _ = started.send(());
                if go.recv_timeout(WITHIN * 2) == Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
                    overdue.store(true, std::sync::atomic::Ordering::SeqCst);
                }
            }
        }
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
        self.3
            .lock()
            .unwrap()
            .push((Instant::now(), text, cursor, self.0.buffer().clone()));
        self.0.flush()
    }
}

// WRITE-7, FRAME-1, R2C-8 (S76-10, E9, S81-12): a writer of the frames that stops ends the loop at
// once, with no key; the way out ends the executor within the limit and names the write that it
// gave up, so that the last sync of the notes waits.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_writer_that_stops_ends_the_loop_within_the_limit() {
    within_three_runs(|| async {
        let (mut app, mut start) = writing();
        // No key comes: the end of the writer wakes the loop (S81-12).
        let (_keys_tx, mut keys) = mpsc::unbounded_channel::<Input>();
        let (ended, took) = timed(
            ratatui::Terminal::new(Odd(
                TestBackend::new(80, 24),
                Takes::Time(Duration::ZERO),
                true,
                Flushes::default(),
            ))
            .unwrap(),
            &mut app,
            (&mut keys, &mut start),
            begin_never,
        )
        .await;
        assert!(ended.is_err(), "the loop ends with the failure");
        assert!(
            start
                .given_up
                .as_deref()
                .is_some_and(|why| why.contains("a.md")),
            "{:?}",
            start.given_up
        );
        (took < ONE_LIMIT)
            .then_some(())
            .ok_or_else(|| format!("the way out took {took:?}"))
    })
    .await;
}

// ASYNC-1, FRAME-6: a loop that waits with no timer still wakes for the report of a frame on its
// way to the terminal, so a test does not take it for idle. The first write waits while the start
// and a key run; then it ends, and the write of the frame of the key waits: the loop waits with no
// timer after the report of the first write, and it is settled only after the report of the last.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_frame_on_its_way_keeps_the_loop_from_settling() {
    forget_the_waits();
    let (mut app, mut start) = (two_notes(), Start::default());
    let (takes, begins, gate) = held();
    let before = Instant::now();
    scripted(
        &mut app,
        &mut start,
        begin_never,
        Odd(TestBackend::new(80, 24), takes, false, Flushes::default()),
        move |keys, flushes| {
            begins
                .recv_timeout(WITHIN)
                .expect("the write of the first frame begins");
            wait_until(
                "the loop waits with no timer while the first write waits",
                || waits_with_no_timer(before),
            );
            // The frame of the key waits in the slot of the writer, behind the first write.
            let sent = Instant::now();
            let _ = keys.send(key_of(KeyCode::Char('j'), KeyModifiers::NONE));
            wait_until("the loop waits with no timer after the key", || {
                waits_with_no_timer(sent)
            });
            gate.one();
            begins
                .recv_timeout(WITHIN)
                .expect("the write of the frame of the key begins");
            let first = flushes
                .lock()
                .unwrap()
                .first()
                .map(|(at, ..)| *at)
                .expect("the first write ended");
            wait_until(
                "the loop waits with no timer after the report of the first write",
                || waits_with_no_timer(first),
            );
            assert!(
                !waits_settled(first),
                "the frame of the key is on its way to the terminal"
            );
            assert!(gate.open(), "no write went on before the test let it");
            wait_until(
                "the loop settles after the report of the last frame",
                || waits_settled(first),
            );
        },
    )
    .await;
}

// FRAME-1 (S81-12): the end of the writer of the frames wakes the loop, which has nothing else
// to do then: no key, no timer, no write. The write of the first frame breaks the terminal when
// the loop waits with no timer.
#[tokio::test]
#[serial_test::serial(shown)]
async fn the_end_of_the_writer_wakes_the_loop() {
    forget_the_waits();
    let mut app = crate::core::app::new::tests::app();
    let mut start = Start::default();
    let (_keys_tx, mut keys) = mpsc::unbounded_channel::<Input>();
    let (takes, _begins, gate) = held();
    let before = Instant::now();
    let breaks = std::thread::spawn(move || {
        wait_until("the loop waits with no timer", || {
            waits_with_no_timer(before)
        });
        let _ = gate.open();
    });
    plays_nothing(&mut start);
    let run = run_on(
        (
            ratatui::Terminal::new(Odd(
                TestBackend::new(80, 24),
                takes,
                true,
                Flushes::default(),
            ))
            .unwrap(),
            std::io::sink(),
            Hold::EachFrame,
        ),
        &mut app,
        &mut keys,
        &mut start,
        begin_never,
    );
    let ended = tokio::time::timeout(ENDS_WITHIN, run)
        .await
        .expect("the loop ends when its writer ends");
    assert!(ended.is_err(), "the loop ends with the failure");
    tokio::task::spawn_blocking(move || breaks.join())
        .await
        .unwrap()
        .expect("the loop waited with no timer");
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
// slow write that still runs is a record, and the quit does not wait for the terminal: it ends
// within 2 s. The write of the first frame holds until the loop ended, and the quit comes while it
// runs.
#[tokio::test]
#[serial_test::serial(shown)]
async fn the_last_slow_write_is_in_the_telemetry() {
    within_three_runs(|| async {
        let _ = std::fs::remove_dir_all(stats());
        let mut app = crate::core::app::new::tests::app();
        let mut start = Start::default();
        let (keys_tx, mut keys) = mpsc::unbounded_channel();
        let (takes, begins, gate) = held();
        let quits = std::thread::spawn(move || {
            begins
                .recv_timeout(WITHIN)
                .expect("the write of the first frame begins");
            keys_tx.send(quit_key()).unwrap();
            keys_tx
        });
        let (ended, took) = timed(
            ratatui::Terminal::new(Odd(
                TestBackend::new(80, 24),
                takes,
                false,
                Flushes::default(),
            ))
            .unwrap(),
            &mut app,
            (&mut keys, &mut start),
            begin_stats,
        )
        .await;
        drop(
            tokio::task::spawn_blocking(move || quits.join())
                .await
                .unwrap()
                .expect("the quit went"),
        );
        assert!(gate.open(), "the quit does not wait for the terminal");
        assert!(ended.is_ok(), "{ended:?}");
        let records: Vec<serde_json::Value> = crate::telemetry::read(&stats())
            .into_iter()
            .filter(|line| line["kind"] == "slow_frame_write")
            .collect();
        let _ = std::fs::remove_dir_all(stats());
        assert!(
            records.iter().any(|record| record["ended"] == false),
            "{records:?}"
        );
        (took < Duration::from_secs(2))
            .then_some(())
            .ok_or_else(|| format!("the quit took {took:?}"))
    })
    .await;
}

/// A key with `modifiers`, read now.
pub(super) fn key_of(code: KeyCode, modifiers: KeyModifiers) -> Input {
    Input {
        event: Event::Key(KeyEvent::new(code, modifiers)),
        read: Instant::now(),
    }
}

// FRAME-1: a terminal that blocks its write does not stop the loop: three keys come to `update`,
// and the model has their changes, while the write of the first frame still blocks; the quit ends
// the loop within 3 s. The write holds until the loop ended.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_blocked_terminal_does_not_stop_the_loop() {
    within_three_runs(|| async {
        let mut app = crate::core::app::new::tests::app();
        let tree = app.state.tree;
        let mut start = Start::default();
        let (keys_tx, mut keys) = mpsc::unbounded_channel();
        (0..3).for_each(|_| {
            keys_tx
                .send(key_of(KeyCode::Char('b'), KeyModifiers::ALT))
                .unwrap()
        });
        keys_tx.send(quit_key()).unwrap();
        let (takes, _begins, gate) = held();
        let (ended, took) = timed(
            ratatui::Terminal::new(Odd(
                TestBackend::new(80, 24),
                takes,
                false,
                Flushes::default(),
            ))
            .unwrap(),
            &mut app,
            (&mut keys, &mut start),
            begin_never,
        )
        .await;
        assert!(gate.open(), "the loop does not wait for the terminal");
        assert!(ended.is_ok(), "{ended:?}");
        assert_eq!(
            app.state.tree, !tree,
            "three toggles of the tree came to the model"
        );
        (took < Duration::from_secs(3))
            .then_some(())
            .ok_or_else(|| format!("the write still blocks: {took:?}"))
    })
    .await;
}

/// The executor of a test with the telemetry on, in `stats()`, and a budget of zero: each cycle and
/// each `update` gets a record with its time.
fn begin_measured(app: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let executor = begin_stats(app, start, results);
    executor.set_budget(crate::runtime::budget::Budget::each_cycle());
    executor
}

/// The time of the first frame that `flushes` got at or after `since` and that `shows`, within
/// `WITHIN`; the failure names `what`.
pub(super) fn frame_after(
    flushes: &Flushes,
    since: Instant,
    what: &str,
    shows: impl Fn(&String, &Option<Position>) -> bool,
) -> Instant {
    let found = || {
        flushes
            .lock()
            .unwrap()
            .iter()
            .find(|(at, text, cursor, _)| *at >= since && shows(text, cursor))
            .map(|(at, ..)| *at)
    };
    wait_until(what, || found().is_some());
    found().unwrap_or(since)
}

/// The row of a cursor.
fn row(cursor: &Option<Position>) -> Option<u16> {
    cursor.map(|at| at.y)
}

/// Sends `input`, and waits for the first frame after it that shows `want`, or, for no `want`,
/// the cursor one row lower than the frame before it (S81-32): the time from the key to it.
fn shown_after(
    keys: &mpsc::UnboundedSender<Input>,
    flushes: &Flushes,
    (input, want): (Input, Option<&str>),
) -> Duration {
    let sent = Instant::now();
    let before = flushes
        .lock()
        .unwrap()
        .last()
        .and_then(|(_, _, cursor, _)| row(cursor));
    let _ = keys.send(input);
    let shows = |text: &String, cursor: &Option<Position>| {
        want.map_or_else(
            || before.is_some() && row(cursor) == before.map(|y| y + 1),
            |want| text.contains(want),
        )
    };
    frame_after(
        flushes,
        sent,
        &format!("a frame that shows {want:?} after its key"),
        shows,
    )
    .duration_since(sent)
}

/// The last wait of a loop of this process: when it began, its first timer, and whether a frame
/// was on its way to the terminal then. One static for the process is right because each test of
/// the loop is in `serial(shown)`: one loop runs at a time, and a test forgets the waits of the
/// loop before it.
static WAIT: std::sync::Mutex<Option<(Instant, Option<Instant>, bool)>> =
    std::sync::Mutex::new(None);

/// The waits of the loops of this process so far, under the same rule as `WAIT`, but the waits
/// after a wake for the work of the services at its time (the log, the digest of the minute that
/// ended): the end of a minute brings one.
static WAITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The number of steps in the record of the scenarios when the last wait began.
static WAIT_RECORDED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The time of the last wake for the work of the services at its time, as the last wait knew it.
static KEPT: std::sync::Mutex<Option<tokio::time::Instant>> = std::sync::Mutex::new(None);

/// The loop of the program waits for news with these timers, did the work of the services at its
/// time last at `kept`, and has a frame `on_way` to the terminal, whose report wakes it: a test
/// sees that an idle loop does not wake (ASYNC-1).
pub(super) fn waits(
    timers: [Option<tokio::time::Instant>; 4],
    kept: tokio::time::Instant,
    on_way: bool,
) {
    let first = timers
        .into_iter()
        .flatten()
        .min()
        .map(tokio::time::Instant::into_std);
    *WAIT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some((Instant::now(), first, on_way));
    WAIT_RECORDED.store(
        super::scenario::steps(),
        std::sync::atomic::Ordering::SeqCst,
    );
    let after_work = KEPT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .replace(kept)
        .is_some_and(|last| last != kept);
    if !after_work {
        WAITS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// The number of steps in the record of the scenarios when the last wait began.
pub(super) fn waited_at_step() -> usize {
    WAIT_RECORDED.load(std::sync::atomic::Ordering::SeqCst)
}

/// The waits of the loop so far.
pub(super) fn waits_so_far() -> u64 {
    WAITS.load(std::sync::atomic::Ordering::SeqCst)
}

/// The waits of a loop of an earlier test are not the waits of this one.
pub(super) fn forget_the_waits() {
    *WAIT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    *KEPT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

/// The last wait of the loop began after `after`, and its first timer comes when `comes` holds
/// for its begin and its time.
fn waits_so(after: Instant, comes: impl Fn(Instant, Instant) -> bool) -> bool {
    waits_so_with(after, false, comes)
}

/// As `waits_so`; with `settled`, also no frame was on its way to the terminal when the wait
/// began. One read of the wait, so that its parts are of one wait.
fn waits_so_with(after: Instant, settled: bool, comes: impl Fn(Instant, Instant) -> bool) -> bool {
    WAIT.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .is_some_and(|(began, first, on_way)| {
            began > after && (!settled || !on_way) && first.is_none_or(|at| comes(began, at))
        })
}

/// The last wait of the loop began after `after`, and it has no timer before the end of the
/// minute of the frame writes, whose digest goes to the log then (FRAME-9): with no news, the loop
/// does not wake. A timer within two seconds of the end of the minute is not taken for it.
pub(super) fn waits_with_no_timer(after: Instant) -> bool {
    no_timer_before_the_minute(after, false)
}

/// As `waits_with_no_timer`, and no frame was on its way to the terminal: no report of a write
/// wakes the loop either. The loop is idle.
pub(super) fn waits_settled(after: Instant) -> bool {
    no_timer_before_the_minute(after, true)
}

fn no_timer_before_the_minute(after: Instant, settled: bool) -> bool {
    let into =
        u64::try_from(chrono::Utc::now().timestamp_millis().rem_euclid(60_000)).unwrap_or_default();
    let to_end = Duration::from_millis(60_000 - into);
    waits_so_with(after, settled, |_, at| {
        to_end > Duration::from_secs(2) && at + Duration::from_secs(1) >= Instant::now() + to_end
    })
}

/// What a write of the digest may take beyond the longest write of the terminal, in microseconds:
/// the cells and the cursor of the frame, and no second write.
const WRITE_SLACK: f64 = 25_000.0;

// BUDGET-2, FRAME-5, FRAME-9: with a terminal that takes 50 ms for each write, the time of a cycle
// is the time of the core to the filled buffer, not the write; the 50 ms of each write are in
// their own measurement, the digest of the writes. The quit comes after the frame of the key, so
// the key has a cycle of its own.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_slow_terminal_is_not_in_the_budget() {
    // The loop runs on this thread: its cycles leave out the waits for a CPU of a loaded machine.
    crate::runtime::budget::without_stalls();
    within_three_runs(|| async {
        let _ = std::fs::remove_dir_all(stats());
        let (mut app, mut start) = (two_notes(), Start::default());
        let (flushes, took) = (Flushes::default(), std::sync::Arc::default());
        let terminal = Odd(TestBackend::new(80, 24), Takes::Timed(Duration::from_millis(50), std::sync::Arc::clone(&took)), false, flushes.clone());
        let began = Instant::now();
        scripted(&mut app, &mut start, begin_measured, terminal, move |keys, flushes| {
            frame_after(flushes, began, "a frame with the cursor", |_, cursor| cursor.is_some());
            shown_after(keys, flushes, (key_of(KeyCode::Char('j'), KeyModifiers::NONE), None));
        })
        .await;
        let records = crate::telemetry::read(&stats());
        let _ = std::fs::remove_dir_all(stats());
        let of = |kind: &str| records.iter().filter(|record| record["kind"] == kind).collect::<Vec<_>>();
        let cycles: Vec<u64> = of("slow_cycle").iter().filter_map(|record| record["micros"].as_u64()).collect();
        assert!(!cycles.is_empty(), "each cycle is a record");
        assert!(of("slow_cycle").iter().any(|record| record["messages"]["Key"]["count"] == 1), "the cycle of the key has its `update`");
        // S81-16: the view is timed, and a cycle holds its view and its `update` calls.
        for record in of("slow_cycle") {
            let view = record["view_micros"].as_u64().unwrap_or_default();
            let updates: u64 = record["messages"].as_object().map(|messages| messages.values().filter_map(|calls| calls["micros"].as_u64()).sum()).unwrap_or_default();
            assert!(view > 0 && record["micros"].as_u64() >= Some(view + updates), "{record}");
        }
        assert!(!of("slow_update").is_empty(), "each `update` is a record with a budget of zero");
        // Each write in the digest is a write of the terminal, and its centroids hold each write once.
        let digests = of("frame_writes");
        let centroids: Vec<(f64, u64)> = digests.iter().flat_map(|record| record["centroids"].as_array().cloned().unwrap_or_default()).filter_map(|centroid| Some((centroid[0].as_f64()?, centroid[1].as_u64()?))).collect();
        let counted: u64 = digests.iter().filter_map(|record| record["count"].as_u64()).sum();
        let terminal = flushes.lock().unwrap().len() as u64;
        assert!((1..=terminal).contains(&counted), "{counted} writes in the digests, {terminal} on the terminal: {digests:?}");
        assert_eq!(centroids.iter().map(|(_, count)| count).sum::<u64>(), counted, "the centroids hold each write: {digests:?}");
        let means: Vec<f64> = centroids.iter().map(|(mean, _)| *mean).collect();
        assert!(!means.is_empty() && means.iter().all(|mean| *mean >= 50_000.0), "the writes are in their own measurement: {digests:?}");
        // A write of the digest is one write of the terminal: at most the longest one that the
        // terminal took, which a busy machine makes longer than 50 ms, and a little more.
        let longest = took.lock().unwrap().iter().max().map_or(0.0, |write| write.as_micros() as f64);
        let fast = cycles.iter().all(|micros| *micros < 50_000) && means.iter().all(|mean| *mean <= longest + WRITE_SLACK);
        fast.then_some(()).ok_or_else(|| format!("no cycle has the write: {cycles:?}; the writes take their time: {means:?}, the longest write of the terminal {longest} µs"))
    })
    .await;
}

/// Services and a disk that never answer in the time of a test: the agent, git, the board and
/// the files, as the commands of the executor reach them.
fn slow(_: Cmd, _: &Context) -> Vec<Msg> {
    never_answers_in_the_loop();
    Vec::new()
}

/// The executor of a test whose services are `slow`, with a budget of zero: each cycle gets a
/// record with its time.
fn begin_slow(_: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let executor = Executor::start_with(slow, Context::default(), results);
    // The look at the disk and the walk of the find panel never answer either (S81-31).
    let look = |_: &crate::docs::disk::Look| {
        never_answers_in_the_loop();
        crate::docs::disk::Seen::default()
    };
    let walk = |_: &[std::path::PathBuf]| {
        never_answers_in_the_loop();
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
    let (a, b) = (
        std::path::PathBuf::from("/loop/docs/notes/2026-11-20-a.md"),
        std::path::PathBuf::from("/loop/docs/notes/2026-11-21-b.md"),
    );
    let note = |path: &std::path::Path, body: &str| {
        crate::docs::notes::Note::of(path, body.to_string(), chrono::Local::now())
    };
    let ((), cmds) = crate::core::app::step::run(&mut app, crate::core::app::files::reload);
    let ticket = cmds
        .iter()
        .find_map(|cmd| {
            if let Cmd::Docs(crate::core::docs::Cmd::Library(
                crate::core::library::Cmd::LoadNotes { ticket, .. },
            )) = cmd
            {
                Some(*ticket)
            } else {
                None
            }
        })
        .expect("a load");
    let ((), _) = crate::core::app::step::run(&mut app, |app, cmds| {
        crate::core::app::files::notes_loaded(
            app,
            cmds,
            ticket,
            vec![
                note(&b, "# B\n\nbeta\n"),
                note(&a, "# A\n\none\ntwo\nthree\n"),
            ],
            &[],
            Vec::new(),
        )
    });
    let ((), _) = crate::core::app::step::run(&mut app, |app, cmds| {
        crate::core::app::files::open_file(app, cmds, a)
    });
    // The question of the music at the first start was answered.
    let ((), _) = crate::core::app::step::run(&mut app, |app, cmds| {
        crate::core::app::music::music_msg(app, cmds, crate::core::music::Msg::Answer(false))
    });
    // b was open before: the find panel offers it first.
    app.cfg.root = std::path::PathBuf::from("/loop");
    app.cfg.notes_dir = std::path::PathBuf::from("/loop/docs/notes");
    app.state.recent = vec![crate::setup::state::Opened {
        path: "docs/notes/2026-11-21-b.md".into(),
        at: chrono::Local::now(),
    }];
    app
}

// BUDGET-1, FRAME-1: with services that never answer in the time of the test, keys that start a
// search, move the cursor and open a file each change the screen: the frame after each key comes
// at once, built within the budget, and no key waits for a service. Each key goes when the frame
// of the key before it came.
#[tokio::test]
#[serial_test::serial(shown)]
async fn keys_change_the_screen_while_services_are_slow() {
    // The loop runs on this thread: its cycles leave out the waits for a CPU of a loaded machine.
    crate::runtime::budget::without_stalls();
    within_three_runs(|| async {
        let _ = std::fs::remove_dir_all(stats());
        let (mut app, mut start) = (two_notes(), Start::default());
        let key = |code| key_of(code, KeyModifiers::NONE);
        // Each key, and what the frame after it shows: a text, or the cursor one row lower (S81-32).
        let steps = [
            (key(KeyCode::Char('/')), Some("FIND")),
            (key(KeyCode::Char('b')), Some("/ b")),
            (key(KeyCode::Esc), Some("READ")),
            (key(KeyCode::Char('j')), None),
            (key(KeyCode::Char('/')), Some("FIND")),
            (
                key_of(KeyCode::BackTab, KeyModifiers::SHIFT),
                Some("2026-11-21-b.md"),
            ),
            (key(KeyCode::Enter), Some("READ")),
        ];
        let waits = scripted(
            &mut app,
            &mut start,
            begin_slow,
            plain(),
            move |keys, flushes| {
                let began = Instant::now();
                let waits: Vec<Duration> = steps
                    .into_iter()
                    .map(|step| shown_after(keys, flushes, step))
                    .collect();
                // The file opens while its service never answers.
                frame_after(flushes, began, "the file b opens", |text, _| {
                    text.contains("/loop/docs/notes/2026-11-21-b.md")
                });
                waits
            },
        )
        .await;
        // The cycles of the keys, from the first message to the filled buffer, with the work of the
        // loop; a build with debug checks is slower than the budget allows the program (S81-34).
        let budget = crate::runtime::budget::BUDGET * if cfg!(debug_assertions) { 3 } else { 1 };
        let cycles: Vec<u64> = crate::telemetry::read(&stats())
            .iter()
            .filter(|record| {
                record["kind"] == "slow_cycle"
                    && record["messages"]["Key"]["count"].as_u64() > Some(0)
            })
            .filter_map(|record| record["micros"].as_u64())
            .collect();
        let _ = std::fs::remove_dir_all(stats());
        assert!(cycles.len() >= 7, "a cycle for each key: {cycles:?}");
        // A frame that was on its way when the key came can come first; the frame of the key comes
        // within 250 ms on a loaded machine (S81-30).
        let fast = waits.iter().all(|wait| *wait < Duration::from_millis(250))
            && cycles
                .iter()
                .all(|micros| u128::from(*micros) <= budget.as_micros());
        fast.then_some(()).ok_or_else(|| {
            format!("the frames of the keys came after {waits:?}; the cycles took {cycles:?}")
        })
    })
    .await;
}

/// The data folder of the telemetry of `begin_idle`, of the test of this thread, as `stats`.
fn idle_stats() -> std::path::PathBuf {
    crate::runtime::test_folder::temp("zendo-loop-idle")
}

/// The time between two writes of the log of `begin_idle` and `begin_hanging_log`.
const LOG_EVERY: Duration = Duration::from_millis(300);

/// The executor of a test with the telemetry on, in `idle_stats()`, which writes `LOG_EVERY`
/// after a record; each cycle is a record (a budget of zero).
fn begin_idle(app: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let executor = begin_never(app, start, results);
    executor.set_telemetry(crate::telemetry::Telemetry::start(&idle_stats(), 11).every(LOG_EVERY));
    executor.set_budget(crate::runtime::budget::Budget::each_cycle());
    executor
}

/// A terminal of a test whose writes take no time and do not break.
fn plain() -> Odd {
    Odd(
        TestBackend::new(80, 24),
        Takes::Time(Duration::ZERO),
        false,
        Flushes::default(),
    )
}

/// The loop of `app` with `begin` on `terminal`, until `script` ends and sends the quit, also
/// after a script that failed; what `script` saw. The script gets the keys and the frames of the
/// terminal.
async fn scripted<T: Send + 'static>(
    app: &mut App,
    start: &mut Start,
    begin: Begin,
    terminal: Odd,
    script: impl FnOnce(&mpsc::UnboundedSender<Input>, &Flushes) -> T + Send + 'static,
) -> T {
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    let flushes = std::sync::Arc::clone(&terminal.3);
    let seen = std::thread::spawn(move || {
        let seen =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| script(&keys_tx, &flushes)));
        let _ = keys_tx.send(quit_key());
        seen
    });
    plays_nothing(start);
    let run = run_on(
        (
            ratatui::Terminal::new(terminal).unwrap(),
            std::io::sink(),
            Hold::EachFrame,
        ),
        app,
        &mut keys,
        start,
        begin,
    );
    let ended = tokio::time::timeout(ENDS_WITHIN, run)
        .await
        .expect("the loop ends");
    let seen = tokio::task::spawn_blocking(move || seen.join())
        .await
        .unwrap()
        .expect("the script thread");
    let seen = seen.unwrap_or_else(|panic| std::panic::resume_unwind(panic));
    assert!(ended.is_ok(), "{ended:?}");
    seen
}

// TELEM-8, ASYNC-1 (8.5): the records of the log go to its writer at their time also while no
// key and no message comes: the loop wakes for the log. The record is the cycle of a key.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_telemetry_write_comes_while_idle() {
    // The folder of this test: the script reads it on a thread of its own.
    let dir = idle_stats();
    let _ = std::fs::remove_dir_all(&dir);
    let (mut app, mut start) = (two_notes(), Start::default());
    let read = dir.clone();
    scripted(&mut app, &mut start, begin_idle, plain(), move |keys, _| {
        let _ = keys.send(key_of(KeyCode::Char('j'), KeyModifiers::NONE));
        let wrote = || {
            crate::telemetry::read(&read)
                .iter()
                .any(|line| line["kind"] == "slow_cycle" && line["messages"]["Key"]["count"] == 1)
        };
        wait_until(
            "the record of the key goes to the log before the quit",
            wrote,
        );
    })
    .await;
    let _ = std::fs::remove_dir_all(idle_stats());
}

// NOTESREP-17, ASYNC-1 (8.5): what the notes sync wants the user to know comes to the core while
// no key comes: the status bar shows it.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_sync_label_comes_while_idle() {
    let repo = crate::runtime::test_folder::temp("zendo-loop-sync");
    let _ = std::fs::remove_dir_all(&repo);
    let dir = repo.join("a");
    std::fs::create_dir_all(&dir).unwrap();
    let git = |args: &[&str]| {
        assert!(
            std::process::Command::new("git")
                .args(args)
                .current_dir(&repo)
                .output()
                .unwrap()
                .status
                .success()
        )
    };
    git(&["init", "-q"]);
    let worker = crate::setup::sync::Worker::new(repo.clone(), dir, "a", repo.join("sync.lock"));
    let mut start = Start {
        syncer: Some(crate::setup::sync::Syncer::start(
            worker,
            Duration::from_millis(200),
        )),
        ..Start::default()
    };
    let (mut app, began) = (two_notes(), Instant::now());
    scripted(
        &mut app,
        &mut start,
        begin_never,
        plain(),
        move |_, flushes| {
            frame_after(
                flushes,
                began,
                "a frame with the label of the sync",
                |text, _| text.contains("local only"),
            );
        },
    )
    .await;
    assert_eq!(
        crate::core::app::info::sync_label(&app).as_deref(),
        Some("notes: no remote, local only")
    );
    drop(start.syncer.take().map(crate::setup::sync::Syncer::finish));
    let _ = std::fs::remove_dir_all(&repo);
}

/// The write of the log of `begin_hanging_log`: it tells the test that it began, and hangs until
/// the test lets it go.
static LOG_HANGS: std::sync::Mutex<
    Option<(std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>)>,
> = std::sync::Mutex::new(None);

/// The executor of a test whose log writes `LOG_EVERY` after a record, and whose write hangs as
/// `LOG_HANGS` holds it; each cycle is a record.
fn begin_hanging_log(
    app: &App,
    start: &mut Start,
    results: mpsc::UnboundedSender<Msg>,
) -> Executor {
    let executor = begin_never(app, start, results);
    let (began, go) = LOG_HANGS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
        .expect("the hang of the test");
    let hangs = move |_: &std::path::Path, _: &str| {
        let _ = began.send(());
        let _ = go.recv();
        Ok(())
    };
    executor.set_telemetry(
        crate::telemetry::Telemetry::writing(&idle_stats(), 12, hangs).every(LOG_EVERY),
    );
    executor.set_budget(crate::runtime::budget::Budget::each_cycle());
    executor
}

// TELEM-8, ASYNC-1 (S81-55): while a write of the log hangs, the loop wakes for the log once each
// interval at most, not at each turn: an interval after the write began to hang, the loop waits
// longer than the least time between two wakes for its next timer. A loop that woke for the log
// at each turn would wait no longer than that.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_hanging_log_write_does_not_spin_the_loop() {
    let _ = std::fs::remove_dir_all(idle_stats());
    forget_the_waits();
    let ((began, begins), (lets_go, go)) = (std::sync::mpsc::channel(), std::sync::mpsc::channel());
    *LOG_HANGS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some((began, go));
    let (mut app, mut start) = (two_notes(), Start::default());
    scripted(
        &mut app,
        &mut start,
        begin_hanging_log,
        plain(),
        move |keys, _| {
            let _ = keys.send(key_of(KeyCode::Char('j'), KeyModifiers::NONE));
            begins
                .recv_timeout(WITHIN)
                .expect("the write of the log begins");
            let after = Instant::now() + LOG_EVERY;
            wait_until("the loop waits for the next interval of the log", || {
                waits_so(after, |began, at| at > began + super::TIMER_GAP)
            });
            drop(lets_go);
        },
    )
    .await;
    let _ = std::fs::remove_dir_all(idle_stats());
}

// The tests run in parallel (AGENTS.md, Tests): in a test of the library each loop has a terminal
// of its own to give back, the one of the thread of its test, so that a write that a test leaves
// blocked holds no writer of a later test in the same process.
#[test]
fn each_test_thread_has_a_terminal_of_its_own() {
    let mine = Restore::given();
    assert!(
        std::sync::Arc::ptr_eq(&mine, &Restore::given()),
        "one terminal for the thread"
    );
    let theirs = std::thread::spawn(Restore::given).join().unwrap();
    assert!(
        !std::sync::Arc::ptr_eq(&mine, &theirs),
        "another thread has another one"
    );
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
        assert!(
            back,
            "the terminal of the writer went back before the restore"
        );
        assert!(
            locked,
            "the restore runs with the lock of the terminal of the writer"
        );
        assert!(
            !writer.is_held(),
            "the way back lets the lock go after the restore"
        );
        assert!(
            writer.hold().is_none(),
            "the writer gets the terminal no more"
        );
    })
    .join()
    .unwrap();
}
