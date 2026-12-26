//! The work of the services at their times (TELEM-8, FRAME-10, ASYNC-1): the loop wakes for it
//! only when one is due, not at an interval.
use super::super::route::{Route, Serve};
use super::Executor;
use crate::runtime::platform::digest;
use std::time::Instant;

impl<R: Route> Executor<R> {
    /// The time of the next work of the services that write at their times: the log of the
    /// actions when its records are due, and the end of the minute of the digest of the frame
    /// writes, while the minute has writes. None: nothing waits.
    pub fn due(&self) -> Option<Instant> {
        let log = self.services.borrow_mut().due();
        let minute =
            self.minutes.borrow().ends().map(|end| {
                Instant::now() + (end - chrono::Utc::now()).to_std().unwrap_or_default()
            });
        log.into_iter().chain(minute).min()
    }

    /// The work that is due: the digest of a minute that ended goes to the log, and the log goes
    /// to its writer when its time came (TELEM-8, FRAME-10).
    pub fn housekeep(&self) {
        let ended = self
            .minutes
            .borrow_mut()
            .tick(digest::minute_of(chrono::Utc::now()));
        ended.into_iter().for_each(|record| self.measure(record));
        self.services.borrow_mut().tick(Instant::now());
    }
}
