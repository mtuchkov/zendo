//! Scenario tests: the loop with services that the test controls.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Position, Size};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

use super::{Services, run_loop};
use crate::tea_demo::core::board::{self, TileId, test_board};
use crate::tea_demo::core::file::{Hash, Stored};
use crate::tea_demo::core::{self, Config, Model, Msg};
use crate::tea_demo::runtime::disk::{Disk, Taken, Written};
use crate::tea_demo::runtime::frames::Screen;
use crate::tea_demo::runtime::safe_file::{SafeFile, hash};
use crate::tea_demo::runtime::telemetry::Telemetry;
use crate::tea_demo::runtime::test_folder::{WITHIN, wait_until};
use crate::tea_demo::runtime::watch::{Tell, Watch};
use crate::tea_demo::runtime::{Event, Input, keys, test_folder};
use std::sync::mpsc::Receiver;
use tokio::time;

const BIG: Size = Size::new(200, 100);
/// A run that does not end fails the test after this; a step of the script that waits in vain
/// fails it before, with what it waited for.
const RUN_LIMIT: Duration = Duration::from_secs(2 * WITHIN.as_secs());
/// A text of the conflict dialog, and the line of a backup beside no valid version.
const DIALOG: &str = "Which version stays?";
const BLOCKED: &str = "no valid state file or backup · repair or remove state.toml~, then restart";
/// The rounded corner of a tile: the board has tiles. The top tile is drawn last, so its corner
/// shows whatever the seed; the title of one tile can be under another tile (VIEW-12).
const TILES: &str = "╭";
/// The status row of a board with its seed.
const SEEDED: &str = " · click a rectangle";

/// The frames that the loop drew.
type Frames = Arc<Mutex<Vec<Buffer>>>;

#[derive(Clone, Default)]
struct Recorder {
    frames: Frames,
    /// True from the moment the loop ended: a write that ends later is one that the exit did
    /// not wait for, also when it ends before the asserts of the test.
    ended: Arc<AtomicBool>,
}

/// What a step of the script waits for before it sends its event, so that a slow machine sends
/// no event to a screen that is not there yet.
#[derive(Debug)]
enum Wait {
    /// Nothing: the event goes into the queue of the loop after the event before it.
    Now,
    /// A frame that shows the text.
    Shows(&'static str),
    /// A frame of the size.
    Sized(Size),
    /// A frame other than the last one when the event before was sent: its answer came.
    Changed,
    /// The flag is set.
    Set(Arc<AtomicBool>),
}

impl Recorder {
    fn showed(&self, text: &str) -> bool {
        let shows = |frame: &Buffer| {
            frame
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>()
                .contains(text)
        };
        self.frames.lock().unwrap().iter().any(shows)
    }

    /// True when the screen is as `wait` asks; `before` is the last frame when the event before
    /// was sent.
    fn ready(&self, wait: &Wait, before: Option<&Buffer>) -> bool {
        match wait {
            Wait::Now => true,
            Wait::Shows(text) => self.showed(text),
            Wait::Sized(size) => drew(&self.frames, *size),
            Wait::Changed => self.frames.lock().unwrap().last() != before,
            Wait::Set(flag) => flag.load(Ordering::SeqCst),
        }
    }

