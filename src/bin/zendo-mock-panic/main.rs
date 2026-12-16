//! A program that panics while it holds the terminal as zendo holds it, for the tests of FAIL-8
//! (tests/sessions_term/program_terminal.rs): the alternate screen and the raw mode of
//! `ratatui::init`, the guard `zendo::runtime::terminal::Restore`, and the modes of
//! `zendo::runtime::terminal::terminal_on`, in the order of `main` of zendo. With the argument
//! `thread` another thread panics while the loop waits for it, and the loop would draw and make
//! the file that the third argument names if the program went on (FAIL-9); with `tty` it tells
//! how the writer of the frames writes to the terminal, and panics not; with `writer` the loop
//! panics while the writer of the frames writes frames that fill a terminal that does not read,
//! and makes the file that the next argument names when the terminal is full, before the panic;
//! with `ordered` and `plain` the executor of zendo performs a command that panics, in the lane
//! of the commands in order or on a thread of its own; with `two` two threads panic at the same
//! moment; with `drop` the loop drops its guard while the hook of a panic runs; with `stopped`
//! nothing panics, and the program tries each write and a command after the stop of a panic;
//! with `loop` the thread of the loop panics. Without `writer`, the second argument names
//! the file of the reports (FAIL-11). zendo itself has no such switch.
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::{OFlags, fcntl_getfl};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Barrier, OnceLock};
use std::time::{Duration, Instant};
use std::{env, fs as std_fs, io, thread};
use tokio::sync::mpsc;
use zendo::atomic;
use zendo::core::app::{Cmd, Msg};
use zendo::core::tips;
use zendo::runtime::perform::Context;
use zendo::runtime::{Executor, frames, terminal, tty};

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

