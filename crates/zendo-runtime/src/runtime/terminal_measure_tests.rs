//! Measurements of a large document in the loop of the program (A6b stage 7), not a check: the
//! real loop, the real executor and disk, a test terminal, a budget of zero so that each cycle and
//! each `update` is a record with its time (BUDGET-2). Run by hand, one file a process:
//! `ZENDO_MEASURE_FILE=<file> cargo test --release --lib -- --ignored --exact
//! runtime::terminal::measure::measure_large_document --nocapture`. The measurement
//! copies the file into a folder of its own, the root of the app, with `.git`, a config with
//! `music = false` and the telemetry folder, and removes that folder at its end: the folder of the
//! given file and the file stay as they are (A6W-181).
use super::start::begin_with;
use super::{Executor, Input, Msg, Result, Start, mpsc, run_on};
use crate::core::app;
use crate::core::app::query;
use crate::core::app::{Focus, new, step};
use crate::core::docs::{LibraryPlain, PlainMsg};
use crate::core::screen::pointer;
use crate::core::shared::FileRequest;
use crate::runtime::Engine;
use crate::runtime::perform::Context;
use crate::runtime::platform::budget::Budget;
use crate::runtime::platform::clock;
use crate::runtime::platform::frames::Hold;
use crate::runtime::platform::program::Program;
use crate::runtime::platform::syntax_load;
use crate::setup::config::{self, layers};
use crate::{atomic, runtime, telemetry};
use ratatui::backend::{Backend, ClearType, TestBackend, WindowSize};
use ratatui::buffer::Cell;
use ratatui::crossterm::event::Event;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Position, Size};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use std::{env, fs, io, process, thread};
use tokio::{task, time};
use zendo_test_support::test_folder;

const WIDTH: u16 = 120;
const HEIGHT: u16 = 40;
const LOADING: &str = "loading…";

/// The last frames that the terminal got, with their times.
type Frames = Arc<Mutex<VecDeque<(Instant, String)>>>;

/// A test terminal that keeps the text of its last frames.
struct Watched(TestBackend, Frames);

impl Backend for Watched {
    type Error = <TestBackend as Backend>::Error;

    fn draw<'a, I: Iterator<Item = (u16, u16, &'a Cell)>>(
        &mut self,
        content: I,
    ) -> Result<(), Self::Error> {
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
        let text: String = self
            .0
            .buffer()
            .content()
            .chunks(usize::from(WIDTH))
            .map(|row| row.iter().map(Cell::symbol).collect::<String>() + "\n")
            .collect();
        let mut frames = self.1.lock().unwrap();
        frames.push_back((Instant::now(), text));
        if frames.len() > 256 {
            frames.pop_front();
        }
        drop(frames);
        self.0.flush()
    }
}

static DATA: OnceLock<PathBuf> = OnceLock::new();

fn services(app: &Engine, results: mpsc::UnboundedSender<Msg>) -> Executor {
    Executor::start(Context::new(query::root(app).to_path_buf()), results)
}

fn begin_measured(
    app: &Engine,
    start: &mut Start,
    results: mpsc::UnboundedSender<Msg>,
) -> Executor {
    let executor = begin_with(app, start, results, services);
    executor.set_telemetry(telemetry::Telemetry::start(
        DATA.get().unwrap(),
        process::id(),
    ));
    executor.set_budget(Budget::each_cycle());
    executor
}