    /// Waits until the screen is as `wait` asks, at most `WITHIN`: a step that waits in vain
    /// fails with what it waited for.
    async fn wait_for(&self, step: usize, wait: &Wait, before: Option<&Buffer>) {
        let end = Instant::now() + WITHIN;
        while !self.ready(wait, before) {
            assert!(
                Instant::now() < end,
                "not within {WITHIN:?}: the step {step} of the script waits for {wait:?}"
            );
            time::sleep(Duration::from_millis(10)).await;
        }
    }
}

/// True when the loop drew a frame of the size `size`.
fn drew(frames: &Frames, size: Size) -> bool {
    frames
        .lock()
        .unwrap()
        .iter()
        .any(|frame| frame.area.as_size() == size)
}

impl Screen for Recorder {
    fn show(&mut self, frame: Buffer) {
        self.frames.lock().unwrap().push(frame);
    }
}

/// A disk with no file; with `until`, each read ends only when the loop drew a frame of that size
/// while the read ran.
struct SlowDisk {
    until: Option<(Frames, Size)>,
}

impl Disk for SlowDisk {
    fn read(&self) -> io::Result<Stored> {
        if let Some((frames, size)) = &self.until {
            wait_until(
                &format!("a frame of the size {size:?} while the read runs"),
                || drew(frames, *size),
            );
        }
        Ok(Stored {
            file: None,
            backup: None,
        })
    }
    fn write(&self, text: &str, _: Option<Hash>) -> io::Result<Written> {
        Ok(Written::Done(hash(text)))
    }
    fn keep(&self, text: &str, _: Option<Hash>) -> io::Result<Written> {
        Ok(Written::Done(hash(text)))
    }
    fn take_disk(&self, _: &str, _: Option<Hash>) -> io::Result<Taken> {
        Err(io::Error::other("no file"))
    }
}

/// A disk with no file that answers each read at once.
fn quick_disk() -> Arc<SlowDisk> {
    Arc::new(SlowDisk { until: None })
}

/// A clean folder for one test: what an interrupted run left goes first.
fn folder(name: &str) -> PathBuf {
    test_folder::folder(&format!("loop-{name}"))
}

fn quit() -> Event {
    Event::Input(Input::Key(KeyEvent::new(
        KeyCode::Char('q'),
        KeyModifiers::NONE,
    )))
}

/// Sends `script`, each event when the screen is as its step waits for, as a user would.
fn play(sender: &UnboundedSender<Event>, script: Vec<(Wait, Event)>, screen: Recorder) {
    let sender = sender.clone();
    tokio::spawn(async move {
        let mut before = None;
        for (step, (wait, event)) in script.into_iter().enumerate() {
            screen.wait_for(step, &wait, before.as_ref()).await;
            before = screen.frames.lock().unwrap().last().cloned();
            sender.send(event).unwrap();
        }
    });
}

fn resize(size: Size) -> Event {
    Event::Input(Input::Resize(size))
}

/// A click on the tile `id`, as the hit map would send it.
fn click(id: u8) -> Event {
    Event::Msg(Msg::Board(board::Msg::Tile {
        id: TileId(id),
        msg: board::tile::Msg::Clicked {
            at: Position::new(1, 1),
        },
    }))
}

async fn run(disk: Arc<dyn Disk>, script: Vec<(Wait, Event)>, screen: Recorder) -> Model {
    run_with(disk, None, script, screen).await
}

/// A run of the loop to its end. Two things keep a test from a failure by chance:
/// - a run that does not end fails the test after `RUN_LIMIT`, and does not hang the tests;
/// - the loop does not wait at the exit for a read that still runs, so this waits until no task
///   of the run holds the disk: nothing touches the folder of the test after it.
async fn run_with(
    disk: Arc<dyn Disk>,
    watch: Option<Arc<dyn Watch>>,
    script: Vec<(Wait, Event)>,
    mut screen: Recorder,
) -> Model {
    let (sender, mut events) = unbounded_channel();
    play(&sender, script, screen.clone());
    let in_use = Arc::downgrade(&disk);
    let services = Services {
        disk,
        seed_delay: Duration::ZERO,
        telemetry: Telemetry::off(),
        watch,
    };
    let (model, cmds) = core::init(Config {
        size: BIG,
        keymap: keys::keymap(),
        backup: "state.toml~".to_owned(),
    });
    let run = run_loop(model, cmds, &mut events, sender, services, &mut screen);
    let model = time::timeout(RUN_LIMIT, run)
        .await
        .expect("the run did not end");
    screen.ended.store(true, Ordering::SeqCst);
    let end = Instant::now() + WITHIN;
    while in_use.strong_count() > 0 {
        assert!(
            Instant::now() < end,
            "not within {WITHIN:?}: a task of the run still holds the disk"
        );
        time::sleep(Duration::from_millis(5)).await;
    }
    model
}

#[tokio::test]
async fn a_slow_disk_does_not_stop_the_screen() {
    // ASYNC-1, CORE-7: the read of the state ends only after the loop drew a resize, and the
    // status row of that frame shows that the read still runs.
    let screen = Recorder::default();
    let small = Size::new(150, 90);
    let disk = Arc::new(SlowDisk {
        until: Some((Arc::clone(&screen.frames), small)),
    });
    run(
        disk,
        vec![
            (Wait::Shows("loading…"), resize(small)),
            (Wait::Shows(SEEDED), quit()),
        ],
        screen.clone(),
    )
    .await;
    let frames = screen.frames.lock().unwrap();
    let frame = frames
        .iter()
        .find(|f| f.area.as_size() == small)
        .expect("the resize was drawn");
    let status: String = (0..small.width)
        .map(|x| frame[(x, small.height - 1)].symbol().to_owned())
        .collect();
    assert!(status.starts_with("loading…"), "{status}");
}

#[tokio::test]
async fn the_state_survives_a_restart() {
    // TEA-7, WRITE-7: a click, a quit at once, and the next start shows the same screen.
    let dir = folder("restart");
    let disk = || Arc::new(SafeFile::new(dir.join("state.toml"))) as Arc<dyn Disk>;
    let first = run(
        disk(),
        vec![(Wait::Shows(SEEDED), click(0)), (Wait::Now, quit())],
        Recorder::default(),
    )
    .await;
    assert!(
        core::unsaved(&first).is_none(),
        "the exit did not wait for the write of the click"
    );
    let second = run(
        disk(),
        vec![(Wait::Shows(SEEDED), quit())],
        Recorder::default(),
    )
    .await;
    assert_eq!(core::view(&first).buffer, core::view(&second).buffer);
    fs::remove_dir_all(dir).unwrap();
}

/// A real file whose "keep mine" ends only when the loop drew a frame of the size `MARK`: the
/// loop took the events after the choice and still runs.
struct SlowKeep {
    file: SafeFile,
    frames: Frames,
    /// True when the write ended while the loop still ran.
    kept: Arc<AtomicBool>,
    ended: Arc<AtomicBool>,
}

impl Disk for SlowKeep {
    fn read(&self) -> io::Result<Stored> {
        self.file.read()
    }
    fn write(&self, text: &str, base: Option<Hash>) -> io::Result<Written> {
        self.file.write(text, base)
    }
    fn keep(&self, text: &str, base: Option<Hash>) -> io::Result<Written> {
        wait_until(
            "a frame of the size after the quit while the write runs",
            || drew(&self.frames, MARK),
        );
        let written = self.file.keep(text, base);
        self.kept
            .store(!self.ended.load(Ordering::SeqCst), Ordering::SeqCst);
        written
    }
    fn take_disk(&self, mine: &str, base: Option<Hash>) -> io::Result<Taken> {
        self.file.take_disk(mine, base)
    }
}

/// The size of a resize after the quit.
const MARK: Size = Size::new(123, 77);

fn key(c: char, mods: KeyModifiers) -> Event {
    Event::Input(Input::Key(KeyEvent::new(KeyCode::Char(c), mods)))
}

#[tokio::test]
async fn the_exit_waits_for_the_write_of_a_choice() {
    // WRITE-7, TEA-14: "keep mine" and a quit at once; the write ends after the loop took the
    // quit. The demo ends after the write, with the file as the user chose it and no backup.
    let dir = folder("exit-keep");
    let path = dir.join("state.toml");
    let mine = test_board::text(&test_board::saved(1));
    fs::write(&path, test_board::text(&test_board::saved(7))).unwrap();
    fs::write(dir.join("state.toml~"), &mine).unwrap();
    let kept = Arc::new(AtomicBool::new(false));
    let screen = Recorder::default();
    let disk = Arc::new(SlowKeep {
        file: SafeFile::new(path.clone()),
        frames: Arc::clone(&screen.frames),
        kept: Arc::clone(&kept),
        ended: Arc::clone(&screen.ended),
    });
    let script = vec![
        (Wait::Shows(DIALOG), key('k', KeyModifiers::NONE)),
        (Wait::Now, key('c', KeyModifiers::CONTROL)),
        (Wait::Now, resize(MARK)),
    ];
    run(disk, script, screen).await;
    assert!(
        kept.load(Ordering::SeqCst),
        "the exit did not wait for the write"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), mine);
    assert!(!dir.join("state.toml~").exists());
    fs::remove_dir_all(dir).unwrap();
}

