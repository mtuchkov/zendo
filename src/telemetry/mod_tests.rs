use super::*;
use crate::keys::Pane;
use std::sync::mpsc;

/// A data folder of one test, empty: what an interrupted earlier run left is removed.
fn data(name: &str) -> PathBuf {
    let d = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-telemetry-{name}-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&d);
    d
}

/// An event of `action` of the read pane, with a wait of `ms`.
fn event(action: &'static str, ms: Option<u64>) -> Event {
    Event { at: Utc::now(), pane: Pane::Read, action, trigger: Trigger::Key, wait: ms.map(Duration::from_millis) }
}

/// The events of the log in `dir` once it has at least `least` of them: the exit waits for the
/// write only up to its limit, and the writer may end it later on a loaded machine (TELEM-9).
fn written(dir: &Path, least: usize) -> Vec<serde_json::Value> {
    read_when(dir, Duration::from_secs(30), |events| events.len() >= least)
}

/// The answers of the writes that `t` gave to its writer, waited for at most 30 seconds: the exit
/// waits for them only up to its limit.
fn settled(t: &mut Telemetry) {
    if let Some(w) = &mut t.writer {
        w.settle(Instant::now() + Duration::from_secs(30));
    }
}

fn names(dir: &Path) -> Vec<String> {
    let mut n: Vec<String> = std::fs::read_dir(dir).map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    n.sort();
    n
}

// TELEM-2: the log goes to `telemetry/` of the data folder, and nowhere else.
#[test]
fn the_log_stays_in_the_data_folder() {
    let dir = data("local");
    let mut t = Telemetry::start(&dir, 7);
    t.record(event("copy", Some(3)));
    t.record(event("add_to_chat", Some(12)));
    t.finish();
    assert_eq!(written(&dir, 2).len(), 2);
    assert_eq!(names(&dir), ["telemetry"], "nothing else in the data folder");
    assert_eq!(t.dir(), Some(dir.join("telemetry").as_path()));
    let _ = std::fs::remove_dir_all(&dir);
}

// TELEM-5: the events stay in memory and a thread of their own writes them: a write that does not
// return does not delay the next event, the tick or the exit.
#[test]
fn a_slow_write_does_not_delay_the_screen() {
    let (hold_tx, hold) = mpsc::channel::<()>();
    let mut t = Telemetry::writing(&data("slow"), 1, move |_, _| {
        let _ = hold.recv();
        Ok(())
    });
    let t0 = Instant::now();
    let begin = Instant::now();
    t.record(event("copy", Some(2)));
    t.tick(t0 + EVERY);
    t.record(event("copy", Some(2)));
    assert_eq!(t.waiting().len(), 1, "the next event is in memory");
    t.tick(t0 + EVERY * 2);
    t.finish();
    assert!(begin.elapsed() < Duration::from_secs(3), "the writes did not hold the events: {:?}", begin.elapsed());
    drop(hold_tx);
}

// TELEM-6, TELEM-7: one line of JSON for each event, with the time, the version, the system and the
// process; nothing of the user; no time for an event without one.
#[test]
fn an_event_is_one_line_of_json() {
    let line = event("add_to_chat", Some(12)).line(4711);
    assert!(!line.contains('\n'), "{line}");
    let v: serde_json::Value = serde_json::from_str(&line).expect("JSON");
    let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, ["action", "at", "os", "pane", "pid", "trigger", "wait_ms", "zendo"], "{line}");
    assert_eq!((v["pane"].as_str(), v["action"].as_str(), v["trigger"].as_str(), v["wait_ms"].as_u64(), v["pid"].as_u64()), (Some("read"), Some("add_to_chat"), Some("key"), Some(12), Some(4711)));
    assert_eq!(v["zendo"].as_str(), Some(env!("CARGO_PKG_VERSION")));
    assert!(!line.contains('/') && !line.contains(&std::env::var("USER").unwrap_or_else(|_| "\u{0}".into())), "no path and no user name: {line}");
    let none: serde_json::Value = serde_json::from_str(&event("send", None).line(1)).unwrap();
    assert!(none.get("wait_ms").is_none(), "no time: {none}");
}