/// A field of `/proc/self/status`, in KiB.
fn status_kib(field: &str) -> u64 {
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    status
        .lines()
        .find(|line| line.starts_with(field))
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

fn rss_mb() -> f64 {
    status_kib("VmRSS:") as f64 / 1024.0
}

fn hwm_mb() -> f64 {
    status_kib("VmHWM:") as f64 / 1024.0
}

/// The peak of the RSS starts again from now.
fn reset_hwm() {
    let _ = fs::write("/proc/self/clear_refs", "5");
}

fn send_key(
    keys: &mpsc::UnboundedSender<Input>,
    code: KeyCode,
    modifiers: KeyModifiers,
) -> Instant {
    let read = Instant::now();
    let _ = keys.send(Input {
        event: Event::Key(KeyEvent::new(code, modifiers)),
        read,
    });
    read
}

/// The time of the first frame at or after `since` whose text holds `seen`, within `wait`.
fn until(
    frames: &Frames,
    since: Instant,
    wait: Duration,
    seen: impl Fn(&str) -> bool,
) -> Option<Instant> {
    let end = Instant::now() + wait;
    while Instant::now() < end {
        if let Some((at, _)) = frames
            .lock()
            .unwrap()
            .iter()
            .find(|(at, text)| *at >= since && seen(text))
        {
            return Some(*at);
        }
        thread::sleep(Duration::from_millis(1));
    }
    let last = frames
        .lock()
        .unwrap()
        .back()
        .map(|(_, text)| text.clone())
        .unwrap_or_default();
    eprintln!("not seen within {wait:?}; the last frame:\n{last}");
    None
}

/// Waits until no frame came for `calm`, at most 20 s.
fn quiet(frames: &Frames, calm: Duration) {
    let end = Instant::now() + Duration::from_secs(20);
    while Instant::now() < end {
        let last = frames.lock().unwrap().back().map(|(at, _)| *at);
        if last.is_none_or(|at| at.elapsed() >= calm) {
            return;
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn ms(from: Instant, to: Option<Instant>) -> serde_json::Value {
    to.map_or(serde_json::Value::Null, |to| {
        serde_json::json!(
            (to.saturating_duration_since(from).as_secs_f64() * 1000.0 * 10.0).round() / 10.0
        )
    })
}

/// What the script saw: the times, the memory, and the phases by the clock of the telemetry.
#[derive(Default)]
struct Seen {
    report: serde_json::Map<String, serde_json::Value>,
    phases: Vec<(
        String,
        chrono::DateTime<chrono::Utc>,
        chrono::DateTime<chrono::Utc>,
    )>,
}

impl Seen {
    fn put(&mut self, key: &str, value: impl Into<serde_json::Value>) {
        self.report.insert(key.to_string(), value.into());
    }
}

fn not_loading(text: &str) -> bool {
    !text.contains(LOADING)
}

/// The user: open, page down held for 2 s, end, home, an edit in write mode, the save, the quit.
fn script(
    keys: &mpsc::UnboundedSender<Input>,
    frames: &Frames,
    file: &Path,
    t0: Instant,
    t0_utc: chrono::DateTime<chrono::Utc>,
) -> Seen {
    let mut seen = Seen::default();
    let now = chrono::Utc::now;
    let shown = until(frames, t0, Duration::from_secs(120), |text| {
        text.contains("ZFIRST") && not_loading(text)
    });
    seen.put("open_ms", ms(t0, shown));
    quiet(frames, Duration::from_millis(500));
    seen.phases.push(("open".into(), t0_utc, now()));
    seen.put("open_rss_mb", rss_mb());
    seen.put("open_hwm_mb", hwm_mb());
    // Page down held for 2 s, at the repeat of a terminal: a key each 33 ms.
    reset_hwm();
    let (start, start_utc) = (Instant::now(), now());
    let mut last = start;
    while start.elapsed() < Duration::from_secs(2) {
        last = send_key(keys, KeyCode::PageDown, KeyModifiers::NONE);
        thread::sleep(Duration::from_millis(33));
    }
    let settled = until(frames, last, Duration::from_secs(30), not_loading);
    seen.put("pgdn_keys", ((last - start).as_millis() / 33 + 1) as u64);
    seen.put("pgdn_text_after_last_key_ms", ms(last, settled));
    // The paragraph number that the view reached, as the generator wrote it (` p123` at the end).
    let reached = frames.lock().unwrap().back().and_then(|(_, text)| {
        text.split_whitespace()
            .filter_map(|word| word.strip_prefix('p')?.parse::<u64>().ok())
            .max()
    });
    seen.put("pgdn_reached_line", reached);
    quiet(frames, Duration::from_millis(300));
    seen.phases.push(("pgdn".into(), start_utc, now()));
    seen.put("pgdn_hwm_mb", hwm_mb());
    let loading_frames = frames
        .lock()
        .unwrap()
        .iter()
        .filter(|(at, text)| *at >= start && !not_loading(text))
        .count();
    seen.put("pgdn_loading_frames_of_last_256", loading_frames as u64);
    // End, then home.
    let end_utc = now();
    let sent = send_key(keys, KeyCode::End, KeyModifiers::NONE);
    let shown = until(frames, sent, Duration::from_secs(60), |text| {
        text.contains("ZLAST") && not_loading(text)
    });
    seen.put("end_ms", ms(sent, shown));
    quiet(frames, Duration::from_millis(300));
    seen.phases.push(("end".into(), end_utc, now()));
    let home_utc = now();
    let sent = send_key(keys, KeyCode::Home, KeyModifiers::NONE);
    let shown = until(frames, sent, Duration::from_secs(60), |text| {
        text.contains("ZFIRST") && not_loading(text)
    });
    seen.put("home_ms", ms(sent, shown));
    quiet(frames, Duration::from_millis(300));
    seen.phases.push(("home".into(), home_utc, now()));
    thread::sleep(Duration::from_secs(1));
    seen.put("held_rss_mb", rss_mb());
    seen.put("browse_hwm_mb", hwm_mb());
    write_and_save(&mut seen, keys, frames, file);
    send_key(keys, KeyCode::Char('q'), KeyModifiers::CONTROL);
    seen
}

/// Write mode, one key, the save with esc.
fn write_and_save(
    seen: &mut Seen,
    keys: &mpsc::UnboundedSender<Input>,
    frames: &Frames,
    file: &Path,
) {
    let now = chrono::Utc::now;
    reset_hwm();
    let write_utc = now();
    let sent = send_key(keys, KeyCode::Char('i'), KeyModifiers::NONE);
    thread::sleep(Duration::from_millis(200));
    quiet(frames, Duration::from_millis(200));
    seen.put(
        "write_on_frame",
        frames.lock().unwrap().iter().any(|(at, _)| *at >= sent),
    );
    seen.phases.push(("write_on".into(), write_utc, now()));
    let len = fs::metadata(file).map(|m| m.len()).unwrap_or(0);
    let edit_utc = now();
    // The first word of the file, with the key in front of it: an earlier run typed there too.
    let head = fs::read(file)
        .map(|bytes| bytes[..64.min(bytes.len())].to_vec())
        .unwrap_or_default();
    let typed = format!(
        "X{}",
        String::from_utf8_lossy(&head)
            .split_whitespace()
            .next()
            .unwrap_or("ZFIRST")
    );
    let sent = send_key(keys, KeyCode::Char('X'), KeyModifiers::NONE);
    let shown = until(frames, sent, Duration::from_secs(10), |text| {
        text.contains(&typed)
    });
    seen.put("edit_key_ms", ms(sent, shown));
    thread::sleep(Duration::from_millis(50));
    seen.phases.push(("edit_key".into(), edit_utc, now()));
    let save_utc = now();
    let sent = send_key(keys, KeyCode::Esc, KeyModifiers::NONE);
    let backup = atomic::backup_for(file);
    let mut saved = None;
    while sent.elapsed() < Duration::from_secs(180) {
        if fs::metadata(file).is_ok_and(|m| m.len() == len + 1) && !backup.exists() {
            saved = Some(Instant::now());
            break;
        }
        thread::sleep(Duration::from_millis(2));
    }
    seen.put("save_ms", ms(sent, saved));
    thread::sleep(Duration::from_millis(300));
    quiet(frames, Duration::from_millis(1000));
    seen.phases.push(("save".into(), save_utc, now()));
    seen.put("save_hwm_mb", hwm_mb());
    seen.put("after_save_rss_mb", rss_mb());
    let last = frames
        .lock()
        .unwrap()
        .back()
        .map(|(_, text)| text.clone())
        .unwrap_or_default();
    seen.put(
        "last_frame_status",
        last.lines()
            .rev()
            .take(2)
            .collect::<Vec<_>>()
            .join(" | ")
            .trim()
            .to_string(),
    );
}

fn at_of(record: &serde_json::Value) -> Option<chrono::DateTime<chrono::Utc>> {
    record["at"]
        .as_str()
        .and_then(|at| chrono::DateTime::parse_from_rfc3339(at).ok())
        .map(|at| at.with_timezone(&chrono::Utc))
}

/// The cycles and the updates of each phase: their count, the longest, the ones over the budget.
fn phases(seen: &Seen, records: &[serde_json::Value]) -> serde_json::Value {
    let mut out = serde_json::Map::new();
    for (name, from, to) in &seen.phases {
        let inside = |record: &&serde_json::Value| {
            at_of(record)
                .is_some_and(|at| at >= *from - chrono::Duration::milliseconds(1) && at <= *to)
        };
        let cycles: Vec<&serde_json::Value> = records
            .iter()
            .filter(|r| r["kind"] == "slow_cycle")
            .filter(inside)
            .collect();
        let updates: Vec<&serde_json::Value> = records
            .iter()
            .filter(|r| r["kind"] == "slow_update")
            .filter(inside)
            .collect();
        let micros = |r: &&serde_json::Value| r["micros"].as_u64().unwrap_or(0);
        let longest = cycles.iter().max_by_key(|r| micros(r));
        let longest_update = updates.iter().max_by_key(|r| micros(r));
        let over: Vec<serde_json::Value> = cycles.iter().filter(|r| micros(r) > 8_000).map(|r| serde_json::json!({ "micros": r["micros"], "view_micros": r["view_micros"], "messages": r["messages"] })).take(8).collect();
        out.insert(
            name.clone(),
            serde_json::json!({
                "cycles": cycles.len(),
                "longest_cycle_micros": longest.map(|r| r["micros"].clone()),
                "longest_cycle_view_micros": longest.map(|r| r["view_micros"].clone()),
                "longest_cycle_messages": longest.map(|r| r["messages"].clone()),
                "longest_update": longest_update.map(|r| serde_json::json!({ "message": r["message"], "micros": r["micros"] })),
                "over_8ms": cycles.iter().filter(|r| micros(r) > 8_000).count(),
                "over_8ms_first": over,
            }),
        );
    }
    serde_json::Value::Object(out)
}

// BUDGET-1, DOC-27, DOC-31, DOC-32: the cycles of the loop and the memory while the user opens a
// large document, holds page down, goes to the end and the top, types a key in write mode and
// saves.
/// The folder of a measurement and the copy of its file in it; the drop removes the folder.
struct Measured {
    root: PathBuf,
    file: PathBuf,
}

impl Drop for Measured {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// A folder of its own for the measurement of `file`, which an earlier run left nothing in: a copy
/// of the file, `.git` and the config of the app. Nothing goes into the folder of `file`.
fn measured_root(file: &Path) -> Measured {
    let root = test_folder::temp("zendo-measure-root");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join(".git/objects")).unwrap();
    fs::create_dir_all(root.join(".git/refs")).unwrap();
    fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::write(
        root.join("zendo-config.toml"),
        "music = false\ntips = false\n",
    )
    .unwrap();
    let copy = root.join(file.file_name().expect("a file name"));
    fs::copy(file, &copy).unwrap();
    Measured { root, file: copy }
}

#[tokio::test]
#[ignore = "a measurement, run by hand with ZENDO_MEASURE_FILE"]
async fn measure_large_document() {
    let own = measured_root(Path::new(
        &env::var("ZENDO_MEASURE_FILE").expect("ZENDO_MEASURE_FILE names the file"),
    ));
    let (root, file) = (own.root.clone(), own.file.clone());
    let data = root.join("telemetry-data");
    DATA.set(data.clone()).unwrap();
    let (mut app, first) = started(&root);
    let rss_before = rss_mb();
    let (t0, t0_utc) = (Instant::now(), chrono::Utc::now());
    let path = file.clone();
    let open = PlainMsg::Library(LibraryPlain::Request(FileRequest::OpenFile(path)));
    let opened = [
        Msg::docs(open),
        Msg::Mouse(pointer::Msg::Focus(Focus::Note)),
    ];
    let opened: Vec<_> = opened
        .into_iter()
        .flat_map(|msg| app.update(msg, clock::now()))
        .collect();
    let mut start = Start {
        first: first.into_iter().chain(opened).collect(),
        ..Start::default()
    };
    let frames = Frames::default();
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    let (watched, script_file) = (frames.clone(), file.clone());
    let user_thread = thread::spawn(move || script(&keys_tx, &watched, &script_file, t0, t0_utc));
    let terminal =
        ratatui::Terminal::new(Watched(TestBackend::new(WIDTH, HEIGHT), frames)).unwrap();
    let run = run_on(
        (terminal, io::sink(), Hold::EachFrame),
        &mut app,
        &mut keys,
        &mut start,
        begin_measured,
    );
    let ended = time::timeout(Duration::from_secs(600), run)
        .await
        .expect("the loop ends");
    assert!(ended.is_ok(), "{ended:?}");
    let mut seen = task::spawn_blocking(move || user_thread.join().unwrap())
        .await
        .unwrap();
    seen.put(
        "file_bytes",
        fs::metadata(&file).map(|m| m.len()).unwrap_or(0),
    );
    seen.put("rss_before_open_mb", rss_before);
    // The last write of the log may end after the limit of the exit (TELEM-9): it holds the records
    // from the end of the last phase on, of the quit; their times are whole milliseconds.
    let last = seen
        .phases
        .last()
        .map(|(_, _, to)| *to - chrono::Duration::milliseconds(1));
    let records = telemetry::read_when(&data, Duration::from_secs(30), |records| {
        records
            .iter()
            .any(|record| at_of(record).is_some_and(|at| last.is_none_or(|last| at >= last)))
    });
    let phases = phases(&seen, &records);
    seen.put("phases", phases);
    println!("MEASURE {}", serde_json::Value::Object(seen.report));
    drop(own);
}

/// The app of the measurement on its copy at `root`, started as the program starts it, at the size
/// of the test terminal: the app and the commands that its start asks for.
fn started(root: &Path) -> (Engine, Vec<app::Cmd>) {
    let user_config = root.join("zendo-config.toml");
    let config = app::Config {
        root: root.to_path_buf(),
        notes_dir: root.join("docs/notes"),
        agent: "/bin/false".into(),
        agent_env: Default::default(),
        offline: true,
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

// A6W-181, TEST rules of AGENTS.md: the measurement works in a folder of its own: the folder of
// the given file keeps what it has, and the copy that the measurement edits is in that folder.
#[test]
fn the_measurement_keeps_the_folder_of_its_file() {
    let given = test_folder::temp("zendo-measure-given");
    let _ = fs::remove_dir_all(&given);
    fs::create_dir_all(&given).unwrap();
    let file = given.join("big.log");
    fs::write(&file, "line 0\nline 1\n").unwrap();
    let own = measured_root(&file);
    let names: Vec<_> = fs::read_dir(&given)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name())
        .collect();
    assert_eq!(
        names,
        ["big.log"],
        "the folder of the file keeps what it has"
    );
    assert!(!own.root.starts_with(&given) && fs::read(&own.file).unwrap() == b"line 0\nline 1\n");
    assert!(own.root.join(".git/HEAD").exists() && own.root.join("zendo-config.toml").exists());
    let root = own.root.clone();
    drop(own);
    assert!(!root.exists(), "the folder of the measurement goes");
    let _ = fs::remove_dir_all(&given);
}
