//! The stop of the commands when zendo ends by a panic (ADR 0044, FAIL-9).
use std::io;

use tokio::sync::mpsc::UnboundedSender;

use super::{Executor, Perform};
use crate::atomic;
use crate::core::app::{Cmd, Msg};
use crate::runtime::perform::{Context, perform};

/// Whether zendo ends by a panic; the executor of the program asks `atomic::stopped`, a test a
/// function of its own.
pub(crate) type Stopped = fn() -> bool;

/// `perform` of `command`; nothing once zendo ends by a panic: no command is performed then,
/// also one that waited in the lane or in the queue of a path (FAIL-9).
pub(crate) fn unless_stopped(
    stopped: Stopped,
    perform: Perform,
    command: Cmd,
    context: &Context,
) -> Vec<Msg> {
    match stopped() {
        true => Vec::new(),
        false => perform(command, context),
    }
}

impl Executor {
    /// The error of a change of a file that would start while zendo ends by a panic, for a
    /// command of the runtime that changes a file with no write of `zendo::atomic` (FAIL-9).
    pub(crate) fn alive() -> io::Result<()> {
        atomic::alive()
    }

    pub fn start(context: Context, results: UnboundedSender<Msg>) -> Self {
        Self::start_with(perform, context, results)
    }

    /// As `start`, with `perform` for each command: a test and a test program give their own.
    pub fn start_with(perform: Perform, context: Context, results: UnboundedSender<Msg>) -> Self {
        Self::start_stopping((perform, atomic::stopped), context, results)
    }
}