/// Adds `report` to the file `log` of the reports, as zendo does (FAIL-11). It runs in the hook
/// of the panic, after the stop: it then tries a write of the file `note.md` beside the folder of
/// the log, as a thread that goes on would, and adds what the write answered (FAIL-9).
fn add_report(log: &Path, report: &str) -> io::Result<()> {
    append(log, report)?;
    let dir = log.parent().and_then(Path::parent).unwrap_or(log);
    let tried = atomic::lock(&dir.join(".zendo/locks"), &dir.join("note.md"))
        .and_then(|locked| locked.write(None, b"written after the panic"));
    append(log, &format!("a write after the panic: {tried:?}\n"))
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

/// A command that panics, as a defect in `perform` does.
fn bomb(_: Cmd, _: &Context) -> Vec<Msg> {
    panic!("a panic of a command for the test of the terminal")
}

/// The executor of zendo performs a command that panics: with `ordered` in the lane of the
/// commands in order, else on a thread of its own. The loop waits and would go on (FAIL-9).
fn command_panics(mode: &str) {
    let (results, _answers) = mpsc::unbounded_channel();
    let executor = Executor::start_with(bomb, Context::new(PathBuf::new()), results);
    executor.run(match mode {
        "ordered" => Cmd::LoadState {
            root: PathBuf::new(),
        },
        _ => Cmd::Tips {
            ask: tips::Cmd::Load(PathBuf::new()),
            layers: Default::default(),
        },
    });
    // The loop of zendo waits for its next message here; the panic ends the program first.
    thread::park_timeout(Duration::from_secs(30));
}

/// The file that `marks` makes: a command was performed.
static PERFORMED: OnceLock<PathBuf> = OnceLock::new();

/// A command that makes the file `PERFORMED`, as a write of a command would.
fn marks(_: Cmd, _: &Context) -> Vec<Msg> {
    if let Some(file) = PERFORMED.get() {
        let _ = std_fs::write(file, "a command was performed");
    }
    Vec::new()
}

/// After the stop of a panic (FAIL-9), with no panic and no terminal: each way of
/// `zendo::atomic` to change the file `note.md` of `dir`, and a command in order and a command on
/// its own thread of the executor of zendo. Prints what each write answered; the executor is at
/// its end before, so a command that it would perform has made its file.
fn after_the_stop(dir: &Path) {
    let (locks, note) = (dir.join(".zendo/locks"), dir.join("note.md"));
    let _ = PERFORMED.set(dir.join("performed"));
    let held = atomic::lock(&locks, &note).expect("the lock of the note, before the stop");
    atomic::stop();
    let (results, mut answers) = mpsc::unbounded_channel();
    let mut executor = Executor::start_with(marks, Context::new(dir.to_path_buf()), results);
    executor.run(Cmd::LoadState {
        root: PathBuf::new(),
    });
    executor.run(Cmd::Tips {
        ask: tips::Cmd::Load(PathBuf::new()),
        layers: Default::default(),
    });
    executor.finish(Duration::from_secs(10));
    // Each thread of a command holds a sender of the answers until its end: when the last one
    // went, a command on a thread of its own that was performed has made its file.
    drop(executor);
    while answers.blocking_recv().is_some() {}
    let tries = [
        ("locked write", held.write(None, b"new")),
        ("keep beside", held.keep_beside(b"new")),
        ("choose backup", held.choose_backup()),
        ("choose file", held.choose_file()),
        ("alive", atomic::alive()),
    ];
    drop(held);
    let lock = atomic::lock(&locks, &note).map(drop);
    for (name, tried) in tries.into_iter().chain([("lock", lock)]) {
        println!("{name}: {tried:?}");
    }
}

/// A thread is in the hook of its panic.
static IN_THE_HOOK: AtomicBool = AtomicBool::new(false);

/// The loop went on behind the drop of the guard of the terminal.
static WENT_ON: AtomicBool = AtomicBool::new(false);

/// Adds the report, tells the loop that the hook runs, and gives the loop half a second to go on
/// behind the drop of its guard: a loop that waits for the end, as it shall, does not. The wait
/// never fails a good run; on a very busy machine it can miss a loop that goes on.
fn add_report_and_hold(log: &Path, report: &str) -> io::Result<()> {
    let added = append(log, report);
    IN_THE_HOOK.store(true, Ordering::SeqCst);
    let until = Instant::now() + Duration::from_millis(500);
    while !WENT_ON.load(Ordering::SeqCst) && Instant::now() < until {
        thread::sleep(Duration::from_millis(5));
    }
    added
}

/// A thread panics, and the loop waits until the hook of that panic runs: it then drops the
/// guard of the terminal, as the loop of zendo does when it ends at the same moment (FAIL-13).
fn panic_while_the_loop_ends() {
    thread::spawn(|| panic!("a panic of a thread for the test of the terminal"));
    let until = Instant::now() + Duration::from_secs(30);
    while !IN_THE_HOOK.load(Ordering::SeqCst) && Instant::now() < until {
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
    if mode == "stopped" {
        return after_the_stop(Path::new(&env::args().nth(2).unwrap_or_default()));
    }
    // As `main` of zendo: the end by a panic first, then the place of the reports.
    terminal::Restore::ends_by_panic();
    match (mode.as_str(), env::args().nth(2), env::args().nth(3)) {
        // The writer on a terminal that takes no byte: the end comes at its limit, a short one.
        ("writer", _, Some(log)) => {
            terminal::Restore::reports_in(PathBuf::from(log), append);
            terminal::Restore::ends_within(Duration::from_millis(300));
        }
        ("writer", ..) | (_, None, _) => {}
        ("drop", Some(log), _) => {
            terminal::Restore::reports_in(PathBuf::from(log), add_report_and_hold)
        }
        (_, Some(log), _) => terminal::Restore::reports_in(PathBuf::from(log), add_report),
    }
    let terminal = ratatui::init();
    let restore = terminal::Restore::arm();
    terminal::terminal_on();
    match mode.as_str() {
        "writer" => writer_panics(terminal, env::args().nth(2)),
        "loop" => panic!("a panic of the loop for the test of the terminal"),
        "ordered" | "plain" => command_panics(&mode),
        "two" => two_panic(),
        "drop" => panic_while_the_loop_ends(),
        _ => thread::spawn(|| panic!("a panic of a thread for the test of the terminal"))
            .join()
            .expect("the panic ends the program first"),
    }
    // The panic ended the program, or ends it now and the drop of the guard waits for that: the
    // loop never comes behind the drop (FAIL-9, FAIL-13).
    drop(restore);
    WENT_ON.store(true, Ordering::SeqCst);
    print!("the loop draws on");
    let _ = io::stdout().flush();
    if let Some(after) = env::args().nth(3) {
        let _ = std_fs::write(after, "written after the panic");
    }
}