// TELEM-8: the events reach the disk every 15 seconds; no event, no write.
#[test]
fn the_events_reach_the_disk_within_15_seconds() {
    let dir = data("tick");
    let mut t = Telemetry::start(&dir, 1);
    let t0 = Instant::now();
    t.record(event("copy", Some(2)));
    t.tick(t0 + Duration::from_secs(5));
    assert_eq!(t.waiting().len(), 1, "not before 15 seconds");
    t.tick(t0 + Duration::from_secs(16));
    assert!(t.waiting().is_empty(), "the events went to the writer");
    t.finish();
    assert_eq!(written(&dir, 1).len(), 1);
    t.tick(t0 + Duration::from_secs(40));
    t.finish();
    assert_eq!(names(&dir.join("telemetry")).len(), 1, "no event, no new file");
    let _ = std::fs::remove_dir_all(&dir);
}

// TELEM-9: the exit writes the waiting events.
#[test]
fn the_exit_writes_the_events() {
    let dir = data("exit");
    let mut t = Telemetry::start(&dir, 1);
    t.record(event("open", None));
    t.finish();
    assert_eq!(written(&dir, 1).len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

// TELEM-10: each process writes only files of its own.
#[test]
fn two_processes_write_two_files() {
    let dir = data("two");
    let (mut a, mut b) = (Telemetry::start(&dir, 11), Telemetry::start(&dir, 12));
    a.record(event("copy", Some(1)));
    b.record(event("copy", Some(1)));
    a.finish();
    b.finish();
    assert_eq!(written(&dir, 2).len(), 2);
    let files = names(&dir.join("telemetry"));
    assert_eq!(files.len(), 2, "{files:?}");
    for f in &files {
        let pid: u64 = f.split('-').nth(1).and_then(|p| p.parse().ok()).expect("the process id in the name");
        let text = std::fs::read_to_string(dir.join("telemetry").join(f)).unwrap();
        let v: serde_json::Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
        assert_eq!(v["pid"].as_u64(), Some(pid), "{f}: the events of its process");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// TELEM-11: a write that fails says nothing and keeps the events for the next write.
#[test]
fn a_failed_write_keeps_the_events() {
    let dir = data("fail");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("telemetry"), "a file where the folder goes").unwrap();
    let mut t = Telemetry::start(&dir, 1);
    let t0 = Instant::now();
    t.record(event("copy", Some(2)));
    t.tick(t0 + EVERY);
    t.finish();
    settled(&mut t);
    assert!(read(&dir).is_empty(), "the write failed");
    std::fs::remove_file(dir.join("telemetry")).unwrap();
    t.record(event("copy", Some(3)));
    t.finish();
    assert_eq!(written(&dir, 2).len(), 2, "the next write has the kept events");
    let _ = std::fs::remove_dir_all(&dir);
}

// TELEM-12: off (`stats = false`): no event and no file.
#[test]
fn off_records_nothing_and_writes_nothing() {
    let mut t = Telemetry::default();
    t.record(event("copy", Some(2)));
    t.tick(Instant::now() + EVERY);
    t.finish();
    assert!(t.waiting().is_empty());
    assert!(t.dir().is_none());
}

// TELEM-14: the folders of the summaries of earlier versions go at the start.
#[test]
fn the_old_summaries_go_at_the_start() {
    let dir = data("old");
    for f in ["usage/2026-11-14-1.toml", "responsiveness/2026-11-19-1.toml", "fonts-named.txt"] {
        std::fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
        std::fs::write(dir.join(f), "x").unwrap();
    }
    let _t = Telemetry::start(&dir, 1);
    assert_eq!(names(&dir), ["fonts-named.txt"], "only the summaries go");
    let _ = std::fs::remove_dir_all(&dir);
}

// BUDGET-7, TELEM-6, FRAME-8: a record of a measurement is one event of the log, with the fields of
// each event and a field that names its kind; an off log keeps none.
#[test]
fn a_measurement_is_one_event_with_its_kind() {
    let dir = data("measure");
    let mut t = Telemetry::start(&dir, 9);
    t.measure(serde_json::json!({ "kind": "slow_frame_write", "frame": 3, "micros": 120_000 }));
    t.record(event("copy", Some(2)));
    t.finish();
    let lines = written(&dir, 2);
    let measured = lines.iter().find(|line| line["kind"] == "slow_frame_write").expect("the record");
    assert_eq!((measured["frame"].as_u64(), measured["micros"].as_u64(), measured["pid"].as_u64()), (Some(3), Some(120_000), Some(9)));
    assert!(measured["at"].is_string() && measured["zendo"].is_string() && measured["os"].is_string(), "{measured}");
    assert_eq!(lines.len(), 2);
    let mut off = Telemetry::default();
    off.measure(serde_json::json!({ "kind": "slow_frame_write" }));
    assert!(off.measured.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

// TELEM-8, ASYNC-1 (8.5): the log tells when its events are due to the writer, so that the loop
// wakes only then: none while nothing waits, the interval after the last write while events wait.
#[test]
fn the_log_tells_when_its_events_are_due() {
    let dir = data("due");
    let mut t = Telemetry::start(&dir, 3);
    assert_eq!(t.due(), None, "nothing waits");
    let t0 = Instant::now();
    t.record(event("copy", Some(5)));
    let due = t.due().expect("the event is due");
    assert!(due <= t0 + EVERY + Duration::from_secs(1) && due + Duration::from_secs(1) >= t0 + EVERY, "about one interval from now");
    t.tick(due);
    let until = Instant::now() + Duration::from_secs(10);
    while t.due().is_some() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(t.due(), None, "the event went to the writer, and its write ended");
    let _ = std::fs::remove_dir_all(&dir);
}

// TELEM-8, TELEM-11 (S81-50): a write that runs or failed keeps the log due, so that a loop that
// wakes for the log only at `due` writes the kept events again before the next event or the exit.
#[test]
fn a_failed_write_stays_due() {
    let dir = data("due-failed");
    let (tried, tries) = std::sync::mpsc::channel();
    let mut t = Telemetry::writing(&dir, 4, move |_, _| {
        let _ = tried.send(());
        Err(std::io::Error::other("no room"))
    });
    let t0 = Instant::now();
    t.record(event("copy", Some(2)));
    t.tick(t0 + EVERY);
    assert!(t.due().is_some(), "a write runs");
    tries.recv_timeout(Duration::from_secs(10)).expect("the write ran");
    std::thread::sleep(Duration::from_millis(200));
    assert!(t.due().is_some(), "the write failed: its events wait");
    let again = t.due().unwrap_or(t0) + EVERY;
    t.tick(again);
    tries.recv_timeout(Duration::from_secs(10)).expect("the kept events went to the writer again");
    let _ = std::fs::remove_dir_all(&dir);
}

// TELEM-8, ASYNC-1 (S81-55): a write that stays open longer than the interval keeps the log due
// at the next time of the interval after now, never in the past: the loop that waits for it does
// not wake again at once.
#[test]
fn a_write_that_hangs_is_due_in_the_future() {
    let dir = data("due-hangs");
    let mut t = Telemetry::writing(&dir, 5, |_, _| {
        std::thread::sleep(Duration::from_secs(2));
        Ok(())
    })
    .every(Duration::from_millis(100));
    let t0 = Instant::now();
    t.record(event("copy", Some(2)));
    t.tick(t0 + Duration::from_millis(100));
    std::thread::sleep(Duration::from_millis(500));
    let due = t.due().expect("the open write keeps the log due");
    assert!(due >= Instant::now(), "due {:?} before now", Instant::now().saturating_duration_since(due));
    let _ = std::fs::remove_dir_all(&dir);
}

// TELEM-8, ASYNC-1 (S81-55): a writer whose thread is gone makes the log due no more.
#[test]
fn a_gone_writer_is_not_due() {
    let dir = data("due-gone");
    let mut t = Telemetry::writing(&dir, 6, |_, _| panic!("the writer goes"));
    let t0 = Instant::now();
    t.record(event("copy", Some(2)));
    t.tick(t0 + EVERY);
    let until = Instant::now() + Duration::from_secs(10);
    while t.due().is_some() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(t.due(), None, "the gone writer keeps nothing due");
    t.record(event("copy", Some(3)));
    assert_eq!(t.due(), None, "the log is off: a new event waits for no writer");
    let _ = std::fs::remove_dir_all(&dir);
}
