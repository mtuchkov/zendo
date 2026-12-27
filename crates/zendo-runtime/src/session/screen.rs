//! The screen of a terminal, shared by the thread that reads its program, the loop and the looks.
use std::sync::{Mutex, MutexGuard, atomic};

use super::output::Recorder;
use std::sync::atomic::AtomicUsize;
use std::thread;

/// The emulator of a terminal, which the reader thread of its program writes and the loop and
/// the looks of its teller read. A program that floods its terminal keeps the reader in a tight
/// loop on the lock, and a lock gives no turn to the thread that waits: the other thread would
/// wait for seconds. So each thread other than the reader says that it waits, and the reader lets
/// it go first (ASYNC-1).
pub(super) struct Shared {
    pub(super) parser: Mutex<vt100::Parser<Replies>>,
    /// The threads other than the reader that wait for the lock now.
    pub(super) waiting: AtomicUsize,
}

impl Shared {
    /// The lock for each thread other than the reader (the loop, the looks): the reader gives way
    /// to it.
    pub(super) fn lock(&self) -> MutexGuard<'_, vt100::Parser<Replies>> {
        use std::sync::atomic::Ordering;
        self.waiting.fetch_add(1, Ordering::SeqCst);
        let parser = self.parser.lock().unwrap();
        self.waiting.fetch_sub(1, Ordering::SeqCst);
        parser
    }

    /// The lock for the reader thread only, when no other thread waits for it. Another thread that
    /// took it would not say that it waits, and could wait for seconds behind a flood.
    pub(super) fn lock_for_output(&self) -> MutexGuard<'_, vt100::Parser<Replies>> {
        while self.waiting.load(atomic::Ordering::SeqCst) > 0 {
            thread::yield_now();
        }
        self.parser.lock().unwrap()
    }
}

/// The text that the program printed and the terminal still holds: the rows of its scrollback
/// (`SCROLLBACK` of `pty`), then the rows of its screen, each wrapped row joined to the next one.
/// A line that scrolled off the screen is in it; the view of the user stays where it was.
pub(super) fn printed(screen: &mut vt100::Screen) -> String {
    let (kept, (height, width)) = (screen.scrollback(), screen.size());
    let mut rows: Vec<(String, bool)> = (1..=screen.scrollback_len())
        .rev()
        .map(|offset| {
            screen.set_scrollback(offset);
            (
                screen.rows(0, width.get()).next().unwrap_or_default(),
                screen.row_wrapped(0),
            )
        })
        .collect();
    screen.set_scrollback(0);
    rows.extend(
        screen
            .rows(0, width.get())
            .zip(0..height.get())
            .map(|(row, r)| (row, screen.row_wrapped(r))),
    );
    screen.set_scrollback(kept);
    let text: String = rows
        .into_iter()
        .map(|(row, wrapped)| {
            if wrapped {
                row
            } else {
                format!("{}\n", row.trim_end())
            }
        })
        .collect();
    text.trim_end().to_string()
}

/// Answers to the queries of the program: the cursor position and the device attributes; and the
/// result of the last command of a shell (TERM-23).
#[derive(Default)]
pub struct Replies(pub(super) Vec<u8>, pub(super) Recorder);

impl vt100::Callbacks for Replies {
    fn unhandled_csi(
        &mut self,
        screen: &mut vt100::Screen,
        i1: Option<u8>,
        _i2: Option<u8>,
        params: &[&[u16]],
        c: char,
    ) {
        match (i1, c, params.first().and_then(|p| p.first())) {
            (None, 'n', Some(6)) => {
                let (row, col) = screen.cursor_position();
                self.0
                    .extend(format!("\x1b[{};{}R", row + 1, col + 1).bytes());
            }
            (None, 'n', Some(5)) => self.0.extend(b"\x1b[0n"),
            (None, 'c', None | Some(0)) => self.0.extend(b"\x1b[?62;22c"),
            _ => {}
        }
    }
}

#[cfg(test)]
#[path = "screen_tests.rs"]
mod tests;
