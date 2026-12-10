//! The view of the chat pane: whether it shows, the pinned thread, the transcript cursor, the
//! scroll and the frozen rows (ADR 0008, PANES-46, PANES-50 to PANES-58). The view does not see
//! the app: it reads the laid rows of the thread in the model of the threads (MODEL-7), and asks
//! them to lay the items of its window.
use super::{RowPlace, Shown, Threads};
use crate::text::ink::Row;
use frozen::{Freeze, Kept, Live};
pub use transcript::Transcript;

#[derive(Default)]
pub struct ChatView {
    /// The cursor in the chat transcript.
    transcript: Transcript,
    /// A thread shown regardless of the note, e.g. a question across all notes.
    pinned: Option<String>,
    /// The rows between the end of the thread and the bottom of the view.
    scroll: usize,
    /// The rows of the thread at the last fit.
    total: Option<usize>,
    /// The first row of the view at the last fit, and its place: the view stays on it when the
    /// counts of the items above it arrive.
    top: Option<(RowPlace, usize)>,
    /// The places of the cursor and the selection while the transcript has the keys and its rows
    /// are not frozen (the focus is on another pane): the rows of the thread get their counts
    /// meanwhile, and the next rows put the cursor back on its text (PANES-51).
    kept: Option<transcript::Places>,
    /// The rows of the transcript while it has the keys or a selection (PANES-51).
    freeze: Freeze,
    /// The rows after the items at the last fit.
    live: Live,
    /// The rows after the items of the end of the thread in the session view that waits.
    tail: Vec<Row>,
    /// The chat pane is open.
    shown: bool,
}

/// The rows of the last fit: the frozen ones, or the laid rows of the thread of the fit in the
/// model, with the rows after its items. The steps of `update` read them: a read of an item with
/// no rows lays it for the read.
fn rows_of<'a>(freeze: &'a Freeze, live: &'a Live, threads: &'a Threads) -> Shown<'a> {
    if let Some(kept) = &freeze.rows {
        return kept.shown().laying();
    }
    match freeze.key().and_then(|key| threads.get(key)) {
        Some(th) => Shown::new(th.laid(), &th.items, &live.after, live.at).named(&live.names).laying(),
        None => Shown::lines(&live.after, live.at).named(&live.names),
    }
}

impl ChatView {
    /// The chat pane is open.
    pub fn shown(&self) -> bool {
        self.shown
    }

    pub fn transcript(&self) -> &Transcript {
        &self.transcript
    }

    /// The transcript, for the tests of the view and of its rows.
    #[cfg(test)]
    fn transcript_mut(&mut self) -> &mut Transcript {
        &mut self.transcript
    }

    pub fn pinned(&self) -> Option<&str> {
        self.pinned.as_deref()
    }

    /// The rows after the items of the thread of the chat pane at the last fit.
    pub fn after(&self) -> &[Row] {
        &self.live.after
    }

    /// The rows of the transcript at the last fit, which the cursor reads: frozen, or the rows of
    /// the thread in `threads`. A step of `update` reads them; the view reads them `drawn`.
    pub fn rows<'a>(&'a self, threads: &'a Threads) -> Shown<'a> {
        rows_of(&self.freeze, &self.live, threads)
    }

    /// Scroll by `n` rows: up is away from the end.
    fn scroll_by(&mut self, up: bool, n: usize) {
        self.scroll = if up { self.scroll + n } else { self.scroll.saturating_sub(n) };
    }

    /// The draw of the chat pane: the first row of `total` rows in a view of `h` rows. While the
    /// transcript has the keys (`on`), the view follows its cursor.
    fn fit(&mut self, total: usize, h: usize, on: bool) -> usize {
        // A view away from the end keeps its rows when rows come or go below them (PANES-58).
        if let Some(before) = self.total.replace(total)
            && self.scroll > 0
        {
            self.scroll = (self.scroll + total).saturating_sub(before);
        }
        let max = total.saturating_sub(h);
        let bottom = max - self.scroll.min(max);
        let row = self.transcript.cursor().0;
        let start = if on { bottom.min(row).max((row + 1).saturating_sub(h)).min(max) } else { bottom };
        self.scroll = max - start;
        start
    }

    /// The rows that came above the first row of a view away from the end since the last fit: the
    /// counts of the items above it that arrived, and the items that went before them.
    fn came_above(&self, rows: &Shown) -> isize {
        match self.top {
            Some((place, row)) if self.scroll > 0 => rows.row_of(place) as isize - row as isize,
            _ => 0,
        }
    }

