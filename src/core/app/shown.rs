//! The rows of the transcript as the cursor and the view read them (MODEL-7, VIEW-1, VIEW-4): the
//! laid rows of the items of a thread in its model, or in its frozen copy, each item with an empty
//! row after it, then the rows after the items (the state of the turn, the queue, the agent). The
//! sums of the model find the item of a row by a binary search. A read changes nothing, and the
//! time of a run of tools goes into the place of its clock. An item whose rows the model does not
//! hold shows the rows of its count empty in the view (VIEW-4, VIEW-7): the next cycle lays it.
//! The steps of `update` that read rows out of the window lay such an item for the read alone.
//! The rows after the items keep places for what changes with the time or the keymap, which a read
//! fills at its time and, when it has one, from the keymap (VIEW-8, KEYMAP-11).
use super::Rows;
use crate::core::shared::{At, Item, Items};
use crate::core::transcript::laid::Laid;
pub use crate::core::transcript::laid::RowPlace;
use crate::core::transcript::lay::{ItemInks, after::fill, chat_doc, item_inked, steps::shown_time};
use crate::text::decor::{Ask, Decor};
use crate::text::ink::Row;
use ratatui::text::Line;
use std::{borrow::Cow, ops::Range};

/// The rows of a transcript: the laid items with the sums of their rows, and the rows after them.
#[derive(Clone, Copy)]
pub struct Shown<'a> {
    laid: Option<&'a Laid>,
    items: Option<&'a Items>,
    after: &'a [Row],
    /// The time of the clock of a run of tools that runs, and of the places of the rows after the
    /// items.
    now: Option<At>,
    /// The keymap that names the keys in the rows after the items at the draw.
    keys: Option<&'a crate::keys::Keymap>,
    /// The names of the keys of the rows after the items at their fit: the steps of `update` read
    /// them (KEYMAP-11).
    names: &'a [(&'static str, String)],
    /// A read of an item with no rows lays it for the read: a step of `update`, not the view.
    lays: bool,
    /// The cache of the view, whose kinds the view puts on the code of the messages (DOC-3).
    decor: Option<&'a Decor>,
}

/// The rows of one item as text, with an empty row before them and the empty row after them: a
/// table of a message is in its item (PANES-34).
pub struct Local {
    /// The row of the transcript of `rows[1]`.
    first: usize,
    pub rows: Vec<String>,
}

impl Local {
    /// The place `(row, char)` of the transcript in `rows`: a row above the item is the empty row
    /// before it, a row below it is past the end.
    pub fn inside(&self, (row, col): (usize, usize)) -> (usize, usize) {
        ((row + 1).saturating_sub(self.first).min(self.rows.len()), col)
    }

    /// The place in the transcript of the place `(row, char)` of `rows`.
    pub fn outside(&self, (row, col): (usize, usize)) -> (usize, usize) {
        ((row + self.first).saturating_sub(1), col)
    }
}

/// What a row of the transcript is.
enum Of {
    /// The row `k` of the item `i`; past its count, the empty row after it.
    Item(usize, usize),
    /// A row after the items.
    After(usize),
    Past,
}

impl<'a> Shown<'a> {
    /// The items `items` with their laid rows `laid`, then the rows `after`; a run of tools that
    /// runs shows its time at `now`.
    pub fn new(laid: &'a Laid, items: &'a Items, after: &'a [Row], now: Option<At>) -> Shown<'a> {
        Shown { laid: Some(laid), items: Some(items), after, now, keys: None, names: &[], lays: false, decor: None }
    }

    /// The same rows for a step of `update`: a read of an item with no rows lays it for the read.
    pub fn laying(self) -> Shown<'a> {
        Shown { lays: true, ..self }
    }

