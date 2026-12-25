//! The rounds in which the transcript lays the rows that the chat shows (MODEL-7, VIEW-4,
//! HANDOFF-1): each round lays the items of some rows of a thread, until no row moves. The
//! transcript decides each round on its own data, the view of the chat pane and the laid rows of
//! the thread; the group only routes what it tells.
use super::laid::{around, settles};
use super::{ChatView, Msg, Out, Threads, ViewMsg};
use crate::core::shared::At;

/// The transcript after the message `msg`, with the view of the chat pane `view`, at the time `at`
/// of the message of the root (MSG-3): the view keeps its places first, the rounds lay the window
/// and the end of a thread, and each other message goes to the transcript; what the transcript
/// tells.
pub fn update(view: &mut ChatView, threads: &mut Threads, msg: Msg, at: At) -> Vec<Out> {
    before_event(view, threads, &msg);
    match msg {
        Msg::SettleWindow { key, w, h } => view.settle_window(threads, (key, w, h), at),
        Msg::SettleTail { key, h } => threads.settle_tail((key, h), at),
        msg => super::update(threads, msg, at),
    }
}

/// Before an event of the transcript: it can move the rows under the cursor of the view, which
/// keeps their places first (PANES-51); a fit and its settles keep them themselves. A replay of
/// the history does not scroll in (PANES-66).
fn before_event(view: &mut ChatView, threads: &Threads, msg: &Msg) {
    if !matches!(
        msg,
        Msg::Fit { .. }
            | Msg::Refit { .. }
            | Msg::Settle { .. }
            | Msg::SettleWindow { .. }
            | Msg::SettleTail { .. }
    ) {
        view.update(ViewMsg::Keep, threads);
    }
    if let Msg::Replay { key, .. } = msg {
        view.update(ViewMsg::Replayed(key.clone()), threads);
    }
}

impl ChatView {
    /// The items of the window of the thread `key`, `w` wide, in a view of `h` rows, and of a
    /// screen around it are laid, and the sums follow their counts, until no row moves. The window
    /// is the one that the draw shows, of the same rows (LAYOUT-3). The view keeps its state: the
    /// next fit corrects it (PANES-58, PANES-60).
    fn settle_window(
        &self,
        threads: &mut Threads,
        (key, w, h): (String, usize, usize),
        at: At,
    ) -> Vec<Out> {
        let mut out = Vec::new();
        for _ in 0..settles(h) {
            let Some(moves) = moves_of(threads, &key) else {
                break;
            };
            let start = {
                let drawn = self.drawn((&key, w), false, threads, at).0;
                self.start_rows(&drawn, h, false)
            };
            let settle = Msg::Settle {
                key: key.clone(),
                rows: around(start, h),
            };
            out.extend(super::update(threads, settle, at));
            if moves_of(threads, &key).is_none_or(|m| m == moves) {
                break;
            }
        }
        out
    }
}

impl Threads {
    /// The items of the last `h` rows of the thread `key` are laid, until no row moves
    /// (HANDOFF-1).
    fn settle_tail(&mut self, (key, h): (String, usize), at: At) -> Vec<Out> {
        let mut out = Vec::new();
        for _ in 0..settles(h) {
            let Some((moves, n)) = self.get(&key).map(|t| (t.laid().moves(), t.laid().rows()))
            else {
                break;
            };
            let settle = Msg::Settle {
                key: key.clone(),
                rows: n.saturating_sub(h)..n,
            };
            out.extend(super::update(self, settle, at));
            if moves_of(self, &key).is_none_or(|m| m == moves) {
                break;
            }
        }
        out
    }
}

/// The moves of the rows of the thread `key`; none without the thread.
fn moves_of(threads: &Threads, key: &str) -> Option<u64> {
    threads.get(key).map(|t| t.laid().moves())
}

#[cfg(test)]
#[path = "rounds_tests.rs"]
mod tests;