    /// `fit` for the rows of the transcript, in a view of `h` rows. The items of the view and of a
    /// screen above and below it are laid first (`settle`): the view, the cursor and the selection
    /// stay on their text while the counts arrive, and a view at the end stays at the end.
    fn fit_rows(&mut self, h: usize, on: bool, threads: &mut Threads) -> usize {
        if let Some(kept) = &mut self.freeze.rows {
            kept.cycle();
        }
        let (len, above) = {
            let rows = rows_of(&self.freeze, &self.live, threads);
            (rows.len(), self.came_above(&rows))
        };
        self.total = self.total.map(|t| t.saturating_add_signed(above));
        let mut start = self.fit(len, h, on);
        for _ in 0..crate::core::transcript::laid::settles(h) {
            let (top, pinned) = (rows_of(&self.freeze, &self.live, threads).place_of(start), self.scroll == 0);
            if !self.settle(crate::core::transcript::laid::around(start, h), threads) {
                break;
            }
            let rows = rows_of(&self.freeze, &self.live, threads);
            let (len, top) = (rows.len(), rows.row_of(top));
            self.total = Some(len);
            self.scroll = if pinned { 0 } else { len.saturating_sub(h).saturating_sub(top) };
            start = self.fit(len, h, on);
        }
        self.top = Some((rows_of(&self.freeze, &self.live, threads).place_of(start), start));
        start
    }

    /// The items with a row in `rows` are laid, in the frozen rows or in the model of the thread;
    /// the cursor and the selection stay on their text. True when a row moved (VIEW-4).
    fn settle(&mut self, rows: std::ops::Range<usize>, threads: &mut Threads) -> bool {
        let places = self.transcript.places(&rows_of(&self.freeze, &self.live, threads));
        let moved = if let Some(kept) = &mut self.freeze.rows {
            kept.settle(rows)
        } else if let Some(key) = self.freeze.key() {
            let moves = |threads: &Threads| threads.get(key).map(|t| t.laid().moves());
            let before = moves(threads);
            crate::core::transcript::update(threads, crate::core::transcript::Msg::Settle { key: key.to_string(), rows });
            moves(threads) != before
        } else {
            false
        };
        if moved {
            self.transcript.put(places, &rows_of(&self.freeze, &self.live, threads));
        }
        moved
    }

    /// The rows of the selection are laid before a read of all of them.
    fn settle_selection(&mut self, threads: &mut Threads) {
        while let Some(((a, _), (b, _))) = self.transcript.selection()
            && self.settle(a..b + 1, threads)
        {}
    }

    /// What `fit_rows` chooses for `rows`, with no change of the state.
    pub fn start_rows(&self, rows: &Shown, h: usize, on: bool) -> usize {
        self.start_after(self.total.map(|t| t.saturating_add_signed(self.came_above(rows))), rows.len(), h, on)
    }

    /// The first row that `fit` chooses for `total` rows in a view of `h` rows, with no change
    /// of the state. Rows that came below a view away from the end since the last `fit` do not
    /// move it (PANES-58): the events of the agent need no correction of the scroll.
    pub fn start(&self, total: usize, h: usize, on: bool) -> usize {
        self.start_after(self.total, total, h, on)
    }

    /// `start` for a thread that had `before` rows at the last fit.
    fn start_after(&self, before: Option<usize>, total: usize, h: usize, on: bool) -> usize {
        let scroll = match before {
            Some(before) if self.scroll > 0 => (self.scroll + total).saturating_sub(before),
            _ => self.scroll,
        };
        let max = total.saturating_sub(h);
        let bottom = max - scroll.min(max);
        let row = self.transcript.cursor().0;
        if on { bottom.min(row).max((row + 1).saturating_sub(h)).min(max) } else { bottom }
    }

    /// The first row of the view that `fit` chose for `total` rows in a view of `h` rows.
    fn view_start(&self, total: usize, h: usize) -> usize {
        let max = total.saturating_sub(h);
        max - self.scroll.min(max)
    }

    /// The row and the char of the transcript at row `y` and column `x` of a view of `h` rows.
    fn under(&self, y: usize, h: usize, x: usize, rows: &Shown) -> (usize, usize) {
        let row = (self.view_start(rows.len(), h) + y).min(rows.len().saturating_sub(1));
        (row, rows.text(row).map_or(0, |r| crate::text::select::col_at(&r, x)))
    }

