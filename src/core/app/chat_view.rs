//! The view of the chat pane: whether it shows, the pinned thread, the transcript cursor, the
//! scroll and the frozen rows (ADR 0008, PANES-46, PANES-50 to PANES-58). The view does not see
//! the app.
use super::frozen::Freeze;
use super::{Refreeze, RowPlace, Shown, Transcript};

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
    kept: Option<super::transcript::Places>,
    /// The rows of the transcript while it has the keys or a selection (PANES-51).
    freeze: Freeze,
    /// The chat pane is open.
    shown: bool,
}

/// A message of the view of the chat pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The chat pane opens, or closes.
    Show,
    Hide,
    /// The thread `key` shows regardless of the note, until the unpin.
    Pin(String),
    Unpin,
    /// The view shows the end of the thread.
    ToEnd,
    /// Scroll by `n` rows: up is away from the end.
    Scroll { up: bool, n: usize },
    /// A click on row `y` and column `x` of a view of `h` rows (PANES-46).
    Click { y: usize, h: usize, x: usize },
    /// A drag to row `y` and column `x` of a view of `h` rows; `free`: a free selection (PANES-50).
    Drag { y: usize, h: usize, x: usize, free: bool },
    /// The edge scroll of a drag moves the selection by `by` rows (PANES-52).
    EdgeScroll(isize),
    /// The transcript gets the keys, or gives them back.
    Focus(bool),
    /// The selection of the transcript goes.
    Unselect,
    /// The cursor of the transcript goes to row `row`, char `col`.
    Place { row: usize, col: usize },
    /// The action `act` of the transcript, with `page` rows a page, at `now`.
    Key { act: &'static str, page: isize, now: std::time::Instant },
    /// The next draw freezes the rows again (PANES-54, PANES-56).
    Refreeze(Refreeze),
}

/// What the view tells its parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    /// The transcript did nothing with the key: the parent may.
    Unused,
}

