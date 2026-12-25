//! The view of the chat pane lays the items of its rows through its parent (MODEL-7, COMP-3,
//! COMP-7): it reads the model of the threads and does not change it. A fit, a step of the scroll
//! to the end and the read of a selection lay their rows in rounds, until no row moves. A round of
//! the rows of a thread is the out-message `Settle`: the parent lays them in the transcript and
//! answers with the message `Settled`, and the loop goes on where it stopped. A round of frozen
//! rows, which the view holds, needs no parent.
use super::{ChatView, Out, Threads, rows_of, transcript::Places};
use crate::core::agent::conversation::transcript::laid::{RowPlace, around, settles};
use std::ops::Range;
use std::time::Instant;

/// A round that waits for the parent.
pub(super) struct Asked {
    /// The moves of the rows of the thread before the round: a row moved when they changed.
    moves: Option<u64>,
    /// The places of the cursor and the selection before the round: they stay on their text.
    places: Places,
    then: Then,
}

/// The loop that goes on after a round.
#[derive(Clone, Copy)]
pub(super) enum Then {
    /// The fit of a view of `h` rows; `top`, `pinned`: the place of its first row before the
    /// round, and whether it was at the end.
    Fit {
        h: usize,
        on: bool,
        round: usize,
        start: usize,
        top: RowPlace,
        pinned: bool,
    },
    /// A step of the scroll to the end at `now` (PANES-65).
    Follow {
        h: usize,
        now: Instant,
        round: usize,
    },
    /// The read of the selection.
    Selection,
}

/// A round: done in the view, with whether a row moved; or asked of the parent.
enum Round {
    Done(bool),
    Asked(Out),
}

impl ChatView {
    /// A round of the rows `rows`, then `then`. The rows of the thread go to the parent, which
    /// answers with `Settled`; frozen rows are laid at once.
    fn round(&mut self, rows: Range<usize>, threads: &Threads, then: Then) -> Round {
        let places = self
            .transcript
            .places(&rows_of(&self.freeze, &self.live, threads));
        if let Some(kept) = &mut self.freeze.rows {
            let moved = kept.settle(rows);
            if moved {
                self.transcript
                    .put(places, &rows_of(&self.freeze, &self.live, threads));
            }
            return Round::Done(moved);
        }
        let Some(key) = self.freeze.key() else {
            return Round::Done(false);
        };
        let moves = threads.get(key).map(|t| t.laid().moves());
        let out = Out::Settle {
            key: key.to_string(),
            rows,
        };
        self.asked = Some(Asked {
            moves,
            places,
            then,
        });
        Round::Asked(out)
    }

    /// The parent laid the rows of the last round: the loop goes on.
    pub(super) fn settled(&mut self, threads: &Threads) -> Vec<Out> {
        let Some(Asked {
            moves,
            places,
            then,
        }) = self.asked.take()
        else {
            return vec![];
        };
        let moved = self
            .freeze
            .key()
            .and_then(|key| threads.get(key))
            .map(|t| t.laid().moves())
            != moves;
        if moved {
            self.transcript
                .put(places, &rows_of(&self.freeze, &self.live, threads));
        }
        match then {
            Then::Fit {
                h,
                on,
                round,
                start,
                top,
                pinned,
            } => {
                let start = if moved {
                    self.fit_again(h, on, top, pinned, threads)
                } else {
                    start
                };
                self.fit_rounds(
                    Then::Fit {
                        h,
                        on,
                        round: if moved { round + 1 } else { usize::MAX },
                        start,
                        top,
                        pinned,
                    },
                    threads,
                )
            }
            Then::Follow { h, now, round } => {
                if moved {
                    self.absorb(threads, false);
                }
                self.follow_rounds(h, now, if moved { round + 1 } else { usize::MAX }, threads)
            }
            Then::Selection if moved => self.selection_rounds(threads),
            Then::Selection => vec![],
        }
    }

    /// The rounds of a fit: the items of the view and of a screen above and below it are laid,
    /// and the view stays on its first row, or at the end (VIEW-4, PANES-58).
    pub(super) fn fit_rounds(&mut self, mut at: Then, threads: &Threads) -> Vec<Out> {
        while let Then::Fit {
            h,
            on,
            round,
            start,
            ..
        } = at
            && round < settles(h)
        {
            let (top, pinned) = (
                rows_of(&self.freeze, &self.live, threads).place_of(start),
                self.scroll == 0,
            );
            at = Then::Fit {
                h,
                on,
                round,
                start,
                top,
                pinned,
            };
            match self.round(around(start, h), threads, at) {
                Round::Asked(out) => return vec![out],
                Round::Done(false) => break,
                Round::Done(true) => {
                    at = Then::Fit {
                        h,
                        on,
                        round: round + 1,
                        start: self.fit_again(h, on, top, pinned, threads),
                        top,
                        pinned,
                    }
                }
            }
        }
        if let Then::Fit { start, .. } = at {
            (self.top, self.jump) = (
                Some((
                    rows_of(&self.freeze, &self.live, threads).place_of(start),
                    start,
                )),
                false,
            );
        }
        vec![]
    }

    /// The fit after a round that moved rows: the view stays on the row of `top`, or at the end.
    fn fit_again(
        &mut self,
        h: usize,
        on: bool,
        top: RowPlace,
        pinned: bool,
        threads: &Threads,
    ) -> usize {
        let rows = rows_of(&self.freeze, &self.live, threads);
        let (len, top) = (rows.len(), rows.row_of(top));
        self.total = Some(len);
        self.scroll = if pinned {
            0
        } else {
            len.saturating_sub(h).saturating_sub(top)
        };
        self.fit(len, h, on)
    }

    /// The rounds of a step of the scroll to the end: the rows of the view and of `AHEAD` screens
    /// below it are counted, then the view moves (PANES-65).
    pub(super) fn follow_rounds(
        &mut self,
        h: usize,
        now: Instant,
        mut round: usize,
        threads: &Threads,
    ) -> Vec<Out> {
        while round < settles(h) {
            let start = self.view_start(rows_of(&self.freeze, &self.live, threads).len(), h);
            match self.round(
                super::follow::counted(start, h),
                threads,
                Then::Follow { h, now, round },
            ) {
                Round::Asked(out) => return vec![out],
                Round::Done(false) => break,
                Round::Done(true) => {
                    self.absorb(threads, false);
                    round += 1;
                }
            }
        }
        self.follow_move(h, now, threads);
        vec![]
    }

    /// The rounds of the read of the selection: its rows are laid before a read of all of them.
    pub(super) fn selection_rounds(&mut self, threads: &Threads) -> Vec<Out> {
        while let Some(((a, _), (b, _))) = self.transcript.selection() {
            match self.round(a..b + 1, threads, Then::Selection) {
                Round::Asked(out) => return vec![out],
                Round::Done(false) => break,
                Round::Done(true) => {}
            }
        }
        vec![]
    }
}

#[cfg(test)]
#[path = "chat_settle_tests.rs"]
pub(in crate::core::agent::conversation::transcript::chat_view) mod parent;
