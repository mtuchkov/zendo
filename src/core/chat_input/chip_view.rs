//! The chip window: what a chip of the chat input brings, after a double-click (CLAUDE-48 to
//! CLAUDE-53); and the choice of the open document above the input (CLAUDE-54 to CLAUDE-56).
use super::Composer;
use crate::core::shared::Ticket;
use std::time::{Duration, Instant};

/// Two clicks on one chip within this time are a double-click.
pub const DOUBLE_CLICK: Duration = Duration::from_millis(500);

/// The chip window: the label of the chip, its lines (the text, and true for a dim line), the
/// scroll in lines, and the style of the chip: 0 a text or a file, 1 text from the chat, 2 an
/// error.
#[derive(Clone, Debug, PartialEq)]
pub struct ChipView {
    pub label: String,
    pub lines: Vec<(String, bool)>,
    /// The width of each line, and of the widest one, measured once when the text comes: a frame
    /// does not measure a text of up to 1 MB again (BUDGET-1, W2R-1).
    pub widths: Vec<usize>,
    pub widest: usize,
    pub scroll: usize,
    pub style: usize,
}

impl ChipView {
    /// The window of the chip `label` with the lines `lines` in the style `style`, at its top.
    pub fn new(label: String, lines: Vec<(String, bool)>, style: usize) -> Self {
        let widths: Vec<usize> = lines.iter().map(|(l, _)| unicode_width::UnicodeWidthStr::width(l.as_str())).collect();
        let widest = widths.iter().copied().max().unwrap_or(0);
        ChipView { label, lines, widths, widest, scroll: 0, style }
    }
}

/// The lines of a context: the quoted text plain, without `> `; the line of its source dim.
pub fn context_lines(ctx: &str) -> Vec<(String, bool)> {
    ctx.lines().map(|l| match l.strip_prefix("> ").or((l == ">").then_some("")) {
        Some(q) => (q.to_string(), false),
        None => (l.to_string(), true),
    }).collect()
}

/// A stamp of a text: it changes when the text changes.
pub(crate) fn text_stamp(text: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

impl Composer {
    pub fn view(&self) -> Option<&ChipView> {
        self.view.as_ref()
    }

    pub(in crate::core::chat_input) fn close_view(&mut self) {
        self.view = None;
    }

    /// The ticket for the file of a chip that the runtime opens now (TICKET-4).
    pub(in crate::core::chat_input) fn open_view(&mut self) -> Ticket {
        self.opening.start().0
    }

    /// The answer for the file of a chip: true when it is for the chip that was opened last
    /// (TICKET-5).
    pub(in crate::core::chat_input) fn view_opened(&mut self, ticket: Ticket) -> bool {
        self.opening.resolve(ticket, ())
    }

    /// Scroll the text of the chip window by `by` lines.
    pub(in crate::core::chat_input) fn scroll_view(&mut self, by: isize) {
        if let Some(v) = &mut self.view {
            v.scroll = v.scroll.saturating_add_signed(by).min(v.lines.len().saturating_sub(1));
        }
    }

    /// A click on the chip `label` at `now`: true when it is the second one of a double-click.
    pub(in crate::core::chat_input) fn double_click(&mut self, label: &str, now: Instant) -> bool {
        let double = self.last_click.as_ref().is_some_and(|(l, t)| l == label && now.duration_since(*t) < DOUBLE_CLICK);
        self.last_click = (!double).then(|| (label.to_string(), now));
        double
    }

    /// The open document `id` with the stamp of its text goes with the question (CLAUDE-55).
    pub(crate) fn doc_selected(&self, id: &str, stamp: u64) -> bool {
        self.doc_skip.as_ref().is_none_or(|(i, s)| i != id || *s != stamp)
    }

    pub(in crate::core::chat_input) fn toggle_doc(&mut self, id: &str, stamp: u64) {
        self.doc_skip = if self.doc_selected(id, stamp) { Some((id.to_string(), stamp)) } else { None };
    }

    /// Another document or another text: the choice goes, and the document is selected again
    /// (CLAUDE-56).
    pub(in crate::core::chat_input) fn sync_doc(&mut self, id: &str, stamp: u64) {
        if self.doc_selected(id, stamp) {
            self.doc_skip = None;
        }
    }
}

#[cfg(test)]
#[path = "chip_view_tests.rs"]
mod tests;