impl ChatView {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Show => self.shown = true,
            Msg::Hide => self.shown = false,
            Msg::Pin(key) => self.pinned = Some(key),
            Msg::Unpin => self.pinned = None,
            Msg::ToEnd => self.scroll = 0,
            Msg::Scroll { up, n } => self.scroll_by(up, n),
            Msg::Click { y, h, x } => self.click(y, h, x),
            Msg::Drag { y, h, x, free } => {
                self.transcript.set_free(free);
                self.drag(y, h, x);
            }
            Msg::EdgeScroll(by) => self.transcript.move_rows(by),
            Msg::Focus(on) => {
                self.kept = None;
                self.transcript.focus(on);
            }
            Msg::Unselect => self.transcript.unselect(),
            Msg::Place { row, col } => self.transcript.place(row, col),
            Msg::Key { act, page, now } => return (!self.transcript.key(act, page, now)).then_some(Out::Unused).into_iter().collect(),
            Msg::Refreeze(why) => self.freeze.refreeze(why),
        }
        vec![]
    }

    /// The chat pane is open.
    pub fn shown(&self) -> bool {
        self.shown
    }

    pub fn transcript(&self) -> &Transcript {
        &self.transcript
    }

    /// The transcript, for the tests of the view and of its rows.
    #[cfg(test)]
    pub(crate) fn transcript_mut(&mut self) -> &mut Transcript {
        &mut self.transcript
    }

    pub fn pinned(&self) -> Option<&str> {
        self.pinned.as_deref()
    }

    /// Scroll by `n` rows: up is away from the end.
    fn scroll_by(&mut self, up: bool, n: usize) {
        self.scroll = if up { self.scroll + n } else { self.scroll.saturating_sub(n) };
    }

    /// The draw of the chat pane: the first row of `total` rows in a view of `h` rows. While the
    /// transcript has the keys (`on`), the view follows its cursor.
    pub fn fit(&mut self, total: usize, h: usize, on: bool) -> usize {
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

    /// `fit` for the rows that the transcript shows, in a view of `h` rows. The items of the view
    /// and of a screen above and below it get the counts of their render first (`Shown::settle`):
    /// the view, the cursor and the selection stay on their text while the counts arrive, and a
    /// view at the end stays at the end.
    pub fn fit_rows(&mut self, h: usize, on: bool) -> usize {
        let rows = self.transcript.rows().clone();
        let above = self.came_above(&rows);
        self.total = self.total.map(|t| t.saturating_add_signed(above));
        let mut start = self.fit(rows.len(), h, on);
        for _ in 0..super::shown::settles(h) {
            let (top, pinned) = (rows.place_of(start), self.scroll == 0);
            if !self.transcript.settle(super::shown::around(start, h)) {
                break;
            }
            self.total = Some(rows.len());
            self.scroll = if pinned { 0 } else { rows.len().saturating_sub(h).saturating_sub(rows.row_of(top)) };
            start = self.fit(rows.len(), h, on);
        }
        self.top = Some((rows.place_of(start), start));
        start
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

    /// A click on row `y` and column `x` of a view of `h` rows: the transcript gets the keys, with
    /// the cursor under the pointer, so the view does not move (PANES-46).
    fn click(&mut self, y: usize, h: usize, x: usize) {
        let (row, col) = self.under(y, h, x);
        self.transcript.enter_at(row, col);
    }

    /// A drag to row `y` and column `x` of a view of `h` rows: the selection grows to the char
    /// there (PANES-50).
    fn drag(&mut self, y: usize, h: usize, x: usize) {
        let (row, col) = self.under(y, h, x);
        self.transcript.drag_to(row, col);
    }

    /// The row and the char of the transcript at row `y` and column `x` of a view of `h` rows.
    fn under(&self, y: usize, h: usize, x: usize) -> (usize, usize) {
        let rows = self.transcript.rows();
        let row = (self.view_start(rows.len(), h) + y).min(rows.len().saturating_sub(1));
        (row, rows.text(row).map_or(0, |r| crate::text::select::col_at(&r, x)))
    }

    /// The rows to draw of the thread `key` at `width`, and the number of new rows below them.
    /// While `hold`, the rows stay as they were (PANES-51); the transcript gets them.
    pub fn view_rows(&mut self, key: &str, width: usize, hold: bool, live: Shown) -> (Shown, usize) {
        // Another thread or width has other rows: the place of the first row is not of them.
        let other = self.freeze.moved(key, width) || self.freeze.again();
        if self.freeze.moved(key, width) {
            self.top = None;
        }
        self.keep_places();
        let rows = self.freeze.view((key, width), hold, live, &mut self.transcript);
        // The same thread with other sums, or with the counts that came: the cursor on its text.
        if let Some(places) = self.kept.take().filter(|_| !other) {
            self.transcript.put(places);
        }
        rows
    }

    /// The transcript lets the rows of the last fit go, unless they are frozen:
    /// the next rows of the thread then change its list of items in place, with no copy
    /// (BUDGET-1). The next fit (`view_rows`) gives it the rows again; each key, paste and pointer
    /// event comes with a fit first.
    pub fn release_rows(&mut self) {
        if !self.freeze.holds() {
            self.keep_places();
            self.transcript.release_rows();
        }
    }

    /// The places of the cursor and the selection in the rows that the transcript has, while it
    /// has the keys: they hold through the rows that it gets next.
    fn keep_places(&mut self) {
        if self.transcript.on() && self.kept.is_none() && !self.transcript.rows().is_empty() {
            self.kept = Some(self.transcript.places());
        }
    }

    /// The selected text of the transcript, or the message under its cursor: the rows of the
    /// selection get the counts of their render first.
    pub fn selected_text(&mut self) -> String {
        self.transcript.settle_selection();
        self.transcript.text()
    }

    /// Before the rows of a fit: the transcript lets its rows go (`release_rows`), or, when it got
    /// the keys since the last fit (`hold`), freezes them as they are: the fit counts rows of the
    /// thread, and the cursor is a row of the rows that the last frame showed (PANES-46, PANES-51).
    pub fn before_fit(&mut self, hold: bool) {
        if hold && !self.freeze.holds() && self.transcript.rows().shared() {
            let rows = self.transcript.rows().frozen();
            self.freeze.keep(rows.clone());
            self.transcript.show_rows(rows);
        }
        self.release_rows();
    }

    /// The rows of the last fit are the rows of the thread that the cache of the view follows:
    /// the scroll and the places of `update` are in their sums, so a draw shall not change them
    /// (VIEW-1, MSG-4). Frozen rows have sums of their own, and an event of the agent lets the
    /// rows go until the next fit.
    pub fn shares_rows(&self) -> bool {
        !self.freeze.holds() && self.transcript.rows().shared()
    }

    /// What `view_rows` gives for the same input, with no change of the state.
    pub fn peek_rows(&self, key: &str, width: usize, hold: bool, live: Shown) -> (Shown, usize) {
        self.freeze.peek((key, width), hold, live)
    }
}

#[cfg(test)]
#[path = "chat_view_tests.rs"]
mod tests;