/// A disk whose first write fails.
struct FailsOnce {
    file: SafeFile,
    failed: AtomicBool,
    /// True when the second write ended while the loop still ran.
    again: Arc<AtomicBool>,
    ended: Arc<AtomicBool>,
}

impl Disk for FailsOnce {
    fn read(&self) -> io::Result<Stored> {
        self.file.read()
    }
    fn write(&self, text: &str, base: Option<Hash>) -> io::Result<Written> {
        if !self.failed.swap(true, Ordering::SeqCst) {
            return Err(io::Error::other("the disk is full"));
        }
        let written = self.file.write(text, base);
        self.again
            .store(!self.ended.load(Ordering::SeqCst), Ordering::SeqCst);
        written
    }
    fn keep(&self, text: &str, base: Option<Hash>) -> io::Result<Written> {
        self.file.keep(text, base)
    }
    fn take_disk(&self, mine: &str, base: Option<Hash>) -> io::Result<Taken> {
        self.file.take_disk(mine, base)
    }
}

#[tokio::test]
async fn the_exit_tries_a_failed_write_again() {
    // WRITE-7, WRITE-3: the first state is not written, the model keeps it as not saved, and the
    // quit writes it.
    let dir = folder("exit-retry");
    let path = dir.join("state.toml");
    let (screen, again) = (Recorder::default(), Arc::new(AtomicBool::new(false)));
    let file = SafeFile::new(path.clone());
    let disk = Arc::new(FailsOnce {
        file,
        failed: AtomicBool::new(false),
        again: Arc::clone(&again),
        ended: Arc::clone(&screen.ended),
    });
    run(disk, vec![(Wait::Shows("save failed"), quit())], screen).await;
    assert!(
        again.load(Ordering::SeqCst) && path.exists(),
        "the exit did not try the write again, or did not wait for it"
    );
    fs::remove_dir_all(dir).unwrap();
}

