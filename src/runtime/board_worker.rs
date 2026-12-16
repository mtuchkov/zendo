//! The journal worker of the message board (ADR 0021, COMP-6): one thread that the runtime owns.
//! It keeps the place in the journal, takes the asks of the board one batch at a time (the
//! first ask that comes, and each ask that came while the last batch ran), and sends the lines of
//! the journal in their order and the answer of each ask with its ticket (TICKET-1), through the
//! sink of the board link (ADR 0043).
use std::sync::mpsc;
use std::time::Instant;

use tokio::sync::mpsc::UnboundedSender;

use super::perform_board::Cursor;
use super::sink::Sink;
use crate::core::app::Msg;
use crate::core::board_link::{Cmd as Ask, Msg as Link};
use std::iter;
use std::thread::Builder;

pub(super) struct JournalWorker {
    /// The asks for the thread; none after the exit closed it.
    asks: Option<mpsc::Sender<Ask>>,
    /// The thread did each ask and ended.
    ended: mpsc::Receiver<()>,
}

impl JournalWorker {
    /// The worker on the journal, which tells the messages of the board link into `sink`, and
    /// the failure of a batch that panicked into the queue `guard` (COMMAND-10).
    pub(super) fn start(sink: Sink<Link>, guard: UnboundedSender<Msg>) -> Self {
        let tell = move |link| {
            sink.send(link);
        };
        Self::start_with(
            tell,
            move |failure| drop(guard.send(failure)),
            Cursor::default(),
        )
    }

    /// The worker with the `cursor` of a test, which tells the messages of the board link with
    /// `tell` and the failure of the guard with `fail`, after the messages of its batch.
    pub(super) fn start_with(
        tell: impl Fn(Link) + Send + 'static,
        fail: impl Fn(Msg) + Send + 'static,
        mut cursor: Cursor,
    ) -> Self {
        let (asks, waiting) = mpsc::channel();
        let (end, ended) = mpsc::channel();
        let run = move || {
            while let Some(batch) = next_batch(&waiting) {
                let (links, failure) = cursor.batch(batch);
                links.into_iter().for_each(&tell);
                failure.into_iter().for_each(&fail);
            }
            let _ = end.send(());
        };
        // A thread that does not start drops `end`: the exit does not wait for it.
        drop(Builder::new().name("zendo-board".into()).spawn(run));
        Self {
            asks: Some(asks),
            ended,
        }
    }

    /// One more ask, behind the ones that wait.
    pub(super) fn ask(&self, ask: Ask) {
        if let Some(asks) = &self.asks {
            drop(asks.send(ask));
        }
    }

    /// At the exit: the asks that wait are done by `until`, as the quit removes the heartbeat
    /// (BOARD-22, WRITE-7). False when one still runs then.
    pub(super) fn finish(&mut self, until: Instant) -> bool {
        drop(self.asks.take());
        self.ended
            .recv_timeout(until.saturating_duration_since(Instant::now()))
            .is_ok()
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
