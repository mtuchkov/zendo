//! The worker of the copies (PANES-69, COMMAND-8): one thread takes the copies in their order, so
//! that the tool of the clipboard of the system gets the last copy last, and no write in the lane
//! waits behind a tool. A copy that no tool takes is the one answer (`perform::copied`), which
//! goes to the copies through their sink (ADR 0043).
use std::sync::mpsc;
use std::thread;

use tokio::sync::mpsc::UnboundedSender;

use super::sink::Sink;
use crate::core::app::{Cmd, Msg};
use crate::core::copies;

/// The copies of a run: the worker, started with the first copy, and the tools that it tries.
pub(super) struct Copying {
    sink: Sink<copies::Msg>,
    /// The queue of the loop, for the failure of the guard (COMMAND-10).
    guard: UnboundedSender<Msg>,
    /// The tools of the clipboard of the system, or the tools of a test.
    pub(super) tools: &'static [(&'static str, &'static [&'static str])],
    worker: Option<Copier>,
}

impl Copying {
    /// The copies of a run whose answers go to `sink`, and the failure of a panic into the queue
    /// `guard`.
    pub(super) fn new(sink: Sink<copies::Msg>, guard: &UnboundedSender<Msg>) -> Self {
        Self {
            sink,
            guard: guard.clone(),
            tools: super::perform::SYSTEM_TOOLS,
            worker: None,
        }
    }

    /// The copy goes to the worker, after the copies before it; no command comes back.
    pub(super) fn take(&mut self, ask: copies::Cmd) -> Option<Cmd> {
        let copies::Cmd::Copy(text) = ask;
        let (sink, guard, tools) = (self.sink.clone(), self.guard.clone(), self.tools);
        let start = || Copier::start(sink, guard, move |text| super::perform::copied(text, tools));
        self.worker.get_or_insert_with(start).copy(text);
        None
    }
}

/// The worker of the copies: the copies go to its thread, which ends with the drop of the worker.
pub(super) struct Copier {
    copies: mpsc::Sender<String>,
}

impl Copier {
    /// The worker whose `copy` copies one text and gives its answer, which goes to `sink`; a panic
    /// in it sends the failure of the guard into `guard`, and the next copy goes on (COMMAND-2).
    pub(super) fn start(
        sink: Sink<copies::Msg>,
        guard: UnboundedSender<Msg>,
        mut copy: impl FnMut(&str) -> Option<copies::Msg> + Send + 'static,
    ) -> Self {
        let (copies, taken) = mpsc::channel::<String>();
        thread::spawn(move || {
            // The guard names the command by its kind, with none of its text.
            let command = Cmd::Copies(copies::Cmd::Copy(String::new()));
            for text in taken {
                super::guard::caught(&guard, &command, || {
                    copy(&text).into_iter().for_each(|answer| {
                        sink.send(answer);
                    })
                });
            }
        });
        Self { copies }
    }

    /// The copy of `text`, after the copies before it.
    pub(super) fn copy(&self, text: String) {
        drop(self.copies.send(text));
    }
}

#[cfg(test)]
#[path = "copy_worker_tests.rs"]
mod tests;
