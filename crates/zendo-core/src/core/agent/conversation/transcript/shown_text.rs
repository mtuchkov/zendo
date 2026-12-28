//! The rows of the transcript as text for a reader: the text of a row and of the rows around it,
//! the shell blocks and the steps on the rows, the source of a message of the agent under a place,
//! whose markdown links show only their text (LINK-1, LINK-8), and all rows for a test.
use super::ItemInks;
use super::{Item, Local, Of, Shown, item_row, row_text};
use crate::text::markdown;
use crate::text::rejoin::{self, Cont, Part};
use std::borrow::Cow;
use std::ops::Range;

/// The map of the editor from a place in the rows of a text to its source (NOTE-28): the rows, the
/// first row of each source line, whether each row is code and whether it is a note, the source
/// lines and the place; it gives the line and the char of the source.
pub type SourceMap = fn(
    &Vec<String>,
    &Vec<usize>,
    (&Vec<bool>, &Vec<bool>),
    &[String],
    (usize, usize),
) -> (usize, usize);

impl<'a> Shown<'a> {
    /// The source line of the message of the agent at the place `(row, char)` of the transcript,
    /// and the char there: the transcript shows the markdown of the message, which hides the
    /// target of a link and wraps a long address over rows (LINK-1, LINK-8). None on a row of
    /// another item or after the items. `map` maps the rows of the message to its source.
    pub fn source_at(&self, (row, col): (usize, usize), map: SourceMap) -> Option<(String, usize)> {
        let laid = self.laid?;
        let i = laid.item_of(row)?;
        let Some(Item::Agent(text)) = self.items?.get(i) else {
            return None;
        };
        // The rows of the message as the transcript lays them (`agent_laid`).
        let lines = markdown::plain(text.trim_end());
        let inked = markdown::inked_light(&lines, laid.width());
        let shown: Vec<String> = inked.lines.iter().map(|r| r.text.clone()).collect();
        let src: Vec<String> = lines.iter().map(|(l, _)| l.clone()).collect();
        let no_notes = vec![false; shown.len()];
        let at = (row - laid.first(i), col);
        // The rows of a message are no rows of the editor: the map of the editor takes them as
        // plain rows (NOTE-28).
        let (line, char) = map(&shown, &inked.rows, (&inked.code, &no_notes), &src, at);
        Some((src.get(line)?.clone(), char))
    }

    /// The text of all rows: for a test.
    pub fn texts(&self) -> Vec<String> {
        (0..self.len()).filter_map(|r| self.text(r)).collect()
    }

    /// The text of row `row`; none past the last row.
    pub fn text(&self, row: usize) -> Option<String> {
        match self.of(row) {
            Of::Item(i, k) => Some(
                item_row(self, &self.rows_of(i), i, k)
                    .map(|row| row.text.clone())
                    .unwrap_or_default(),
            ),
            Of::After(k) => Some(self.after_row(k).text.clone()),
            Of::Past => None,
        }
    }

    /// How row `row` continues the row above it where the wrap broke a line of the text; none
    /// for a row that starts a line, and past the last row (PANES-70).
    pub fn cont(&self, row: usize) -> Option<Cont> {
        match self.of(row) {
            Of::Item(i, k) => item_row(self, &self.rows_of(i), i, k).and_then(|row| row.cont),
            Of::After(k) => self.after_row(k).cont,
            Of::Past => None,
        }
    }

    /// The text of row `row` and how it continues the row above it, from one read of the rows of
    /// its item (BUDGET-1); none past the last row.
    pub fn text_cont(&self, row: usize) -> Option<(String, Option<Cont>)> {
        match self.of(row) {
            Of::Item(i, k) => Some(
                item_row(self, &self.rows_of(i), i, k)
                    .map(|row| (row.text.clone(), row.cont))
                    .unwrap_or_default(),
            ),
            Of::After(k) => {
                let row = self.after_row(k);
                Some((row.text.clone(), row.cont))
            }
            Of::Past => None,
        }
    }

    /// The line of the text that holds the place `(row, char)`, with the char of the place in
    /// it: the rows that the wrap broke joined as the source holds them, so that a path or a link
    /// over several rows is whole (PANES-71). None past the last row.
    /// Each row of the line is read once (BUDGET-1).
    pub fn line_at(&self, (row, col): (usize, usize)) -> Option<(String, usize)> {
        let here = self.text_cont(row)?;
        // Up while a row continues the row above it, down while the next row continues.
        let mut texts = vec![here];
        let mut first = row;
        while first > 0 && texts[0].1.is_some() {
            first -= 1;
            texts.insert(0, self.text_cont(first).unwrap_or_default());
        }
        let below = (row + 1..)
            .map_while(|r| self.text_cont(r))
            .take_while(|(_, cont)| cont.is_some());
        texts.extend(below);
        let parts: Vec<Part> = texts.iter().map(|(t, c)| Part::whole(t, *c)).collect();
        Some(rejoin::joined_at(&parts, (row - first, col)))
    }

    /// The item of row `row`, when the row is of an item, with its rows and its first row.
    fn part_at(&self, row: usize) -> Option<(usize, Cow<'a, ItemInks>, usize)> {
        let laid = self.laid?;
        laid.item_of(row)
            .map(|i| (i, self.rows_of(i), laid.first(i)))
    }

    /// The shell blocks that start in the rows `rows`.
    pub fn blocks_in(&self, rows: Range<usize>) -> Vec<(usize, usize, String)> {
        let Some(laid) = self.laid else {
            return Vec::new();
        };
        let blocks = |i: usize| {
            self.rows_of(i)
                .blocks
                .iter()
                .map(|(a, z, c)| (a + laid.first(i), z + laid.first(i), c.clone()))
                .collect::<Vec<_>>()
        };
        laid.items_in(rows.clone())
            .flat_map(blocks)
            .filter(|(a, ..)| rows.contains(a))
            .collect()
    }

    /// The command of the shell block over row `row`.
    pub fn block_at(&self, row: usize) -> Option<String> {
        let (_, rows, first) = self.part_at(row)?;
        rows.blocks
            .iter()
            .find(|(a, b, _)| (a + first..b + first).contains(&row))
            .map(|(.., c)| c.clone())
    }

    /// The item and the step at row `row`, when a step is there.
    pub fn step_at(&self, row: usize) -> Option<(usize, Option<usize>)> {
        let (i, rows, first) = self.part_at(row)?;
        rows.steps
            .iter()
            .find(|(r, _)| r + first == row)
            .map(|(_, u)| (i, *u))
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
            (0..rows.rows.len())
                .rev()
                .find(|&k| text(&row_text(self, &rows, i, k)))
                .map(|k| laid.first(i) + k)
        };
        (0..laid.len()).rev().find_map(last).unwrap_or(0)
    }

    /// The rows of the item of row `row` as text, or the rows after the items.
    pub fn around(&self, row: usize) -> Local {
        let (first, mut rows) = match self.part_at(row) {
            Some((i, r, first)) => (
                first,
                (0..r.rows.len())
                    .map(|k| row_text(self, &r, i, k))
                    .collect::<Vec<_>>(),
            ),
            None => (
                self.item_rows(),
                (0..self.after.len())
                    .map(|k| self.after_row(k).text.clone())
                    .collect(),
            ),
        };
        rows.insert(0, String::new());
        rows.push(String::new());
        Local { first, rows }
    }
}
