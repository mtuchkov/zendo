//! The executor: each command starts as a task of its own, and its result comes back into the
//! loop as a message (ASYNC-5, COMMAND-2). The disk is a blocking call and goes to
//! `spawn_blocking` (ASYNC-3).
//!
//! Each function runs the commands of one component and builds the messages of that component.
//! The loop gives the wrapper of the parent, which is the address of the answer (COMP-6).

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use tokio::sync::mpsc::UnboundedSender;
use tokio::task::AbortHandle;

use super::Event;
use super::disk::{Disk, Taken, Written};
use crate::tea_demo::core::file::FileText;
use crate::tea_demo::core::store::{self, Resolution};
use crate::tea_demo::core::{Msg, Save, Seed, Ticket, board, status_bar};
use tokio::{task, time};

pub struct Executor {
    disk: Arc<dyn Disk>,
    seed_delay: Duration,
    events: UnboundedSender<Event>,
    seeds: HashMap<Ticket, AbortHandle>,
    /// The writes of the file that run now. The exit waits for them (WRITE-7).
    writes: Arc<AtomicUsize>,
}

impl Executor {
    pub fn new(disk: Arc<dyn Disk>, seed_delay: Duration, events: UnboundedSender<Event>) -> Self {
        Self {
            disk,
            seed_delay,
            events,
            seeds: HashMap::new(),
            writes: Arc::default(),
        }
    }

    pub fn board(&mut self, cmd: board::Cmd, wrap: fn(board::Msg) -> Msg) {
        match cmd {
            board::Cmd::NewSeed(ticket) => {
                let (events, delay) = (self.events.clone(), self.seed_delay);
                let task = tokio::spawn(async move {
                    // The delay makes the wait visible, so that a second click shows the cancel.
                    time::sleep(delay).await;
                    send(
                        &events,
                        Event::Msg(wrap(board::Msg::Seeded {
                            ticket,
                            seed: new_seed(),
                        })),
                    );
                });
                self.seeds.retain(|_, task| !task.is_finished());
                self.seeds.insert(ticket, task.abort_handle());
            }
            // TICKET-8: the cancel only saves work; the ticket keeps the screen right.
            board::Cmd::Cancel(ticket) => {
                if let Some(task) = self.seeds.remove(&ticket) {
                    task.abort();
                }
            }
        }
    }

    pub fn store(&self, cmd: store::Cmd, wrap: fn(store::Msg) -> Msg) {
        let disk = Arc::clone(&self.disk);
        match cmd {
            store::Cmd::Read(ticket) => self.blocking(move || {
                let result = disk.read().map_err(|e| e.to_string());
                Event::Msg(wrap(store::Msg::Read { ticket, result }))
            }),
            store::Cmd::Resolve(resolution) => {
                self.writing(move || Event::Msg(wrap(resolve(disk.as_ref(), resolution))))
            }
        }
    }

    pub fn status(&self, cmd: status_bar::Cmd, wrap: fn(status_bar::Msg) -> Msg) {
        let status_bar::Cmd::Wait(time) = cmd;
        let events = self.events.clone();
        tokio::spawn(async move {
            time::sleep(time).await;
            send(&events, Event::Msg(wrap(status_bar::Msg::TimeOver)));
        });
    }

    /// The write of the saved state. Its answer is `Event::Saved`, so that the queue learns that
    /// the write ended; `save` knows the messages of its answers.
    pub fn save(&self, save: Save) {
        let disk = Arc::clone(&self.disk);
        self.writing(move || {
            Event::Saved(match disk.write(&save.text, save.base) {
                Ok(Written::Done(hash)) => save.written(hash),
                Ok(Written::Conflict(outside)) => save.conflict(outside),
                Err(error) => save.failed(error.to_string()),
            })
        });
    }

    /// True while a write of the file runs.
    pub fn is_writing(&self) -> bool {
        self.writes.load(Ordering::SeqCst) > 0
    }

    fn blocking(&self, work: impl FnOnce() -> Event + Send + 'static) {
        let events = self.events.clone();
        task::spawn_blocking(move || send(&events, work()));
    }

    /// A blocking call that changes the file. Its answer wakes the loop after the count went
    /// down, so the loop then sees that the write ended.
    fn writing(&self, work: impl FnOnce() -> Event + Send + 'static) {
        let writes = Arc::clone(&self.writes);
        writes.fetch_add(1, Ordering::SeqCst);
        self.blocking(move || {
            let event = work();
            writes.fetch_sub(1, Ordering::SeqCst);
            event
        });
    }
}

/// The choice of the user in a conflict, on the disk.
fn resolve(disk: &dyn Disk, resolution: Resolution) -> store::Msg {
    match resolution {
        Resolution::KeepMine { text, base } => match disk.keep(&text, base) {
            Ok(Written::Done(hash)) => store::Msg::Resolved(Ok(FileText { text, hash })),
            Ok(Written::Conflict(outside)) => store::Msg::Conflict {
                mine: text,
                disk: outside,
            },
            Err(error) => store::Msg::Resolved(Err(error.to_string())),
        },
        Resolution::TakeDisk { mine, base } => match disk.take_disk(&mine, base) {
            Ok(Taken::Done(file)) => store::Msg::Resolved(Ok(file)),
            Ok(Taken::Changed(outside)) => store::Msg::Conflict {
                mine,
                disk: outside,
            },
            Err(error) => store::Msg::Resolved(Err(error.to_string())),
        },
    }
}

fn send(events: &UnboundedSender<Event>, event: Event) {
    // A closed queue means the loop has ended: the answer has nobody to go to.
    let _ = events.send(event);
}

fn new_seed() -> Seed {
    Seed(RandomState::new().hash_one(SystemTime::now()))
}
