//! The first row of the view of the chat transcript, and its scroll to the end when rows come
//! below it (PANES-58, PANES-60 to PANES-68): the view keeps its rows, then drives to the end like
//! a car. The scroll is a state of the model, and a timer message moves it (VIEW-11).
use super::{ChatView, Shown, Threads, rows_of};
use std::ops::Range;
use std::time::{Duration, Instant};

/// The first speed, and the least one: one row each 200 ms, the slow end of one cycle of
/// perception (PANES-62; Card, Moran and Newell 1983).
const SLOWEST: f64 = 5.0;
/// The speed at most doubles in this time (PANES-62).
const DOUBLES: f64 = 0.2;
/// The speed aims to close the gap in this time (PANES-63; Card, Robertson and Mackinlay 1991).
const CLOSES: f64 = 1.0;
/// The step of the computation of the motion.
const STEP: f64 = 0.005;
/// The longest time that one call moves: a pause of the process does not jump to the end.
const LONGEST: f64 = 1.0;
/// The screens below the view whose rows a step counts; the rows after them are guessed by their
/// texts alone (PANES-65).
const AHEAD: usize = 4;

/// The scroll of a view to the end of the thread.
#[derive(Clone, Copy, Debug)]
pub(in crate::core) struct Follow {
    /// The speed, in rows a second.
    speed: f64,
    /// The part of the next row that the view has moved.
    part: f64,
    /// The time of the last step; none until the first timer message.
    at: Option<Instant>,
    /// The first row has moved: until then the speed stays the first one.
    moved: bool,
}

impl Follow {
    /// A scroll that starts at its first timer message.
    pub(in crate::core) fn new() -> Self {
        Self {
            speed: SLOWEST,
            part: 0.0,
            at: None,
            moved: false,
        }
    }

    /// The rows that the view moves until `now`, toward the end of a gap of `lag` rows, in a view
    /// of `h` rows; at most `room` rows, the ones that are counted.
    fn step(&mut self, (room, lag): (usize, usize), h: usize, now: Instant) -> usize {
        let Some(at) = self.at.replace(now) else {
            return 0;
        };
        let mut time = now.saturating_duration_since(at).as_secs_f64().min(LONGEST);
        let mut moved = 0;
        while time > 0.0 && moved < room {
            let dt = time.min(STEP);
            time -= dt;
            self.speed = self.speed_after((lag - moved) as f64 - self.part, h, dt);
            self.part += self.speed * dt;
            let n = (self.part as usize).min(room - moved);
            (moved, self.part, self.moved) = (moved + n, self.part - n as f64, self.moved || n > 0);
        }
        if moved == room {
            self.part = 0.0;
        }
        moved
    }

    /// The speed after `dt` seconds with `left` rows to go: toward the speed that closes the gap
    /// in `CLOSES` (PANES-63); on the last screen, the speed of a constant deceleration that stops
    /// on the last row (PANES-64); at most double in `DOUBLES`, and never below `SLOWEST`.
    fn speed_after(&self, left: f64, h: usize, dt: f64) -> f64 {
        if !self.moved {
            return SLOWEST;
        }
        let h = h.max(1) as f64;
        let aim = if left > h {
            left / CLOSES
        } else {
            (h * left.max(0.0)).sqrt() / CLOSES
        };
        aim.min(self.speed * 2f64.powf(dt / DOUBLES)).max(SLOWEST)
    }

    /// The first timer message of the scroll: it starts the clock of the motion.
    fn starts(&mut self, now: Instant) -> bool {
        self.at.is_none() && self.at.replace(now).is_none()
    }

    /// The time of the next row at the speed of now; `now` before the first timer message.
    fn next_at(&self, now: Instant) -> Instant {
        let Some(at) = self.at else { return now };
        at + Duration::from_secs_f64(((1.0 - self.part) / self.speed).max(0.0))
            + Duration::from_millis(1)
    }
}

/// The rows that a round of a step counts: the view, a screen above it and `AHEAD` screens below
/// it, for a view of `h` rows from `start` (PANES-65).
pub(super) fn counted(start: usize, h: usize) -> Range<usize> {
    start.saturating_sub(h)..start + h + AHEAD * h
}

impl ChatView {
    /// The rows that came below a view at the end of the thread since the last fit: the rows from
    /// its first row to the end, less the same rows then. The counts of the items above it do not
    /// count, and after a jump to the end none came (PANES-66).
    pub(super) fn came_below(&self, rows: &Shown) -> usize {
        match (self.top, self.total) {
            (Some((place, row)), Some(before)) if self.scroll == 0 && !self.jump => rows
                .len()
                .saturating_sub(rows.row_of(place))
                .saturating_sub(before.saturating_sub(row)),
            _ => 0,
        }
    }