    /// The fit of the thread `key` at `width`: the rows to draw. While `hold`, the rows stay as
    /// they were (PANES-51); else they are the laid rows of the thread.
    fn view_rows(&mut self, key: &str, width: usize, hold: bool, threads: &Threads) {
        let moved = self.freeze.moved(key, width);
        // Another thread or width has other rows: the place of the first row is not of them.
        let other = moved || self.freeze.again();
        if moved {
            self.top = None;
        }
        // Frozen rows have the sums of the last frame: the places of the cursor in them hold
        // through the rows that come after them (PANES-51).
        if self.freeze.holds() {
            self.keep_places(threads);
        }
        let (old, again) = self.freeze.take(key, width);
        // The rows freeze again from the thread: the cursor and the selection keep their places,
        // which the sums of the old frozen rows and of the new ones both have.
        let places = old.as_ref().filter(|_| !moved && again.is_some()).map(|old| self.transcript.places(&old.shown()));
        self.freeze.rows = match old.filter(|_| hold && !moved && again.is_none()) {
            Some(old) => Some(old),
            // Frozen rows have sums of their own: the rows that the thread gets do not move them.
            None if hold => Some(Kept::of(threads.get(key), &self.live)),
            None => None,
        };
        let rows = rows_of(&self.freeze, &self.live, threads);
        self.transcript.show_rows(&rows);
        if let Some(places) = places {
            self.transcript.put(places, &rows);
        }
        match (moved, again) {
            (true, _) => self.transcript.go_to_end(&rows),
            (false, Some(frozen::Refreeze::End)) => self.transcript.go_to_last_text(&rows),
            (false, Some(frozen::Refreeze::Step)) => self.transcript.unselect(),
            (false, None) => {}
        }
        // The same thread with other sums, or with the counts that came: the cursor on its text.
        if let Some(places) = self.kept.take().filter(|_| !other) {
            self.transcript.put(places, &rows);
        }
    }

    /// The places of the cursor and the selection in the rows that the transcript has, while it
    /// has the keys: they hold through the changes of the rows until the next fit.
    fn keep_places(&mut self, threads: &Threads) {
        let rows = rows_of(&self.freeze, &self.live, threads);
        if self.transcript.on() && self.kept.is_none() && !rows.is_empty() {
            self.kept = Some(self.transcript.places(&rows));
        }
    }

    /// Before the counts of a fit: the transcript keeps the places of its cursor, or, when it got
    /// the keys since the last fit (`hold`), freezes its rows as they are: the fit counts rows of
    /// the thread, and the cursor is a row of the rows that the last frame showed (PANES-46,
    /// PANES-51).
    fn before_fit(&mut self, hold: bool, threads: &Threads) {
        if hold && !self.freeze.holds() && self.freeze.key().is_some() {
            self.freeze.rows = Some(Kept::of(self.freeze.key().and_then(|key| threads.get(key)), &self.live));
        }
        if !self.freeze.holds() {
            self.keep_places(threads);
        }
    }

    /// What the view of the fit of `key` at `width` draws, with no change of the state: the
    /// frozen rows while `hold`, with the number of the rows of the thread below them; else the
    /// laid rows of the thread, with the rows after its items, and the clocks and the places at
    /// `now` (VIEW-1, VIEW-8).
    pub fn drawn<'a>(&'a self, (key, width): (&str, usize), hold: bool, threads: &'a Threads, now: crate::core::app::At) -> (Shown<'a>, usize) {
        let rows = match threads.get(key) {
            Some(th) => Shown::new(th.laid(), &th.items, &self.live.after, Some(now)),
            None => Shown::lines(&self.live.after, Some(now)),
        };
        self.freeze.peek((key, width), hold, rows)
    }

    /// The rows after the items of the thread `key` in the session view that waits: the laid rows
    /// of the thread, then the rows after them, with the clocks and the places at `now`
    /// (HANDOFF-1, VIEW-8).
    pub fn tail<'a>(&'a self, key: &str, threads: &'a Threads, now: crate::core::app::At) -> Shown<'a> {
        match threads.get(key).filter(|th| !th.items.is_empty() || th.busy.is_some()) {
            Some(th) => Shown::new(th.laid(), &th.items, &self.tail, Some(now)),
            None => Shown::lines(&self.tail, Some(now)),
        }
    }
}

#[path = "frozen.rs"]
pub(crate) mod frozen;
#[path = "chat_view_msg.rs"]
pub(crate) mod msg;
pub use msg::{Msg, Out};
#[path = "transcript.rs"]
pub(crate) mod transcript;

#[cfg(test)]
#[path = "chat_view_tests.rs"]
mod tests;
