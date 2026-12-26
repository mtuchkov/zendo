//! The sources of the program, which the driver of the tests steps itself: it has no source
//! threads. A tick takes what the find service and the terminals have, scans the process tree
//! when it is due and looks at the board; a test asks for a look at the disk, a scan, or the
//! messages of the inbox when it wants them.
use super::Driver;
use crate::core::app::query;
use crate::core::app::{Msg, sub};
use crate::core::shared::library_io;
use crate::core::{agent, app};
use crate::runtime::agent::sources_polled;
use crate::runtime::platform::disk_look;
use std::time::{Duration, Instant};
use tokio::time;

impl Driver {
    /// A tick; what the find service has comes first, as the loop takes it. The events of the
    /// agent do not come with a tick: a test decides when the core gets them.
    pub fn tick(&mut self) {
        self.poll_find();
        self.poll_terminals();
        self.scan_if_due();
        self.look_at_board();
        self.send(Msg::Tick);
    }

    /// Scan the process tree now, with the terminals as they are now.
    pub fn scan_background_now(&mut self) {
        self.settle();
        self.poll_terminals();
        let groups = query::process_groups(&self.app);
        self.send(Msg::agent(sources_polled::scan(&groups)));
    }

    /// The subscription of the process scans, as the source of the program serves it: no scan
    /// in the first second, then one each second.
    fn scan_if_due(&mut self) {
        let groups = sub::subscriptions(&self.app).into_iter().find_map(|sub| {
            if let app::Sub::Procs(groups) = sub {
                Some(groups)
            } else {
                None
            }
        });
        let (Some(groups), now) = (groups, Instant::now()) else {
            return self.scanned = None;
        };
        let since = *self.scanned.get_or_insert(now);
        if now.duration_since(since) >= Duration::from_secs(1) {
            self.scanned = Some(now);
            self.send(Msg::agent(sources_polled::scan(&groups)));
        }
    }

    /// The source of the board looks now, as its thread does in the program.
    fn look_at_board(&mut self) {
        let watch = sub::subscriptions(&self.app).into_iter().find_map(|sub| {
            if let app::Sub::Agent(agent::Sub::Board(watch)) = sub {
                Some(watch)
            } else {
                None
            }
        });
        if let Some(msg) = watch.and_then(|watch| self.board.look(&watch)) {
            self.send(Msg::agent(msg));
        }
    }

    /// The disk source looks now, and the core gets what it sees: a test changed a file, and
    /// does not wait for the next look of the source.
    pub fn look(&mut self) {
        self.settle();
        let look = sub::subscriptions(&self.app).into_iter().find_map(|sub| {
            if let app::Sub::Disk(look) = sub {
                Some(look)
            } else {
                None
            }
        });
        if let Some(look) = look {
            self.send(Msg::docs(library_io::News::Seen(Box::new(
                disk_look::look(&look),
            ))));
        }
    }

    /// Take what is new in the terminals, and the screens that changed, as the loop does.
    pub fn poll_terminals(&mut self) {
        // The screens follow the subscriptions of the model, as after each step of the loop.
        self.ptys
            .sync(&sub::subscriptions(&self.app), &mut self.services);
        let news = [self.services.term_news(), self.services.screens()];
        news.into_iter()
            .flatten()
            .for_each(|news| self.send(Msg::agent(news)));
    }

    /// Give the core the messages that came from the agent and the light model, without a wait.
    pub fn take_messages(&mut self) {
        while let Ok(msg) = self.inbox.try_recv() {
            self.send(msg);
        }
    }

    /// Wait at most `wait` for the next message of a service, an event of the agent, and give
    /// it to the core. False when none came.
    pub async fn next_message(&mut self, wait: Duration) -> bool {
        match time::timeout(wait, self.inbox.recv()).await {
            Ok(Some(msg)) => {
                self.send(msg);
                true
            }
            _ => false,
        }
    }

    /// Take what the find service has now.
    pub fn poll_find(&mut self) {
        let (found, terms) = self.services.poll();
        found
            .into_iter()
            .map(Msg::docs)
            .chain(terms.map(Msg::agent))
            .for_each(|msg| self.send(msg));
    }
}
