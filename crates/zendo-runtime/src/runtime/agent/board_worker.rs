//! The journal worker of the message board (ADR 0021, COMP-6): one thread that the runtime owns.
//! It keeps the place in the journal, takes the asks of the board one batch at a time (the
//! first ask that comes, and each ask that came while the last batch ran), and sends the lines of
//! the journal in their order and the answer of each ask with its ticket (TICKET-1), through the
//! sink of the board link (ADR 0043).
use std::sync::mpsc;
use std::time::Instant;

use super::perform_board::Cursor;
use crate::runtime::sink::Sink;
use std::iter;
use std::thread::Builder;
use zendo_core::core::shared::board::BoardNews;
use zendo_core::core::shared::board::Cmd as Ask;

pub(in crate::runtime) struct JournalWorker {
    /// The asks for the thread; none after the exit closed it.
    asks: Option<mpsc::Sender<Ask>>,
    /// The thread did each ask and ended.
    ended: mpsc::Receiver<()>,
    /// The end of the thread came already (WRITE-46).
    done: bool,
}

impl JournalWorker {
    /// The worker on the journal, which tells the messages of the board link into `sink`.
    pub(in crate::runtime) fn start(sink: Sink<BoardNews>) -> Self {
        let tell = move |link| {
            sink.send(link);
        };
        Self::start_with(tell, Cursor::default())
    }

    /// The worker with the `cursor` of a test, which tells the messages of the board link with
    /// `tell`.
    pub(in crate::runtime) fn start_with(
        tell: impl Fn(BoardNews) + Send + 'static,
        mut cursor: Cursor,
    ) -> Self {
        let (asks, waiting) = mpsc::channel();
        let (end, ended) = mpsc::channel();
        let run = move || {
            while let Some(batch) = next_batch(&waiting) {
                cursor.batch(batch).into_iter().for_each(&tell);
            }
            let _ = end.send(());
        };
        // A thread that does not start drops `end`: the exit does not wait for it.
        drop(Builder::new().name("zendo-board".into()).spawn(run));
        Self {
            asks: Some(asks),
            ended,
            done: false,
        }
    }

    /// One more ask, behind the ones that wait.
    pub(in crate::runtime) fn ask(&self, ask: Ask) {
        if let Some(asks) = &self.asks {
            drop(asks.send(ask));
        }
    }

    /// At the exit: the asks that wait are done by `until`, as the quit removes the heartbeat
    /// (BOARD-22, WRITE-7). False when one still runs then.
    pub(in crate::runtime) fn finish(&mut self, until: Instant) -> bool {
        self.close();
        self.done = self.done
            || self
                .ended
                .recv_timeout(until.saturating_duration_since(Instant::now()))
                .is_ok();
        self.done
    }

    /// The notice of the quit: the worker takes no new ask and ends after the asks that wait
    /// (WRITE-46).
    pub(in crate::runtime) fn close(&mut self) {
        drop(self.asks.take());
    }

    /// The asks that wait still run, after the notice of the quit (WRITE-46).
    pub(in crate::runtime) fn running(&mut self) -> bool {
        self.done = self.done || self.ended.try_recv().is_ok();
        !self.done
    }
}

/// The next batch: the first ask, which the thread waits for, and each ask that waits behind it.
/// None: the exit closed the channel, and no ask waits.
fn next_batch(waiting: &mpsc::Receiver<Ask>) -> Option<Vec<Ask>> {
    let first = waiting.recv().ok()?;
    Some(iter::once(first).chain(waiting.try_iter()).collect())
}

#[cfg(test)]
#[path = "board_worker_tests.rs"]
mod tests;
