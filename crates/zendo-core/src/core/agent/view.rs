//! The view of the chat pane and the transcript, its sibling, in the agent group (COMP-3, COMP-7):
//! the view reads the threads, and asks the group to lay the items of its rows; the group lays
//! them in the transcript and tells the view.
use super::transcript::Threads;
use crate::core::agent::transcript;
use crate::core::agent::transcript::{ChatView, ViewMsg, ViewOut};
use crate::core::agent::transcript::{Msg as TranscriptMsg, Out as TranscriptOut};
use crate::core::shared::At;

/// A message of the view. Each round of rows that it asks to lay goes to the transcript, and the
/// view goes on with `Settled`, at the time `at` of the message of the root (MSG-3). What the view
/// tells the root, and what the transcript tells.
pub(super) fn view_msg(
    view: &mut ChatView,
    threads: &mut Threads,
    msg: ViewMsg,
    at: At,
) -> (Vec<ViewOut>, Vec<TranscriptOut>) {
    let (mut said, mut told, mut next) = (Vec::new(), Vec::new(), Some(msg));
    while let Some(msg) = next.take() {
        for o in view.update(msg, threads) {
            match o {
                ViewOut::Settle { key, rows } => {
                    told.extend(transcript::update(
                        threads,
                        TranscriptMsg::Settle { key, rows },
                        at,
                    ));
                    next = Some(ViewMsg::Settled);
                }
                // The step moves the rows under the cursor, which keep their places first, and
                // the rows below it freeze again (INTER-2, PANES-51, PANES-56).
                ViewOut::Step { key, item, step } => {
                    let step = TranscriptMsg::Step { key, item, step };
                    before_event(view, threads, &step);
                    told.extend(transcript::update(threads, step, at));
                    next = Some(ViewMsg::step_moved());
                }
                o => said.push(o),
            }
        }
    }
    (said, told)
}

/// Before an event of the transcript: it can move the rows under the cursor of the view, which
/// keeps their places first (PANES-51); a fit and its settles keep them themselves. A replay of
/// the history does not scroll in (PANES-66).
pub(super) fn before_event(view: &mut ChatView, threads: &Threads, msg: &TranscriptMsg) {
    if !matches!(
        msg,
        TranscriptMsg::Fit { .. }
            | TranscriptMsg::Refit { .. }
            | TranscriptMsg::Settle { .. }
            | TranscriptMsg::SettleWindow { .. }
            | TranscriptMsg::SettleTail { .. }
    ) {
        view.update(ViewMsg::Keep, threads);
    }
    if let TranscriptMsg::Replay { key, .. } = msg {
        view.update(ViewMsg::Replayed(key.clone()), threads);
    }
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;
