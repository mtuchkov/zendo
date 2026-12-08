//! A program that panics while it holds the terminal as zendo holds it, for the tests of FAIL-8
//! (tests/program_terminal.rs): the alternate screen and the raw mode of `ratatui::init`, the
//! guard `zendo::runtime::terminal::Restore`, and the modes of `zendo::runtime::terminal::terminal_on`, in the order of
//! `main` of zendo. With the argument `thread` another thread panics, and the program goes on
//! and ends as zendo ends; else the thread of the loop panics. zendo itself has no such switch.
use std::io::Write;

fn main() {
    let thread = std::env::args().nth(1).as_deref() == Some("thread");
    let _terminal = ratatui::init();
    let restore = zendo::runtime::terminal::Restore::arm();
    zendo::runtime::terminal::terminal_on();
    assert!(thread, "a panic of the loop for the test of the terminal");
    drop(std::thread::spawn(|| panic!("a panic of a thread for the test of the terminal")).join());
    // The loop still has the screen: it draws on.
    print!("the loop draws on");
    let _ = std::io::stdout().flush();
    std::thread::sleep(std::time::Duration::from_millis(300));
    drop(restore);
}
