use super::{
    Duration, EVERY, Event, Instant, Path, PathBuf, Telemetry, Trigger, Utc, line, log, read,
};
use crate::keys::Pane;
use std::sync::{Arc, Mutex, mpsc};
use std::{env, fs, io};
use zendo_test_support::test_folder;
use zendo_test_support::testing;
use zendo_test_support::testing::waits;

/// A data folder of one test, empty: what an interrupted earlier run left is removed.
fn data(name: &str) -> PathBuf {
    let d = test_folder::own(
        env::temp_dir().join(format!("zendo-telemetry-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&d);
    d
}

/// An event of `action` of the read pane, with a wait of `ms`.
fn event(action: &'static str, ms: Option<u64>) -> Event {
    Event {
        at: Utc::now(),
        pane: Pane::Read,
        action,
        trigger: Trigger::Key,
        wait: ms.map(Duration::from_millis),
    }
}

/// The exit of the log, then the end of the writes that it began: the test waits for them up to
/// `WITHIN`, far above the second that the exit waits (TELEM-9), so that a loaded machine does not
/// lose a write that the exit gave to the writer.
fn finish(t: &mut Telemetry) {
    t.finish();
    if let Some(w) = t.writer.as_mut() {
        w.settle(Instant::now() + waits::WITHIN);
    }
}

fn names(dir: &Path) -> Vec<String> {
    let mut n: Vec<String> = fs::read_dir(dir)
        .map(|d| {
            d.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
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
    finish(&mut t);
    assert_eq!(
        names(&dir),
        ["telemetry"],
        "nothing else in the data folder"
    );
    assert_eq!(t.dir(), Some(dir.join("telemetry").as_path()));
    assert_eq!(read(&dir).len(), 2);
    let _ = fs::remove_dir_all(&dir);
}

// TELEM-5: the events stay in memory and a thread of their own writes them: a write that does not
// return does not delay the next event, the tick or the exit.
#[test]
fn a_slow_write_does_not_delay_the_screen() {
    let (hold_tx, hold) = mpsc::channel::<()>();
    let hold = Arc::new(Mutex::new(hold));
    // The bound on the time of a run: the first of three runs within it counts.
    testing::within_three_runs_now(|| {
        let hold = Arc::clone(&hold);
        let mut t = Telemetry::writing(&data("slow"), 1, move |_, _| {
            let _ = hold.lock().unwrap().recv();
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
        testing::over(
            "the writes held the events",
            begin.elapsed(),
            Duration::from_secs(3),
        )
    });
    drop(hold_tx);
}

// TELEM-6, TELEM-7: one line of JSON for each event, with the time, the version, the system and the
// process; nothing of the user; no time for an event without one.
#[test]
fn an_event_is_one_line_of_json() {
    let out = line(&event("add_to_chat", Some(12)), 4711, "1.2.3");
    assert!(!out.contains('\n'), "{out}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("JSON");
    let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "action", "at", "os", "pane", "pid", "trigger", "wait_ms", "zendo"
        ],
        "{out}"
    );
    assert_eq!(
        (
            v["pane"].as_str(),
            v["action"].as_str(),
            v["trigger"].as_str(),
            v["wait_ms"].as_u64(),
            v["pid"].as_u64()
        ),
        (
            Some("read"),
            Some("add_to_chat"),
            Some("key"),
            Some(12),
            Some(4711)
        )
    );
    assert_eq!(
        v["zendo"].as_str(),
        Some("1.2.3"),
        "the version that the root gives"
    );
    assert!(
        !out.contains('/') && !out.contains(&env::var("USER").unwrap_or_else(|_| "\u{0}".into())),
        "no path and no user name: {out}"
    );
    let none: serde_json::Value =
        serde_json::from_str(&line(&event("send", None), 1, "1.2.3")).unwrap();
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
    finish(&mut t);
    assert_eq!(read(&dir).len(), 1);
    t.tick(t0 + Duration::from_secs(40));
    finish(&mut t);
    assert_eq!(
        names(&dir.join("telemetry")).len(),
        1,
        "no event, no new file"
    );
    let _ = fs::remove_dir_all(&dir);
}

// TELEM-9: the exit writes the waiting events.
#[test]
fn the_exit_writes_the_events() {
    let dir = data("exit");
    let mut t = Telemetry::start(&dir, 1);
    t.record(event("open", None));
    finish(&mut t);
    assert_eq!(read(&dir).len(), 1);
    let _ = fs::remove_dir_all(&dir);
}

// TELEM-10: each process writes only files of its own.
#[test]
fn two_processes_write_two_files() {
    let dir = data("two");
    let (mut a, mut b) = (Telemetry::start(&dir, 11), Telemetry::start(&dir, 12));
    a.record(event("copy", Some(1)));
    b.record(event("copy", Some(1)));
    finish(&mut a);
    finish(&mut b);
    let files = names(&dir.join("telemetry"));
    assert_eq!(files.len(), 2, "{files:?}");
    for f in &files {
        let pid: u64 = f
            .split('-')
            .nth(1)
            .and_then(|p| p.parse().ok())
            .expect("the process id in the name");
        let text = fs::read_to_string(dir.join("telemetry").join(f)).unwrap();
        let v: serde_json::Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
        assert_eq!(
            v["pid"].as_u64(),
            Some(pid),
            "{f}: the events of its process"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

// TELEM-11: a write that fails says nothing and keeps the events for the next write.
#[test]
fn a_failed_write_keeps_the_events() {
    let dir = data("fail");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("telemetry"), "a file where the folder goes").unwrap();
    let mut t = Telemetry::start(&dir, 1);
    let t0 = Instant::now();
    t.record(event("copy", Some(2)));
    t.tick(t0 + EVERY);
    finish(&mut t);
    assert!(read(&dir).is_empty(), "the write failed");
    fs::remove_file(dir.join("telemetry")).unwrap();
    t.record(event("copy", Some(3)));
    finish(&mut t);
    assert_eq!(read(&dir).len(), 2, "the next write has the kept events");
    let _ = fs::remove_dir_all(&dir);
}

// TELEM-12: off (`stats = false`): no event and no file.
#[test]
fn off_records_nothing_and_writes_nothing() {
    let mut t = Telemetry::default();
    t.record(event("copy", Some(2)));
    t.tick(Instant::now() + EVERY);
    finish(&mut t);
    assert!(t.waiting().is_empty());
    assert!(t.dir().is_none());
}

// TELEM-14: the folders of the summaries of earlier versions go at the start.
#[test]
fn the_old_summaries_go_at_the_start() {
    let dir = data("old");
    for f in [
        "usage/2026-11-14-1.toml",
        "responsiveness/2026-11-19-1.toml",
        "fonts-named.txt",
    ] {
        fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
        fs::write(dir.join(f), "x").unwrap();
    }
    let _t = Telemetry::start(&dir, 1);
    assert_eq!(names(&dir), ["fonts-named.txt"], "only the summaries go");
    let _ = fs::remove_dir_all(&dir);
}

// BUDGET-7, TELEM-6, FRAME-8: a record of a measurement is one event of the log, with the fields of
// each event and a field that names its kind; an off log keeps none.
#[test]
fn a_measurement_is_one_event_with_its_kind() {
    let dir = data("measure");
    let mut t = Telemetry::start(&dir, 9);
    t.measure(serde_json::json!({ "kind": "slow_frame_write", "frame": 3, "micros": 120_000 }));
    t.record(event("copy", Some(2)));
    finish(&mut t);
    let lines = read(&dir);
    let measured = lines
        .iter()
        .find(|line| line["kind"] == "slow_frame_write")
        .expect("the record");
    assert_eq!(
        (
            measured["frame"].as_u64(),
            measured["micros"].as_u64(),
            measured["pid"].as_u64()
        ),
        (Some(3), Some(120_000), Some(9))
    );
    assert!(
        measured["at"].is_string() && measured["zendo"].is_string() && measured["os"].is_string(),
        "{measured}"
    );
    assert_eq!(lines.len(), 2);
    let mut off = Telemetry::default();
    off.measure(serde_json::json!({ "kind": "slow_frame_write" }));
    assert!(off.measured.is_empty());
    let _ = fs::remove_dir_all(&dir);
}

// TELEM-8, ASYNC-1 (8.5): the log tells when its events are due to the writer, so that the loop
// wakes only then: none while nothing waits, the interval after the last write while events wait.
#[test]
fn the_log_tells_when_its_events_are_due() {
    let dir = data("due");
    let before = Instant::now();
    let mut t = Telemetry::start(&dir, 3);
    assert_eq!(t.due(), None, "nothing waits");
    t.record(event("copy", Some(5)));
    let after = Instant::now();
    let due = t.due().expect("the event is due");
    assert!(
        before + EVERY <= due && due <= after + EVERY,
        "one interval after the start of the log"
    );
    t.tick(due);
    waits::wait_until("the event went to the writer, and its write ended", || {
        t.due().is_none()
    });
    let _ = fs::remove_dir_all(&dir);
}

// TELEM-8, TELEM-11 (S81-50): a write that runs or failed keeps the log due, so that a loop that
// wakes for the log only at `due` writes the kept events again before the next event or the exit.
#[test]
fn a_failed_write_stays_due() {
    let dir = data("due-failed");
    let (tried, tries) = mpsc::channel();
    let mut t = Telemetry::writing(&dir, 4, move |_, _| {
        let _ = tried.send(());
        Err(io::Error::other("no room"))
    });
    let t0 = Instant::now();
    t.record(event("copy", Some(2)));
    t.tick(t0 + EVERY);
    assert!(t.due().is_some(), "a write runs");
    tries.recv_timeout(waits::WITHIN).expect("the write ran");
    // The test takes the answer of the failed write, as a later `due` or `tick` does.
    t.writer
        .as_mut()
        .expect("the log is on")
        .settle(Instant::now() + waits::WITHIN);
    assert!(
        t.writer.as_ref().is_some_and(log::Writer::lost),
        "the writer answered that the write failed"
    );
    assert!(t.due().is_some(), "the write failed: its events wait");
    let again = t.due().unwrap_or(t0) + EVERY;
    t.tick(again);
    tries
        .recv_timeout(waits::WITHIN)
        .expect("the kept events went to the writer again");
    let _ = fs::remove_dir_all(&dir);
}

// TELEM-8, ASYNC-1 (S81-55): a write that stays open longer than the interval keeps the log due
// at the next time of the interval after now, never in the past: the loop that waits for it does
// not wake again at once.
#[test]
fn a_write_that_hangs_is_due_in_the_future() {
    let dir = data("due-hangs");
    let (hold_tx, hold) = mpsc::channel::<()>();
    let mut t = Telemetry::writing(&dir, 5, move |_, _| {
        let _ = hold.recv();
        Ok(())
    })
    .every(Duration::from_millis(100));
    // The last write went ten seconds ago: one interval after it is long past.
    t.sent = Instant::now()
        .checked_sub(Duration::from_secs(10))
        .expect("the clock runs for ten seconds");
    t.record(event("copy", Some(2)));
    t.tick(t.sent + Duration::from_millis(100));
    assert!(
        t.sent + Duration::from_millis(100) < Instant::now(),
        "one interval after the write is in the past"
    );
    let asked = Instant::now();
    let due = t.due().expect("the open write keeps the log due");
    assert!(
        due >= asked,
        "due {:?} before the ask",
        asked.saturating_duration_since(due)
    );
    drop(hold_tx);
    let _ = fs::remove_dir_all(&dir);
}

// TELEM-8, ASYNC-1 (S81-55): a writer whose thread is gone makes the log due no more.
#[test]
fn a_gone_writer_is_not_due() {
    let dir = data("due-gone");
    let mut t = Telemetry::writing(&dir, 6, |_, _| panic!("the writer goes"));
    let t0 = Instant::now();
    t.record(event("copy", Some(2)));
    t.tick(t0 + EVERY);
    waits::wait_until("the gone writer keeps nothing due", || t.due().is_none());
    t.record(event("copy", Some(3)));
    assert_eq!(
        t.due(),
        None,
        "the log is off: a new event waits for no writer"
    );
    let _ = fs::remove_dir_all(&dir);
}
