//! A program that panics while it holds the terminal as zendo holds it, for the tests of FAIL-8
//! (tests/sessions_term/program_terminal.rs): the alternate screen and the raw mode of
//! `ratatui::init`, the guard `zendo::runtime::terminal::Restore`, and the modes of
//! `zendo::runtime::terminal::terminal_on`, in the order of `main` of zendo. With the
//! argument `thread` another thread panics while the loop waits for it, and the loop would draw and
//! make the file that the third argument names if the program went on (FAIL-9); with `tty` it tells
//! how the writer of the frames writes to the terminal, and panics not; with `writer` the loop
//! panics while the writer of the frames writes frames that fill a terminal that does not read,
//! and makes the file that the next argument names when the terminal is full, before the panic;
//! with `two` two threads panic at the same moment; with `drop` the loop drops its guard while
//! the hook of a panic runs; with `loop` the thread of the loop panics; with `stuck` it panics and
//! the add of its report never returns. A command that panics, and
//! the writes after the stop of a panic, have their program in
//! tests/sessions_term/panic_probe.rs. Without `writer`, the second argument names
//! the file of the reports (FAIL-11). zendo itself has no such switch.
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::{OFlags, fcntl_getfl};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};
use std::{env, fs as std_fs, io, thread};
use zendo::runtime::platform::{frames, tty};
use zendo::runtime::terminal;

/// The frames of the writer: more than a terminal that does not read takes, so that the writer
/// blocks in the middle of a frame, and the loop panics then (S81-1, S81-10).
fn writer_panics(terminal: ratatui::DefaultTerminal, full: Option<String>) -> ! {
    let size = terminal.size().unwrap_or_default();
    // The writer of the frames as zendo starts it, on a terminal of its own.
    drop(terminal);
    let (terminal, out, hold) =
        tty::writer_terminal(&terminal::Restore::given()).expect("the terminal of the writer");
    let mut writer =
        frames::Writer::spawn(terminal, out, (terminal::Restore::given(), hold), |_| {});
    // Each cell has a color of its own: a frame is many writes of the terminal.
    let frame = |n: u16| {
        let area = Rect::new(0, 0, size.width, size.height);
        let mut buffer = Buffer::empty(area);
        for position in area.positions() {
            let color =
                Color::Indexed(u8::try_from((position.x + position.y + n) % 200).unwrap_or(0));
            buffer[position]
                .set_symbol(&(n % 10).to_string())
                .set_fg(color);
        }
        buffer
    };
    for n in 0..60 {
        writer.show(frame(n), None, 0);
        let _ = writer.bytes().write_all(b"\x07");
        thread::sleep(Duration::from_millis(5));
    }
    // The test lets the terminal read when the writer filled it: the panic comes while the writer
    // is blocked in the middle of a frame. A terminal that is not full within 30 s fails the
    // program, and the test with it.
    if let Some(full) = full {
        let until = Instant::now() + Duration::from_secs(30);
        while !terminal_full() {
            assert!(
                Instant::now() < until,
                "the terminal of the writer is not full within 30 s"
            );
            thread::sleep(Duration::from_millis(5));
        }
        let _ = std_fs::write(full, "");
    }
    // The panic ends the program in its hook, which gives the terminal back first: the writer,
    // blocked in the middle of a frame, writes nothing after it (S81-1, FAIL-9).
    panic!("a panic of the loop while the writer writes")
}

/// The terminal takes no more bytes: a write to it would block.
fn terminal_full() -> bool {
    let stdout = io::stdout();
    let mut fds = [PollFd::new(&stdout, PollFlags::OUT)];
    poll(&mut fds, Some(&Timespec::default())).is_ok_and(|ready| ready == 0)
}

/// How the writer of the frames writes to this terminal: its hold, whether the output of its
/// bytes and the output of its frames can block, and whether stdout can (S81-14, S81-35).
fn tell_the_writer() {
    let (terminal, out, hold) =
        tty::writer_terminal(&terminal::Restore::given()).expect("the terminal of the writer");
    let frames = terminal.backend().writer().get_ref().blocks();
    let stdout = fcntl_getfl(io::stdout()).is_ok_and(|flags| !flags.contains(OFlags::NONBLOCK));
    print!(
        "writer: {hold:?}, its output blocks: {}, its frames block: {frames}, stdout blocks: {stdout}\r\n",
        out.blocks()
    );
}

/// Adds `text` to the file `log`; the folder comes when it is missing. The hook of zendo gets
/// `state::add_report`, which has a test of its own.
fn append(log: &Path, text: &str) -> io::Result<()> {
    log.parent().map_or(Ok(()), std_fs::create_dir_all)?;
    let mut file = std_fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)?;
    file.write_all(text.as_bytes())
}

/// Adds the report and tells whether the time limit of the end runs already: the report is
/// written before the limit starts, which counts only the way back and the message (FAIL-9,
/// FAIL-11).
fn add_report_before_the_limit(log: &Path, report: &str) -> io::Result<()> {
    let limit = if terminal::Restore::the_limit_runs() {
        "runs"
    } else {
        "not yet"
    };
    append(log, &format!("{report}the limit of the end: {limit}\n"))
}

/// Begins the add of the report and never ends it, as a write on a file system that gives no
/// answer: the limit of the report ends the program (FAIL-9, FAIL-12).
fn add_report_that_never_returns(log: &Path, _report: &str) -> io::Result<()> {
    let _ = append(log, "the add of the report begins\n");
    loop {
        thread::park();
    }
}