/// A watch whose start waits for the system: here until the test ends it.
struct SlowWatch {
    go: Mutex<Receiver<()>>,
    started: Arc<AtomicBool>,
}

impl Watch for SlowWatch {
    fn start(&self, _: Tell) -> Result<Box<dyn Send>, String> {
        let _ = self.go.lock().unwrap().recv_timeout(WITHIN * 2);
        self.started.store(true, Ordering::SeqCst);
        Ok(Box::new(()))
    }
}

/// The sizes of the frames that came while the watch was not started yet, and all the frames.
struct BeforeTheWatch {
    started: Arc<AtomicBool>,
    sizes: Vec<Size>,
    all: Recorder,
}

impl Screen for BeforeTheWatch {
    fn show(&mut self, frame: Buffer) {
        if !self.started.load(Ordering::SeqCst) {
            self.sizes.push(frame.area.as_size());
        }
        self.all.show(frame);
    }
}

#[tokio::test]
async fn a_slow_watch_does_not_stop_the_screen() {
    // ASYNC-1, ASYNC-3, SUB-2: the start of the watch waits for the system, and a resize is drawn
    // while it still waits.
    let (go, gate) = mpsc::channel();
    let started = Arc::new(AtomicBool::new(false));
    let watch = Arc::new(SlowWatch {
        go: Mutex::new(gate),
        started: Arc::clone(&started),
    });
    let mut screen = BeforeTheWatch {
        started,
        sizes: Vec::new(),
        all: Recorder::default(),
    };
    let small = Size::new(150, 90);
    let (sender, mut events) = unbounded_channel();
    play(
        &sender,
        vec![(Wait::Now, resize(small)), (Wait::Sized(small), quit())],
        screen.all.clone(),
    );
    let disk = quick_disk();
    let services = Services {
        disk,
        seed_delay: Duration::ZERO,
        telemetry: Telemetry::off(),
        watch: Some(watch),
    };
    let (model, cmds) = core::init(Config {
        size: BIG,
        keymap: keys::keymap(),
        backup: "state.toml~".to_owned(),
    });
    let run = time::timeout(
        RUN_LIMIT,
        run_loop(model, cmds, &mut events, sender, services, &mut screen),
    )
    .await;
    drop(go);
    run.expect("the run did not end");
    assert!(
        screen.sizes.contains(&small),
        "the loop waited for the start of the watch"
    );
}

/// The text of the status row of each frame.
fn status_rows(screen: &Recorder) -> Vec<String> {
    let row = |frame: &Buffer| {
        (0..frame.area.width)
            .map(|x| frame[(x, frame.area.height - 1)].symbol())
            .collect::<String>()
    };
    screen.frames.lock().unwrap().iter().map(row).collect()
}

/// A watch that does not start.
struct NoWatch {
    tries: Arc<AtomicUsize>,
}

impl Watch for NoWatch {
    fn start(&self, _: Tell) -> Result<Box<dyn Send>, String> {
        self.tries.fetch_add(1, Ordering::SeqCst);
        Err("no events in this folder".to_owned())
    }
}

