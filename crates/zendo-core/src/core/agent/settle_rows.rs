//! The rounds in which the group lays the rows that the chat shows (MODEL-7, VIEW-4, HANDOFF-1):
//! each round lays the items of some rows in the transcript, until no row moves. The root asks
//! with a message and the facts of its screen, and decides nothing of the rounds.
use super::transcript::Msg as TranscriptMsg;
use super::transcript::laid::{around, settles};
use super::{Agent, Msg, Out};
use crate::core::shared::At;

impl Msg {
    /// A cycle of the thread `key` at `width`: its rows follow the width, and a part of its
    /// guessed items is counted (MODEL-7, VIEW-4).
    pub fn transcript_fit(key: String, width: usize) -> Msg {
        Msg::Transcript(TranscriptMsg::Fit { key, width })
    }

    /// Lay the items of the window of the thread `key`, `w` wide, in a view of `h` rows, and of a
    /// screen around it, until no row moves (LAYOUT-3, PANES-58, PANES-60).
    pub fn settle_window(key: String, (w, h): (usize, usize)) -> Msg {
        Msg::SettleWindow { key, w, h }
    }

    /// Lay the items of the last `h` rows of the thread `key`, until no row moves (HANDOFF-1).
    pub fn settle_tail(key: String, h: usize) -> Msg {
        Msg::SettleTail { key, h }
    }
}

impl Agent {
    /// The thread `key` has rows at the width `width`, or has none: a thread that a message made,
    /// or that showed at no width yet, gets its rows with a fit (MODEL-7).
    pub fn laid_at(&self, key: &str, width: usize) -> bool {
        self.threads
            .get(key)
            .is_none_or(|t| t.laid().width() == width)
    }

    /// The moves of the rows of the thread `key`; none without the thread.
    fn moves_of(&self, key: &str) -> Option<u64> {
        self.threads.get(key).map(|t| t.laid().moves())
    }

    /// The items of the window of the thread `key`, `w` wide, in a view of `h` rows, and of a
    /// screen around it are laid, and the sums follow their counts, until no row moves. The window
    /// is the one that the draw shows, of the same rows (LAYOUT-3). The view keeps its state: the
    /// next fit corrects it (PANES-58, PANES-60).
    pub(super) fn settle_window(
        &mut self,
        (key, w, h): (String, usize, usize),
        at: At,
    ) -> Vec<Out> {
        let mut out = Vec::new();
        for _ in 0..settles(h) {
            let Some(moves) = self.moves_of(&key) else {
                break;
            };
            let drawn = self.view.drawn((&key, w), false, &self.threads, at).0;
            let start = self.view.start_rows(&drawn, h, false);
            let rows = around(start, h);
            let settle = TranscriptMsg::Settle {
                key: key.clone(),
                rows,
            };
            self.route(Msg::Transcript(settle), at, &mut out);
            if self.moves_of(&key).is_none_or(|m| m == moves) {
                break;
            }
        }
        out
    }

    /// The items of the last `h` rows of the thread `key` are laid, until no row moves
    /// (HANDOFF-1).
    pub(super) fn settle_tail(&mut self, (key, h): (String, usize), at: At) -> Vec<Out> {
        let mut out = Vec::new();
        for _ in 0..settles(h) {
            let Some((moves, n)) = self
                .threads
                .get(&key)
                .map(|t| (t.laid().moves(), t.laid().rows()))
            else {
                break;
            };
            let settle = TranscriptMsg::Settle {
                key: key.clone(),
                rows: n.saturating_sub(h)..n,
            };
            self.route(Msg::Transcript(settle), at, &mut out);
            if self.moves_of(&key).is_none_or(|m| m == moves) {
                break;
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "settle_rows_tests.rs"]
mod tests;