    /// The same rows for the view: an item with no rows shows empty rows (VIEW-4, VIEW-7).
    pub fn drawn(self) -> Shown<'a> {
        Shown { lays: false, ..self }
    }

    /// Rows that are not of items, with their places at `now`.
    pub fn lines(after: &'a [Row], now: Option<At>) -> Shown<'a> {
        Shown { laid: None, items: None, after, now, keys: None, names: &[], lays: false, decor: None }
    }

    /// The same rows with the names of the keys of `keys` in their places (KEYMAP-11).
    pub fn keyed(self, keys: &'a crate::keys::Keymap) -> Shown<'a> {
        Shown { keys: Some(keys), ..self }
    }

    /// The same rows with the kinds of the code of their messages in `decor` (DOC-3).
    pub fn lit(self, decor: &'a Decor) -> Shown<'a> {
        Shown { decor: Some(decor), ..self }
    }

    /// The asks for the highlight of the code of the held messages of the rows `rows` (ASYNC-4).
    pub fn asks(&self, rows: Range<usize>) -> Vec<Ask> {
        let local = |laid: &Laid, i: usize| rows.start.saturating_sub(laid.first(i))..rows.end.saturating_sub(laid.first(i));
        self.laid.into_iter().flat_map(|laid| laid.items_in(rows.clone()).filter_map(move |i| Some(laid.rows_of(i)?.code.asks(chat_doc(self.items, i), local(laid, i))))).flatten().collect()
    }

    /// The same rows with the names `names` of the keys of the fit in their places, for the steps
    /// of `update`.
    pub fn named(self, names: &'a [(&'static str, String)]) -> Shown<'a> {
        Shown { names, ..self }
    }

    /// The row `k` after the items, with what changes with the time and the keymap in its places.
    fn after_row(&self, k: usize) -> Cow<'a, Row> {
        let row = &self.after[k];
        if row.places.is_empty() {
            return Cow::Borrowed(row);
        }
        let held = |action: &str| self.names.iter().find(|(a, _)| *a == action).map(|(_, name)| name.clone());
        let key = |action: &str| self.keys.map_or_else(|| held(action), |keys| keys.key(crate::keys::Pane::Chat, action));
        Cow::Owned(row.clone().with_places(|place| fill(place, self.now.map(|now| now.instant), key)))
    }

    /// The rows of the items, with the empty row after each.
    fn item_rows(&self) -> usize {
        self.laid.map_or(0, Laid::rows)
    }

    pub fn len(&self) -> usize {
        self.item_rows() + self.after.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The items and the sums of their rows; none of the rows of no items: `read` gets empty ones.
    fn with_laid<R>(&self, read: impl FnOnce(&Laid) -> R) -> R {
        match self.laid {
            Some(laid) => read(laid),
            None => read(&Laid::default()),
        }
    }

    fn of(&self, row: usize) -> Of {
        let n = self.item_rows();
        match (self.laid, row.checked_sub(n)) {
            (_, Some(k)) if k < self.after.len() => Of::After(k),
            (_, Some(_)) | (None, None) => Of::Past,
            (Some(laid), None) => laid.item_of(row).map_or(Of::Past, |i| Of::Item(i, row - laid.first(i))),
        }
    }

    /// The rows of item `i`: the ones of the model; else, for a step of `update`, laid now for
    /// this read, and for the view none, so its rows show empty.
    fn rows_of(&self, i: usize) -> Cow<'a, ItemInks> {
        let Some(laid) = self.laid else { return Cow::Owned(ItemInks::default()) };
        match laid.rows_of(i) {
            Some(rows) => Cow::Borrowed(rows),
            None if self.lays => Cow::Owned(self.items.and_then(|items| items.get(i)).map(|it| item_inked(it, laid.width())).unwrap_or_default()),
            None => Cow::Owned(ItemInks::default()),
        }
    }

    /// The time that the run of tools `i` shows: the time that it took, or the time since it
    /// started.
    fn clock(&self, i: usize) -> Option<String> {
        let Item::Tools { started, took, .. } = self.items?.get(i)? else { return None };
        Some(shown_time(took.unwrap_or_else(|| self.now.map_or_else(Default::default, |now| now.since(*started)))))
    }

    /// The text of row `row`; none past the last row.
    pub fn text(&self, row: usize) -> Option<String> {
        match self.of(row) {
            Of::Item(i, k) => Some(item_row(self, &self.rows_of(i), i, k).map(|row| row.text.clone()).unwrap_or_default()),
            Of::After(k) => Some(self.after_row(k).text.clone()),
            Of::Past => None,
        }
    }

    /// The place of row `row`: its item and the row in it.
    pub fn place_of(&self, row: usize) -> RowPlace {
        let len = self.len();
        self.with_laid(|laid| laid.place_of(row.min(len)))
    }

    /// The row of `place` now.
    pub fn row_of(&self, place: RowPlace) -> usize {
        self.with_laid(|laid| laid.row_of(place))
    }

    /// The rows from the first row of the last item of `old` to the end, less the same rows of
    /// `old`: the rows that came below `old` (PANES-53). The counts of earlier items, which may
    /// be guesses in one and counted in the other, do not count.
    pub fn new_below(&self, old: &Shown) -> usize {
        let Some(last) = old.laid.and_then(Laid::last_item) else { return self.len().saturating_sub(old.len()) };
        (self.len().saturating_sub(self.row_of(last))).saturating_sub(old.len() - old.row_of(last))
    }

    /// The rows `rows` in the colors that `color` gives a row, with the places that start in them,
    /// in rows of the transcript: a draw copies only these rows.
    pub fn window(&self, rows: Range<usize>, color: impl Fn(&Row) -> Line<'static>) -> Rows {
        let rows = rows.start.min(self.len())..rows.end.min(self.len());
        let mut out = Rows::default();
        if let Some(laid) = self.laid {
            for i in laid.items_in(rows.clone()) {
                let (first, count, r) = (laid.first(i), laid.count_at(i), self.rows_of(i));
                let inside = |r: &usize| rows.contains(&(r + first));
                let shown = rows.start.max(first) - first..(rows.end - first).min(count + 1);
                let lit = self.decor.filter(|_| !r.code.is_empty()).map(|decor| r.code.lit(decor, chat_doc(self.items, i), shown.clone()));
                out.lines.extend(shown.map(|k| item_row(self, &r, i, k).map_or_else(Line::default, |row| color(&r.painted(lit.as_ref(), k, row)))));
                out.blocks.extend(r.blocks.iter().filter(|(a, ..)| inside(a)).map(|(a, z, c)| (a + first, z + first, c.clone())));
                out.steps.extend(r.steps.iter().filter(|(row, _)| inside(row)).map(|(row, u)| (row + first, i, *u)));
                out.chips.extend(r.chips.iter().filter(|(row, ..)| inside(row)).map(|(row, x, w, c)| (row + first, *x, *w, c.clone())));
            }
        }
        let at = self.item_rows();
        out.lines.extend((rows.start.max(at) - at..rows.end.max(at) - at).map(|k| color(&self.after_row(k))));
        out
    }

    /// The item of row `row`, when the row is of an item, with its rows and its first row.
    fn part_at(&self, row: usize) -> Option<(usize, Cow<'a, ItemInks>, usize)> {
        let laid = self.laid?;
        laid.item_of(row).map(|i| (i, self.rows_of(i), laid.first(i)))
    }

    /// The shell blocks that start in the rows `rows`.
    pub fn blocks_in(&self, rows: Range<usize>) -> Vec<(usize, usize, String)> {
        let Some(laid) = self.laid else { return Vec::new() };
        let blocks = |i: usize| self.rows_of(i).blocks.iter().map(|(a, z, c)| (a + laid.first(i), z + laid.first(i), c.clone())).collect::<Vec<_>>();
        laid.items_in(rows.clone()).flat_map(blocks).filter(|(a, ..)| rows.contains(a)).collect()
    }

    /// The command of the shell block over row `row`.
    pub fn block_at(&self, row: usize) -> Option<String> {
        let (_, rows, first) = self.part_at(row)?;
        rows.blocks.iter().find(|(a, b, _)| (a + first..b + first).contains(&row)).map(|(.., c)| c.clone())
    }

    /// The item and the step at row `row`, when a step is there.
    pub fn step_at(&self, row: usize) -> Option<(usize, Option<usize>)> {
        let (i, rows, first) = self.part_at(row)?;
        rows.steps.iter().find(|(r, _)| r + first == row).map(|(_, u)| (i, *u))
    }

    /// The last row with text; the first row when none has text.
    pub fn last_text(&self) -> usize {
        let text = |t: &str| !t.trim().is_empty();
        if let Some(k) = (0..self.after.len()).rposition(|k| text(&self.after_row(k).text)) {
            return self.item_rows() + k;
        }
        let Some(laid) = self.laid else { return 0 };
        let last = |i: usize| {
            let rows = self.rows_of(i);
            (0..rows.rows.len()).rev().find(|&k| text(&row_text(self, &rows, i, k))).map(|k| laid.first(i) + k)
        };
        (0..laid.len()).rev().find_map(last).unwrap_or(0)
    }

    /// The rows of the item of row `row` as text, or the rows after the items.
    pub fn around(&self, row: usize) -> Local {
        let (first, mut rows) = match self.part_at(row) {
            Some((i, r, first)) => (first, (0..r.rows.len()).map(|k| row_text(self, &r, i, k)).collect::<Vec<_>>()),
            None => (self.item_rows(), (0..self.after.len()).map(|k| self.after_row(k).text.clone()).collect()),
        };
        rows.insert(0, String::new());
        rows.push(String::new());
        Local { first, rows }
    }

    /// The text of all rows: for a test.
    pub fn texts(&self) -> Vec<String> {
        (0..self.len()).filter_map(|r| self.text(r)).collect()
    }

}

/// The row `k` of the item `i` of `shown`, whose rows are `rows`, with the time in the place of
/// its clock; none past the count of the item.
fn item_row<'r>(shown: &Shown, rows: &'r ItemInks, i: usize, k: usize) -> Option<Cow<'r, Row>> {
    let row = rows.rows.get(k).filter(|_| shown.laid.is_some_and(|laid| k < laid.count_at(i)))?;
    Some(match (row.clock, shown.clock(i)) {
        (Some(_), Some(time)) => Cow::Owned(row.clone().with_clock(&time)),
        _ => Cow::Borrowed(row),
    })
}

/// The text of the row `k` of the rows `rows` of the item `i`, whatever the count of the item.
fn row_text(shown: &Shown, rows: &ItemInks, i: usize, k: usize) -> String {
    match (rows.rows[k].clock, shown.clock(i)) {
        (Some(_), Some(time)) => rows.rows[k].clone().with_clock(&time).text,
        _ => rows.rows[k].text.clone(),
    }
}

#[cfg(test)]
#[path = "shown_tests.rs"]
pub(crate) mod tests;
