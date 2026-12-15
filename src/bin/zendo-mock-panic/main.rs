//! A program that panics while it holds the terminal as zendo holds it, for the tests of FAIL-8
//! (tests/sessions_term/program_terminal.rs): the alternate screen and the raw mode of
//! `ratatui::init`, the guard `zendo::runtime::terminal::Restore`, and the modes of
//! `zendo::runtime::terminal::terminal_on`, in the order of `main` of zendo. With the argument
//! `thread` another thread panics, and the program goes on and ends as zendo ends; with `tty` it
//! tells how the writer of the frames writes to the terminal, and panics not; with `writer`
//! the loop panics while the writer of the frames writes frames that fill a terminal that does
//! not read, and makes the file that the next argument names when the terminal is full, before
//! the panic; else the thread of the loop panics. zendo itself has no such switch.
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::{OFlags, fcntl_getfl};
use std::io::Write;
use std::panic::AssertUnwindSafe;
use std::time::{Duration, Instant};
use std::{env, fs as std_fs, io, panic, process, thread};
use zendo::runtime::{frames, terminal, tty};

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
    let panicked = panic::catch_unwind(AssertUnwindSafe(|| {
        panic!("a panic of the loop while the writer writes")
    }));
    // The writer has a frame to write after the panic: none may come (S81-1). The end of the
    // writer waits for its thread, which took each frame that waited, so a frame that it would
    // write is written before the program ends.
    writer.show(frame(60), None, 0);
    drop((writer, panicked));
    process::exit(101);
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

fn main() {
    let mode = env::args().nth(1).unwrap_or_default();
    if mode == "tty" {
        return tell_the_writer();
    }
    let terminal = ratatui::init();
    let restore = terminal::Restore::arm();
    terminal::terminal_on();
    if mode == "writer" {
        writer_panics(terminal, env::args().nth(2));
    }
    assert!(
        mode == "thread",
        "a panic of the loop for the test of the terminal"
    );
    drop(thread::spawn(|| panic!("a panic of a thread for the test of the terminal")).join());
    // The loop still has the screen: it draws on.
    print!("the loop draws on");
    let _ = io::stdout().flush();
    thread::sleep(Duration::from_millis(300));
    drop(restore);
}
