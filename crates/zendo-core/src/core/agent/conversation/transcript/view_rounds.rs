//! The rounds of a message of the view of the chat pane (MODEL-7, VIEW-4, INTER-2): the view reads
//! the threads and asks for the rounds of its rows, or for a step to open; the transcript lays
//! them, keeps the places of the view first, and tells the view (COMP-3, COMP-7).
use super::{ChatView, Msg, Out, Threads, ViewMsg, ViewOut, rounds};
use crate::core::shared::At;

/// A message of the view. Each round of rows that it asks to lay goes to the transcript, and the
/// view goes on with `Settled`, at the time `at` of the message of the root (MSG-3). What the view
/// tells the root, and what the transcript tells.
pub fn update(
    view: &mut ChatView,
    threads: &mut Threads,
    msg: ViewMsg,
    at: At,
) -> (Vec<ViewOut>, Vec<Out>) {
    let (mut said, mut told, mut next) = (Vec::new(), Vec::new(), Some(msg));
    while let Some(msg) = next.take() {
        for o in view.update(msg, threads) {
            match o {
                ViewOut::Settle { key, rows } => {
                    told.extend(super::update(threads, Msg::Settle { key, rows }, at));
                    next = Some(ViewMsg::Settled);
                }
                // The step moves the rows under the cursor, which keep their places first, and
                // the rows below it freeze again (INTER-2, PANES-51, PANES-56).
                ViewOut::Step { key, item, step } => {
                    let step = Msg::Step { key, item, step };
                    told.extend(rounds::update(view, threads, step, at));
                    next = Some(ViewMsg::step_moved());
                }
                o => said.push(o),
            }
        }
    }
    (said, told)
}
