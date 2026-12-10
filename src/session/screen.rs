//! The screen of a terminal, shared by the thread that reads its program and the loop.
use std::sync::Mutex;

use super::pty::Replies;

/// The emulator of a terminal, which the reader thread of its program writes and the loop
/// reads. A program that floods its terminal keeps the reader in a tight loop on the lock, and
/// a lock gives no turn to the thread that waits: the loop would wait for seconds. So the loop
/// says that it waits, and the reader lets it go first (ASYNC-1).
pub(super) struct Shared {
    pub(super) parser: Mutex<vt100::Parser<Replies>>,
    /// The threads other than the reader that wait for the lock now.
    pub(super) waiting: std::sync::atomic::AtomicUsize,
}

impl Shared {
    /// The lock for the loop: the reader gives way to it.
    pub(super) fn lock(&self) -> std::sync::MutexGuard<'_, vt100::Parser<Replies>> {
        use std::sync::atomic::Ordering;
        self.waiting.fetch_add(1, Ordering::SeqCst);
        let parser = self.parser.lock().unwrap_or_else(|e| e.into_inner());
        self.waiting.fetch_sub(1, Ordering::SeqCst);
        parser
    }

    /// The lock for the reader thread, when no other thread waits for it.
    pub(super) fn lock_for_output(&self) -> std::sync::MutexGuard<'_, vt100::Parser<Replies>> {
        while self.waiting.load(std::sync::atomic::Ordering::SeqCst) > 0 {
            std::thread::yield_now();
        }
        self.parser.lock().unwrap_or_else(|e| e.into_inner())
    }
}
