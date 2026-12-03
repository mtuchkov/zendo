//! The terminal after a panic (FAIL-8). A panic of the loop gives the terminal back before the
//! failure is printed: the modes that `terminal_on` set go off, then the alternate screen and the
//! raw mode. A panic of another thread leaves the screen to the loop, which still draws: its text
//! is kept, and the end of the program prints it.
use std::sync::Mutex;

use super::modes::terminal_off;

/// What the threads beside the loop said when they panicked.
static OTHERS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Gives the terminal back on each way out of the loop: its end, an error, and a panic.
pub struct Restore;

impl Restore {
    /// After `ratatui::init`, on the thread of the loop: the hook of ratatui, which leaves the
    /// raw mode and the alternate screen and prints, acts for a panic of this thread only, after
    /// the modes of zendo went off.
    pub fn arm() -> Self {
        let (of_loop, leave) = (std::thread::current().id(), std::panic::take_hook());
        std::panic::set_hook(Box::new(move |panic| {
            if std::thread::current().id() == of_loop {
                terminal_off();
                leave(panic);
            } else {
                let thread = std::thread::current();
                let said = format!("the thread {} {panic}", thread.name().unwrap_or("with no name"));
                OTHERS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(said);
            }
        }));
        Self
    }
}

impl Drop for Restore {
    fn drop(&mut self) {
        terminal_off();
        ratatui::restore();
        // The screen of the shell is back: the failures of the other threads show on it.
        for said in std::mem::take(&mut *OTHERS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)) {
            eprintln!("zendo: {said}");
        }
    }
}

/// A seam for the tests of FAIL-8: a panic of the loop, or of another thread, while zendo holds
/// the terminal.
pub fn seam() {
    match std::env::var("ZENDO_TEST_PANIC").as_deref() {
        Ok("loop") => panic!("a panic of the loop for the test of the terminal"),
        Ok("thread") => drop(std::thread::spawn(|| panic!("a panic of a thread for the test of the terminal")).join()),
        _ => {}
    }
}