    /// The rows that came since the last fit go into the state of the view: below a view at the
    /// end, they start the scroll to the end, which waits for its first timer message (PANES-60); below a view away from the end, the view keeps its rows (PANES-58). While the
    /// transcript holds its rows (`on`), no scroll runs (PANES-61).
    pub(super) fn absorb(&mut self, threads: &Threads, on: bool) {
        let (len, above, came) = {
            let rows = rows_of(&self.freeze, &self.live, threads);
            (rows.len(), self.came_above(&rows), self.came_below(&rows))
        };
        self.total = self.total.map(|t| t.saturating_add_signed(above));
        if let Some((_, row)) = &mut self.top {
            *row = row.saturating_add_signed(above);
        }
        if on {
            self.follow = None;
            return;
        }
        if self.scroll == 0 && came > 0 {
            (self.scroll, self.follow) = (came, Some(Follow::new()));
        } else if self.scroll > 0 {
            self.scroll = (self.scroll + len).saturating_sub(self.total.unwrap_or(len));
        }
        if self.scroll > 0 {
            self.total = Some(len);
        }
    }

    /// A timer message at `now` moves the scroll to the end in a view of `h` rows; only a timer
    /// message moves it, so the screen does not depend on the times of the fits (PANES-65,
    /// LAYOUT-3).
    pub(super) fn follow_step(
        &mut self,
        threads: &Threads,
        h: usize,
        now: Instant,
    ) -> Vec<super::Out> {
        self.absorb(threads, self.freeze.rows.is_some());
        // A pane of no rows has no view to move: the scroll ends at the end.
        if h == 0 && self.follow.take().is_some() {
            self.scroll = 0;
        }
        if self.follow.is_none() {
            return vec![];
        }
        self.follow_rounds(h, now, 0, threads)
    }

    /// The step of the scroll after its rounds: it moves over the rows below the view that are
    /// counted, and its speed comes from the gap with the rows after them guessed by their texts
    /// alone, so the speed is the same whatever the fits counted (PANES-65).
    pub(super) fn follow_move(&mut self, h: usize, now: Instant, threads: &Threads) {
        let bottom = self.view_start(rows_of(&self.freeze, &self.live, threads).len(), h) + h;
        let ahead = self
            .freeze
            .key()
            .and_then(|key| threads.get(key))
            .and_then(|th| th.laid().ahead(bottom + AHEAD * h - 1, &th.items));
        let (room, lag) = ahead.map_or((self.scroll, self.scroll), |(end, guess)| {
            (
                end.saturating_sub(bottom),
                end.saturating_sub(bottom) + guess + self.live.after.len(),
            )
        });
        if let Some(f) = &mut self.follow {
            let room = room.min(self.scroll);
            // One new row comes in at the first timer message, as a stream shows it (PANES-60).
            self.scroll -= if self.scroll == 1 && f.starts(now) {
                room
            } else {
                f.step((room, lag), h, now)
            };
        }
        if self.scroll == 0 {
            self.follow = None;
        }
    }

    /// The time at which the view needs a timer message: the next row of its scroll to the end,
    /// or `now` when rows came below the view at the end since the last fit
    /// (PANES-65).
    pub fn follow_at(&self, rows: &Shown, now: Instant) -> Option<Instant> {
        match self.follow {
            Some(f) => Some(f.next_at(now)),
            _ => (self.scroll == 0 && self.came_below(rows) > 0).then_some(now),
        }
    }

    /// What `fit_rows` chooses for `rows`, with no change of the state.
    pub fn start_rows(&self, rows: &Shown, h: usize, on: bool) -> usize {
        self.start_after(
            (
                self.total
                    .map(|t| t.saturating_add_signed(self.came_above(rows))),
                self.came_below(rows),
            ),
            rows.len(),
            h,
            on,
        )
    }

    /// The first row that `fit` chooses for a thread that had `before` rows at the last fit, and
    /// `came` rows more below a view at the end, with no change of the state. Rows that came below
    /// a view since the last `fit` do not move it: away from the end (PANES-58), and at the end,
    /// where they wait for the scroll (PANES-60). The events of the agent need no correction of
    /// the scroll, and the guesses of the counts of the new rows do not move the view.
    fn start_after(
        &self,
        (before, came): (Option<usize>, usize),
        total: usize,
        h: usize,
        on: bool,
    ) -> usize {
        let scroll = match before {
            Some(before) if self.scroll > 0 => (self.scroll + total).saturating_sub(before),
            _ if !on && came > 0 => came,
            _ => self.scroll,
        };
        let max = total.saturating_sub(h);
        let bottom = max - scroll.min(max);
        let row = self.transcript.cursor().0;
        if on {
            bottom.min(row).max((row + 1).saturating_sub(h)).min(max)
        } else {
            bottom
        }
    }

    /// The first row of the view that `fit` chose for `total` rows in a view of `h` rows.
    pub(super) fn view_start(&self, total: usize, h: usize) -> usize {
        let max = total.saturating_sub(h);
        max - self.scroll.min(max)
    }
}

#[cfg(test)]
#[path = "chat_follow_tests.rs"]
mod tests;
