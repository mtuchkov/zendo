//! The sources of the subscriptions (chapter 10 of the zendo book). After each cycle, the loop
//! gives the list of the core; a new subscription starts its source, a subscription that is gone
//! stops it, and one that stays is not touched (SUB-2). The runtime keeps the sources (SUB-8).

use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};

use tokio::sync::mpsc::UnboundedSender;

use super::Event;
use super::watch::Watch;
use crate::tea_demo::core::{Msg, Sub, store};
use std::thread;

pub struct Sources {
    sender: UnboundedSender<Event>,
    /// The service behind `store::Sub::File`; a test that watches nothing gives none.
    watch: Option<Arc<dyn Watch>>,
    /// The watch of the file: dropping it ends the watch. A watch that did not start stays here
    /// too, so that it is not tried again with each cycle.
    file: Option<Sender<()>>,
}

impl Sources {
    pub fn new(sender: UnboundedSender<Event>, watch: Option<Arc<dyn Watch>>) -> Self {
        Self {
            sender,
            watch,
            file: None,
        }
    }

    /// Each source builds the messages of the component that declared it; the wrapper of the
    /// parent is the address (SUB-5).
    pub fn sync(&mut self, wanted: &[Sub]) {
        let wants_file = wanted.contains(&Sub::Store(store::Sub::File));
        match (wants_file, &self.file, &self.watch) {
            (true, None, Some(watch)) => {
                self.file = Some(start(Arc::clone(watch), self.sender.clone(), Msg::Store))
            }
            (false, Some(_), _) => self.file = None,
            _ => {}
        }
    }
}

/// A thread of its own starts the watch, keeps it, and ends it when the loop drops `stop`. The
/// start and the end can wait for the system, and the loop waits for neither (ASYNC-1, ASYNC-3).
/// A watch that does not start is a failure for the core (MSG-7).
fn start(
    watch: Arc<dyn Watch>,
    events: UnboundedSender<Event>,
    wrap: fn(store::Msg) -> Msg,
) -> Sender<()> {
    let (stop, stopped) = channel::<()>();
    thread::spawn(move || {
        // A closed queue means the loop has ended; nothing listens any more.
        let tell = {
            let events = events.clone();
            Box::new(move |msg| _ = events.send(Event::Msg(wrap(msg))))
        };
        match watch.start(tell) {
            // Nothing is ever sent: `recv` ends when `stop` is dropped.
            Ok(_running) => _ = stopped.recv(),
            Err(error) => _ = events.send(Event::Msg(wrap(store::Msg::WatchFailed(error)))),
        }
    });
    stop
}

#[cfg(test)]
#[path = "sources_tests.rs"]
mod tests;
