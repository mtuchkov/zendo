//! The rows of the transcript as text for a reader: the source of a message of the agent under a
//! place, whose markdown links show only their text (LINK-1, LINK-8), and all rows for a test.
use super::{Item, Shown};
use crate::text::markdown;
use crate::core::app::cursor_map;

impl Shown<'_> {
    /// The source line of the message of the agent at the place `(row, char)` of the transcript,
    /// and the char there: the transcript shows the markdown of the message, which hides the
    /// target of a link and wraps a long address over rows (LINK-1, LINK-8). None on a row of
    /// another item or after the items.
    pub fn source_at(&self, (row, col): (usize, usize)) -> Option<(String, usize)> {
        let laid = self.laid?;
        let i = laid.item_of(row)?;
        let Some(Item::Agent(text)) = self.items?.get(i) else { return None };
        // The rows of the message as the transcript lays them (`agent_laid`).
        let lines = markdown::plain(text.trim_end());
        let inked = markdown::inked_light(&lines, laid.width());
        let shown: Vec<String> = inked.lines.iter().map(|r| r.text.clone()).collect();
        let src: Vec<&str> = lines.iter().map(|(l, _)| l.as_str()).collect();
        let no_notes = vec![false; shown.len()];
        let at = (row - laid.first(i), col);
        let (line, char) = cursor_map::shown_to_source_in(&shown, &inked.rows, (&inked.code, &no_notes), &src, at);
        Some((src.get(line)?.to_string(), char))
    }

    /// The text of all rows: for a test.
    pub fn texts(&self) -> Vec<String> {
        (0..self.len()).filter_map(|r| self.text(r)).collect()
    }
}