/// A thread is in the hook of its panic.
static IN_THE_HOOK: AtomicBool = AtomicBool::new(false);

/// The loop went on behind the drop of the guard of the terminal: it drew and made its file.
static WENT_ON: AtomicBool = AtomicBool::new(false);

/// The longest hold of the hook of the mode `drop`, and the longest wait of its loop for that
/// hook; the test of the mode waits for the end for both and its own wait
/// (tests/sessions_term/program_terminal.rs, `MOCK_HOLD`).
const HOLD: Duration = Duration::from_secs(30);

/// Adds the report, tells the loop that the hook runs, and holds the hook until the loop waits for
/// the end in the drop of its guard, as it shall, or went on behind it; the file of the reports
/// gets which (FAIL-13). The wait for the loop has the limit `HOLD`.
fn add_report_and_hold(log: &Path, report: &str) -> io::Result<()> {
    let added = append(log, report);
    IN_THE_HOOK.store(true, Ordering::SeqCst);
    let until = Instant::now() + HOLD;
    let the_loop = loop {
        if terminal::Restore::waits_for_the_end() {
            break "waits for the end";
        }
        if WENT_ON.load(Ordering::SeqCst) {
            break "went on";
        }
        if Instant::now() >= until {
            break "neither waits for the end nor went on within its hold";
        }
        thread::sleep(Duration::from_millis(5));
    };
    added.and_then(|()| append(log, &format!("the loop: {the_loop}\n")))
}

/// A thread panics, and the loop waits until the hook of that panic runs: it then drops the
/// guard of the terminal, as the loop of zendo does when it ends at the same moment (FAIL-13).
/// The wait has the limit `HOLD`, as the hold of the hook after it: the test waits for both.
fn panic_while_the_loop_ends() {
    thread::spawn(|| panic!("a panic of a thread for the test of the terminal"));
    let until = Instant::now() + HOLD;
    while !IN_THE_HOOK.load(Ordering::SeqCst) {
        assert!(
            Instant::now() < until,
            "the hook of the panic of the thread does not run within {HOLD:?}"
        );
        thread::sleep(Duration::from_millis(5));
    }
}

/// Two threads panic at the same moment: one ends the program, and the other waits for that end
/// (FAIL-9, FAIL-10).
fn two_panic() {
    let together = Arc::new(Barrier::new(2));
    let threads: Vec<thread::JoinHandle<()>> = (0..2)
        .map(|_| {
            let together = Arc::clone(&together);
            thread::spawn(move || {
                together.wait();
                panic!("a panic of a thread for the test of the terminal")
            })
        })
        .collect();
    for thread in threads {
        thread.join().expect("the panic ends the program first");
    }
}

fn main() {
    let mode = env::args().nth(1).unwrap_or_default();
    if mode == "tty" {
        return tell_the_writer();
    }
    // As `main` of zendo: the end by a panic first, then the place of the reports.
    terminal::Restore::ends_by_panic();
    match (mode.as_str(), env::args().nth(2), env::args().nth(3)) {
        // The writer on a terminal that takes no byte: the end comes at its limit, a short one.
        ("writer", _, Some(log)) => {
            terminal::Restore::reports_in(
                PathBuf::from(log),
                add_report_before_the_limit,
                env!("CARGO_PKG_VERSION"),
            );
            terminal::Restore::ends_within(Duration::from_millis(300));
        }
        ("writer", ..) | (_, None, _) => {}
        // The add of the report never returns: a short limit of the report ends the program,
        // and the end after it has no time of its own. A trace that takes longer than the limit
        // ends the program before the add begins, with the same failure.
        ("stuck", Some(log), _) => {
            terminal::Restore::reports_in(
                PathBuf::from(log),
                add_report_that_never_returns,
                env!("CARGO_PKG_VERSION"),
            );
            terminal::Restore::reports_within(Duration::from_secs(1));
            terminal::Restore::ends_within(Duration::ZERO);
        }
        // The hook holds for up to `HOLD` in the add of the report: the limit of the end counts
        // from the report, so the wait and its words apply.
        ("drop", Some(log), _) => terminal::Restore::reports_in(
            PathBuf::from(log),
            add_report_and_hold,
            env!("CARGO_PKG_VERSION"),
        ),
        (_, Some(log), _) => {
            terminal::Restore::reports_in(PathBuf::from(log), append, env!("CARGO_PKG_VERSION"))
        }
    }
    let terminal = ratatui::init();
    let restore = terminal::Restore::arm();
    terminal::terminal_on();
    match mode.as_str() {
        "writer" => writer_panics(terminal, env::args().nth(2)),
        "loop" | "stuck" => panic!("a panic of the loop for the test of the terminal"),
        "two" => two_panic(),
        "drop" => panic_while_the_loop_ends(),
        _ => thread::spawn(|| panic!("a panic of a thread for the test of the terminal"))
            .join()
            .expect("the panic ends the program first"),
    }
    // The panic ended the program, or ends it now and the drop of the guard waits for that: the
    // loop never comes behind the drop (FAIL-9, FAIL-13).
    drop(restore);
    print!("the loop draws on");
    let _ = io::stdout().flush();
    if let Some(after) = env::args().nth(3) {
        let _ = std_fs::write(after, "written after the panic");
    }
    WENT_ON.store(true, Ordering::SeqCst);
}