#[tokio::test]
async fn a_watch_that_does_not_start_shows_its_failure_once() {
    // MSG-7, FAIL-1, SUB-2: the failure comes to the core as a message and shows in the status
    // row; the source is not started again with each cycle.
    let tries = Arc::new(AtomicUsize::new(0));
    let watch = Arc::new(NoWatch {
        tries: Arc::clone(&tries),
    });
    let screen = Recorder::default();
    let disk = quick_disk();
    // The cycles of the resizes come after the failure, and the quit after them.
    let (one, two) = (Size::new(150, 90), Size::new(160, 90));
    let script = vec![
        (
            Wait::Shows("changes from outside are not seen"),
            resize(one),
        ),
        (Wait::Sized(one), resize(two)),
        (Wait::Sized(two), quit()),
    ];
    run_with(disk, Some(watch), script, screen.clone()).await;
    let rows = status_rows(&screen);
    assert!(
        rows.iter()
            .any(|row| row.contains("changes from outside are not seen: no events in this folder")),
        "{rows:#?}"
    );
    assert_eq!(tries.load(Ordering::SeqCst), 1);
}

/// A watch that tells when it starts and when it ends.
struct EndingWatch {
    started: Arc<AtomicBool>,
    ended: Arc<AtomicBool>,
}

struct Running(Arc<AtomicBool>);

