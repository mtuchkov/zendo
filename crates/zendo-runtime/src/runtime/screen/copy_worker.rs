//! The worker of the copies (PANES-69, COMMAND-8): one thread takes the copies in their order, so
//! that the tool of the clipboard of the system gets the last copy last, and no write in the lane
//! waits behind a tool. A copy that no tool takes is the one answer (`perform::copied`), which
//! goes to the copies through their sink (ADR 0043).
use std::sync::mpsc;
use std::thread;

use crate::core::app::Cmd;
use crate::core::screen::copies;
use crate::runtime::platform::perform;
use crate::runtime::platform::sink::Sink;

/// The copies of a run: the worker, started with the first copy, and the tools that it tries.
pub(in crate::runtime) struct Copying {
    /// The sink of the copies.
    sink: Sink<copies::Msg>,
    /// The tools of the clipboard of the system, or the tools of a test.
    pub(in crate::runtime) tools: &'static [(&'static str, &'static [&'static str])],
    worker: Option<Copier>,
}

impl Copying {
    /// The copies of a run whose answers go to `sink`.
    pub(in crate::runtime) fn new(sink: Sink<copies::Msg>) -> Self {
        Self {
            sink,
            tools: perform::SYSTEM_TOOLS,
            worker: None,
        }
    }

    /// The copy goes to the worker, after the copies before it; no command comes back.
    pub(in crate::runtime) fn take(&mut self, ask: copies::Cmd) -> Option<Cmd> {
        let copies::Cmd::Copy(text) = ask;
        let (sink, tools) = (self.sink.clone(), self.tools);
        let start = || Copier::start(sink, move |text| perform::copied(text, tools));
        self.worker.get_or_insert_with(start).copy(text);
        None
    }
}

/// The worker of the copies: the copies go to its thread, which ends with the drop of the worker.
pub(in crate::runtime) struct Copier {
    copies: mpsc::Sender<String>,
}

impl Copier {
    /// The worker whose `copy` copies one text and gives its answer, which goes to `sink`.
    pub(in crate::runtime) fn start(
        sink: Sink<copies::Msg>,
        mut copy: impl FnMut(&str) -> Option<copies::Msg> + Send + 'static,
    ) -> Self {
        let (copies, taken) = mpsc::channel::<String>();
        thread::spawn(move || {
            for text in taken {
                copy(&text).into_iter().for_each(|answer| {
                    sink.send(answer);
                });
            }
        });
        Self { copies }
    }

    /// The copy of `text`, after the copies before it.
    pub(in crate::runtime) fn copy(&self, text: String) {
        drop(self.copies.send(text));
    }
}

#[cfg(test)]
#[path = "copy_worker_tests.rs"]
mod tests;
