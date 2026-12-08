//! A program that panics while it holds the terminal as zendo holds it, for the tests of FAIL-8
//! (tests/program_terminal.rs): the alternate screen and the raw mode of `ratatui::init`, the
//! guard `zendo::runtime::terminal::Restore`, and the modes of
//! `zendo::runtime::terminal::terminal_on`, in the order of `main` of zendo. With the argument
//! `thread` another thread panics, and the program goes on and ends as zendo ends; with `writer`
//! the loop panics while the writer of the frames writes a slow frame and a newer one waits; else
//! the thread of the loop panics. zendo itself has no such switch.
use std::io::Write;

/// The bytes between frames: the first block takes a second, as a terminal that blocks, longer
/// than the way back waits for it.
struct Slow(bool);

impl Write for Slow {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if !std::mem::replace(&mut self.0, true) {
            std::thread::sleep(std::time::Duration::from_millis(1000));
        }
        std::io::stdout().write(bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        std::io::stdout().flush()
    }
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    let terminal = ratatui::init();
    let restore = zendo::runtime::terminal::Restore::arm();
    zendo::runtime::terminal::terminal_on();
    if mode == "writer" {
        let size = terminal.size().unwrap_or_default();
        let mut writer = zendo::runtime::frames::Writer::spawn(terminal, Slow(false), zendo::runtime::terminal::Restore::given(), |_| {});
        let frame = |text: &str| {
            let mut buffer = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, size.width, size.height));
            buffer.set_string(0, 0, text, ratatui::style::Style::default());
            buffer
        };
        writer.show(frame("11111111111111111111"), None, false);
        let mut bytes = writer.bytes();
        let _ = bytes.write_all(b"\x07");
        std::thread::sleep(std::time::Duration::from_millis(50));
        writer.show(frame("22222222222222222222"), None, false);
        // The writer has time to write after the panic: it must not (S81-1).
        let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| panic!("a panic of the loop while the writer writes")));
        std::thread::sleep(std::time::Duration::from_millis(1500));
        drop((writer, panicked));
        std::process::exit(101);
    }
    assert!(mode == "thread", "a panic of the loop for the test of the terminal");
    drop(std::thread::spawn(|| panic!("a panic of a thread for the test of the terminal")).join());
    // The loop still has the screen: it draws on.
    print!("the loop draws on");
    let _ = std::io::stdout().flush();
    std::thread::sleep(std::time::Duration::from_millis(300));
    drop(restore);
}
