//! The chip window: what a chip of the chat input brings, after a double-click (CLAUDE-48 to
//! CLAUDE-53).
use super::Composer;
use crate::core::shared::Ticket;
use std::iter;
use std::time::{Duration, Instant};
use unicode_width::UnicodeWidthStr;

/// Two clicks on one chip within this time are a double-click.
pub const DOUBLE_CLICK: Duration = Duration::from_millis(500);

/// The chip window: the label of the chip, its lines (the text, and true for a dim line), the
/// scroll, and the style of the chip: 0 a text or a file, 1 text from the chat, 2 an error.
#[derive(Clone, Debug, PartialEq)]
pub struct ChipView {
    pub label: String,
    pub lines: Vec<(String, bool)>,
    /// The width of the widest line, measured once when the text comes: a frame does not measure
    /// a text of up to 1 MB again (BUDGET-1, W2R-1).
    pub widest: usize,
    /// The scroll: the line of the top row, and the first byte of that row in the line.
    pub scroll: usize,
    pub at: usize,
    pub style: usize,
    /// The row starts of a line for the moves up (W2R-13).
    starts: chip_rows::RowStarts,
}

impl ChipView {
    /// The window of the chip `label` with the lines `lines` in the style `style`, at its top.
    pub fn new(label: String, lines: Vec<(String, bool)>, style: usize) -> Self {
        let widest = lines.iter().map(|(l, _)| l.width()).max().unwrap_or(0);
        ChipView {
            label,
            lines,
            widest,
            scroll: 0,
            at: 0,
            style,
            starts: Default::default(),
        }
    }
}

/// The lines of a context: the quoted text plain, without `> `; the line of its source dim. The
/// cells of the rows of a table line up in columns (CLAUDE-48).
pub fn context_lines(ctx: &str) -> Vec<(String, bool)> {
    let lines = ctx
        .lines()
        .map(
            |l| match l.strip_prefix("> ").or((l == ">").then_some("")) {
                Some(q) => (q.to_string(), false),
                None => (l.to_string(), true),
            },
        )
        .collect();
    in_columns(lines)
}

/// The cells between two columns of a table in the chip window.
const CELL_GAP: usize = 2;
/// The cells of a leading tab of code in the chip window.
const TAB_INDENT: usize = 4;

/// The rows of a table, a tab between their cells (PANES-40), in columns: in each run of lines
/// with a tab, a cell is as wide as the widest cell of its column, and two spaces follow it. The
/// screen draws no tab, so without this the cells of a row run into one another. A run where each
/// tab leads its line is code, not a table: its tabs are indentation of a fixed width.
fn in_columns(mut lines: Vec<(String, bool)>) -> Vec<(String, bool)> {
    let tabbed = |l: &(String, bool)| l.0.contains('\t');
    let between_cells = |l: &(String, bool)| l.0.trim_start_matches('\t').contains('\t');
    lines
        .chunk_by_mut(|a, b| tabbed(a) && tabbed(b))
        .filter(|run| run.iter().any(tabbed))
        .for_each(|run| {
            if run.iter().any(between_cells) {
                let widths = column_widths(run.iter().map(|(l, _)| l.as_str()));
                run.iter_mut().for_each(|(l, _)| *l = padded(l, &widths));
            } else {
                run.iter_mut().for_each(|(l, _)| *l = indented(l));
            }
        });
    lines
}

/// `line` with each leading tab as `TAB_INDENT` spaces.
fn indented(line: &str) -> String {
    let code = line.trim_start_matches('\t');
    " ".repeat((line.len() - code.len()) * TAB_INDENT) + code
}

/// The width on the screen of the widest cell of each column of `rows`.
fn column_widths<'a>(rows: impl Iterator<Item = &'a str>) -> Vec<usize> {
    rows.flat_map(|row| row.split('\t').enumerate())
        .fold(Vec::new(), |mut widths, (i, cell)| {
            widths.resize(widths.len().max(i + 1), 0);
            widths[i] = widths[i].max(cell.width());
            widths
        })
}

/// The cells of `row` with the spaces that fill each cell but the last to the width of its column.
fn padded(row: &str, widths: &[usize]) -> String {
    let last = row.split('\t').count() - 1;
    row.split('\t')
        .zip(widths)
        .enumerate()
        .fold(String::new(), |mut out, (i, (cell, w))| {
            out.push_str(cell);
            if i < last {
                out.extend(iter::repeat_n(' ', w - cell.width() + CELL_GAP));
            }
            out
        })
}

impl Composer {
    /// The chip window, while it is open (CLAUDE-48).
    pub fn chip_view(&self) -> Option<&ChipView> {
        self.view.as_ref()
    }

    /// The window closes: the open of a file that waits ends; its ticket, which is cancelled
    /// (TICKET-7).
    pub(in crate::core::agent::conversation::chat_input::composer) fn close_view(
        &mut self,
    ) -> Option<Ticket> {
        self.view = None;
        self.opening.cancel()
    }

    /// The ticket for the file of a chip that the runtime opens now (TICKET-4), and the ticket of
    /// the open that it replaces, which is cancelled (TICKET-6).
    pub(in crate::core::agent::conversation::chat_input::composer) fn open_view(
        &mut self,
    ) -> (Ticket, Option<Ticket>) {
        self.opening.start()
    }

    /// The answer for the file of a chip: true when it is for the chip that was opened last
    /// (TICKET-5).
    pub(in crate::core::agent::conversation::chat_input::composer) fn view_opened(
        &mut self,
        ticket: Ticket,
    ) -> bool {
        self.opening.resolve(ticket, ())
    }

    /// Move the scroll of the chip window, in rows of `width` cells.
    pub(in crate::core::agent::conversation::chat_input::composer) fn scroll_view(
        &mut self,
        by: ChipMove,
        width: usize,
    ) {
        if let Some(v) = &mut self.view {
            v.scroll_rows(by, width);
        }
    }

    /// A click on the chip `label` at `now`: true when it is the second one of a double-click.
    pub(in crate::core::agent::conversation::chat_input::composer) fn double_click(
        &mut self,
        label: &str,
        now: Instant,
    ) -> bool {
        let double = self
            .last_click
            .as_ref()
            .is_some_and(|(l, t)| l == label && now.duration_since(*t) < DOUBLE_CLICK);
        self.last_click = (!double).then(|| (label.to_string(), now));
        double
    }
}

#[path = "chip_rows.rs"]
mod chip_rows;
pub use chip_rows::ChipMove;

#[cfg(test)]
#[path = "chip_view_tests.rs"]
mod tests;