impl Drop for Running {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

impl Watch for EndingWatch {
    fn start(&self, _: Tell) -> Result<Box<dyn Send>, String> {
        self.started.store(true, Ordering::SeqCst);
        Ok(Box::new(Running(Arc::clone(&self.ended))))
    }
}

#[tokio::test]
async fn the_watch_ends_with_the_loop() {
    // SUB-2, SUB-8: the runtime keeps the source, and stops it when nothing listens any more.
    let (started, ended) = (
        Arc::new(AtomicBool::new(false)),
        Arc::new(AtomicBool::new(false)),
    );
    let watch = Arc::new(EndingWatch {
        started: Arc::clone(&started),
        ended: Arc::clone(&ended),
    });
    run_with(
        quick_disk(),
        Some(watch),
        vec![(Wait::Set(started), quit())],
        Recorder::default(),
    )
    .await;
    let end = Instant::now() + WITHIN;
    while !ended.load(Ordering::SeqCst) {
        assert!(
            Instant::now() < end,
            "not within {WITHIN:?}: the watch still runs after the loop"
        );
        time::sleep(Duration::from_millis(10)).await;
    }
}

/// A real file that a different program changes at the moment when the user chooses.
struct ChangesAtTheChoice {
    file: SafeFile,
    path: PathBuf,
    third: String,
}

impl Disk for ChangesAtTheChoice {
    fn read(&self) -> io::Result<Stored> {
        self.file.read()
    }
    fn write(&self, text: &str, base: Option<Hash>) -> io::Result<Written> {
        self.file.write(text, base)
    }
    fn keep(&self, text: &str, base: Option<Hash>) -> io::Result<Written> {
        fs::write(&self.path, &self.third)?;
        self.file.keep(text, base)
    }
    fn take_disk(&self, mine: &str, base: Option<Hash>) -> io::Result<Taken> {
        fs::write(&self.path, &self.third)?;
        self.file.take_disk(mine, base)
    }
}

/// A conflict at the start, and the choice `choice` on a file that changes at that moment. Gives
/// the backup and the file as they are after it, and whether the dialog asked again.
async fn choose_on_a_changed_file(name: &str, choice: char) -> (String, String, bool) {
    let dir = folder(name);
    let path = dir.join("state.toml");
    let third = test_board::text(&test_board::saved(9));
    fs::write(&path, test_board::text(&test_board::saved(7))).unwrap();
    fs::write(
        dir.join("state.toml~"),
        test_board::text(&test_board::saved(1)),
    )
    .unwrap();
    let disk = Arc::new(ChangesAtTheChoice {
        file: SafeFile::new(path.clone()),
        path: path.clone(),
        third,
    });
    let screen = Recorder::default();
    let script = vec![
        (Wait::Shows(DIALOG), key(choice, KeyModifiers::NONE)),
        (
            Wait::Shows("choose once more"),
            key('c', KeyModifiers::CONTROL),
        ),
    ];
    run(disk, script, screen.clone()).await;
    let asks_again = |frame: &Buffer| {
        frame
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>()
            .contains("choose once more")
    };
    let asked = screen.frames.lock().unwrap().iter().any(asks_again);
    let left = (
        fs::read_to_string(dir.join("state.toml~")).unwrap(),
        fs::read_to_string(&path).unwrap(),
        asked,
    );
    fs::remove_dir_all(dir).unwrap();
    left
}

#[tokio::test]
async fn take_disk_on_a_file_that_changed_asks_again() {
    // WRITE-19, TEA-14, COMP-6: the file is not the version that the user saw. The answer of the
    // disk comes to the store as a new conflict: the dialog stays and asks again, and the version
    // of the demo stays in the backup.
    let (backup, file, asked) = choose_on_a_changed_file("take-changed", 't').await;
    assert_eq!(
        backup,
        test_board::text(&test_board::saved(1)),
        "the version of the demo is gone"
    );
    assert_eq!(file, test_board::text(&test_board::saved(9)));
    assert!(asked, "the dialog did not ask again");
}

#[tokio::test]
async fn keep_mine_on_a_file_that_changed_asks_again() {
    // WRITE-10, WRITE-19, COMP-6: "keep mine" does not write over a version that the user did not
    // see; the dialog stays and asks again.
    let (backup, file, asked) = choose_on_a_changed_file("keep-changed", 'k').await;
    assert_eq!(backup, test_board::text(&test_board::saved(1)));
    assert_eq!(
        file,
        test_board::text(&test_board::saved(9)),
        "keep mine wrote over a file that the user did not see"
    );
    assert!(asked, "the dialog did not ask again");
}

/// A folder whose state file and backup are both not valid.
fn no_valid_version(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let dir = folder(name);
    let (path, backup) = (dir.join("state.toml"), dir.join("state.toml~"));
    fs::write(&path, "not a state").unwrap();
    fs::write(&backup, "not a state either").unwrap();
    (dir, path, backup)
}

#[tokio::test]
async fn no_valid_version_beside_a_backup_leaves_both_files() {
    // WRITE-27, WRITE-26: there is no version to choose, so a new seed, a click and a resize write
    // neither file. The status row names the backup and the next step, and the demo asks the
    // disk for no write that the disk must refuse.
    let (dir, path, backup) = no_valid_version("both-not-valid");
    // The new seed comes on the tiles of the seed of the block, the click on its tiles; the exit
    // writes what waits, so the end state tells whether a write waited.
    let screen = Recorder::default();
    let small = Size::new(150, 90);
    let script = vec![
        (Wait::Shows(TILES), key('n', KeyModifiers::NONE)),
        (Wait::Changed, click(0)),
        (Wait::Now, resize(small)),
        (Wait::Sized(small), quit()),
    ];
    let model = run(
        Arc::new(SafeFile::new(path.clone())),
        script,
        screen.clone(),
    )
    .await;
    assert!(
        core::unsaved(&model).is_none(),
        "the backup waits: nothing is there to write"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "not a state");
    assert_eq!(fs::read_to_string(&backup).unwrap(), "not a state either");
    let rows = status_rows(&screen);
    assert!(
        rows.last().is_some_and(|row| row.starts_with(BLOCKED)),
        "{rows:#?}"
    );
    assert!(
        !rows
            .iter()
            .any(|row| row.contains("save failed") || row.contains("writes a new one")),
        "{rows:#?}"
    );
    fs::remove_dir_all(dir).unwrap();
}

/// A real file that the user repairs or breaks between the reads of the demo: the read `n`
/// finds the text `n` of `texts`, and a later read the file as it is.
struct EditedByHand {
    file: SafeFile,
    path: PathBuf,
    texts: Vec<String>,
    reads: AtomicUsize,
}

impl Disk for EditedByHand {
    fn read(&self) -> io::Result<Stored> {
        if let Some(text) = self.texts.get(self.reads.fetch_add(1, Ordering::SeqCst)) {
            fs::write(&self.path, text)?;
        }
        self.file.read()
    }
    fn write(&self, text: &str, base: Option<Hash>) -> io::Result<Written> {
        self.file.write(text, base)
    }
    fn keep(&self, text: &str, base: Option<Hash>) -> io::Result<Written> {
        self.file.keep(text, base)
    }
    fn take_disk(&self, mine: &str, base: Option<Hash>) -> io::Result<Taken> {
        self.file.take_disk(mine, base)
    }
}

#[tokio::test]
async fn a_file_repaired_beside_its_backup_gives_the_conflict() {
    // WRITE-27, TEA-13, TEA-14: the user repairs the state file while the demo runs. The demo
    // offers that file as the one version to take, and "take disk" drops the backup.
    let (dir, path, backup) = no_valid_version("repaired");
    let repaired = test_board::text(&test_board::saved(7));
    let texts = vec!["not a state".to_owned(), repaired.clone()];
    let disk = Arc::new(EditedByHand {
        file: SafeFile::new(path.clone()),
        path: path.clone(),
        texts,
        reads: AtomicUsize::new(0),
    });
    let changed = Event::Msg(Msg::Store(core::store::Msg::Changed));
    let script = vec![
        (Wait::Shows(BLOCKED), changed),
        (Wait::Shows(DIALOG), key('t', KeyModifiers::NONE)),
        (
            Wait::Shows("seed 0000000000000007 · saved"),
            key('c', KeyModifiers::CONTROL),
        ),
    ];
    let screen = Recorder::default();
    run(disk, script, screen.clone()).await;
    assert!(
        screen.showed(BLOCKED) && screen.showed("[k] keep mine (not valid)"),
        "the conflict did not show after the failure"
    );
    assert!(
        screen.showed("seed 0000000000000007 · saved"),
        "the conflict did not end"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), repaired);
    assert!(!backup.exists(), "the choice did not drop the backup");
    fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn a_file_broken_again_in_the_conflict_ends_the_dialog() {
    // WRITE-27: the file of the conflict breaks while the dialog shows, and the backup is not
    // valid. No version is left to choose: the dialog closes, the row names the next step, and
    // both files stay.
    let (dir, path, backup) = no_valid_version("broken-again");
    let texts = vec![
        test_board::text(&test_board::saved(7)),
        "broken again".to_owned(),
    ];
    let disk = Arc::new(EditedByHand {
        file: SafeFile::new(path.clone()),
        path: path.clone(),
        texts,
        reads: AtomicUsize::new(0),
    });
    let changed = Event::Msg(Msg::Store(core::store::Msg::Changed));
    // The exit is `ctrl-c`: it also ends a run in which the dialog stays, and the test then fails.
    // The quit comes after the answer to the new seed: the block stays with it.
    let script = vec![
        (Wait::Shows(DIALOG), changed),
        (Wait::Shows(BLOCKED), key('n', KeyModifiers::NONE)),
        (Wait::Changed, key('c', KeyModifiers::CONTROL)),
    ];
    let screen = Recorder::default();
    let model = run(disk, script, screen.clone()).await;
    let shown: String = core::view(&model)
        .buffer
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect();
    assert!(
        shown.contains(BLOCKED) && !shown.contains(DIALOG),
        "a dialog with no choice stays on the screen"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "broken again");
    assert_eq!(fs::read_to_string(&backup).unwrap(), "not a state either");
    fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn a_backup_that_cannot_be_read_leaves_both_files() {
    // WRITE-33, WRITE-26: a folder in the place of the backup fails the first read. A new seed
    // and a click write nothing, and the row offers no write.
    let dir = folder("unread");
    let path = dir.join("state.toml");
    let saved = test_board::text(&test_board::saved(7));
    fs::write(&path, &saved).unwrap();
    fs::create_dir(dir.join("state.toml~")).unwrap();
    // The new seed comes on the tiles of the seed of the failed read, the click on its tiles; the
    // exit writes what waits, so the end state tells whether a write waited.
    let screen = Recorder::default();
    let script = vec![
        (Wait::Shows(TILES), key('n', KeyModifiers::NONE)),
        (Wait::Changed, click(0)),
        (Wait::Now, quit()),
    ];
    let model = run(
        Arc::new(SafeFile::new(path.clone())),
        script,
        screen.clone(),
    )
    .await;
    assert!(core::unsaved(&model).is_none());
    assert_eq!(fs::read_to_string(&path).unwrap(), saved);
    let rows = status_rows(&screen);
    assert!(
        rows.iter()
            .any(|row| row.contains("the state cannot be read")),
        "{rows:#?}"
    );
    assert!(
        !rows
            .iter()
            .any(|row| row.contains("save failed") || row.contains("writes a new one")),
        "{rows:#?}"
    );
    fs::remove_dir_all(dir).unwrap();
}
