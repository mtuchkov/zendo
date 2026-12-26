//! The stop of the commands when zendo ends by a panic (ADR 0044, FAIL-9).
use tokio::sync::mpsc::UnboundedSender;

use super::super::route::Route;
use super::{Executor, Perform};
use crate::atomic::stopped;

/// Whether zendo ends by a panic; the executor of the program asks `atomic::stopped`, a test a
/// function of its own.
pub(crate) type Stopped = fn() -> bool;

/// `perform` of `command`; nothing once zendo ends by a panic: no command is performed then,
/// also one that waited in the lane or in the queue of a path (FAIL-9).
pub(crate) fn unless_stopped<R: Route>(
    stopped: Stopped,
    perform: Perform<R>,
    command: R::Cmd,
    context: &R::Context,
) -> Vec<R::Msg> {
    match stopped() {
        true => Vec::new(),
        false => perform(command, context),
    }
}

impl<R: Route> Executor<R> {
    pub fn start(context: R::Context, results: UnboundedSender<R::Msg>) -> Self {
        Self::start_with(R::perform, context, results)
    }

    /// As `start`, with `perform` for each command: a test and a test program give their own.
    #[doc(hidden)]
    pub fn start_with(
        perform: Perform<R>,
        context: R::Context,
        results: UnboundedSender<R::Msg>,
    ) -> Self {
        let services = R::services(results.clone(), &context);
        Self::start_serving(perform, context, results, services)
    }

    /// As `start_with`, with the services `services`: the program gives the ones of the router, a
    /// test its own, with a fake agent or a slow walk, and keeps what it reads of them (ADR 0049).
    #[doc(hidden)]
    pub fn start_serving(
        perform: Perform<R>,
        context: R::Context,
        results: UnboundedSender<R::Msg>,
        services: R::Services,
    ) -> Self {
        Self::start_served((perform, stopped), context, results, services)
    }
}
