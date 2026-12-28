//! The facts of the chat input of each slot, for its parent (COMP-2, pattern 4 of
//! docs/guides/elm-refactoring.md): each query takes the slot `n` and facts, and gives a fact,
//! never a part of the input. The parent decides with them; what the screen draws is in
//! `shown.rs`.
use super::{ChatPane, Composer};
use crate::core::shared::chip_text::chip_ranges;
use crate::core::shared::history::SavedChip;
use std::path::PathBuf;

impl ChatPane {
    /// The text of the input of slot `n`, its lines joined with `\n`.
    pub fn input_text(&self, n: usize) -> String {
        self.composer(n).text()
    }

    /// The input of slot `n` has no text; it can still have a context.
    pub fn input_empty(&self, n: usize) -> bool {
        self.composer(n).empty()
    }

    /// The input of slot `n` has no text and no context: nothing would go (SPEC-9).
    pub fn input_blank(&self, n: usize) -> bool {
        self.composer(n).is_blank()
    }

    /// The rows of the text of the input of slot `n`, wrapped at `width` chars: one at least.
    pub fn input_rows(&self, n: usize, width: usize) -> usize {
        self.composer(n).rows(width)
    }

    /// The cursor of the input of slot `n`: its line and its char in the line.
    pub fn input_cursor(&self, n: usize) -> (usize, usize) {
        self.composer(n).cursor()
    }

    /// Text is selected in the input of slot `n` (PANES-37).
    pub fn input_selected(&self, n: usize) -> bool {
        self.composer(n).selected()
    }

    /// The selected text of the input of slot `n`, while some is selected (TEXT-4).
    pub fn input_selection(&self, n: usize) -> Option<String> {
        self.composer(n).selection()
    }

    /// The cursor of the input of slot `n` is in a code block: `enter` is a new line (TEXT-10).
    pub fn in_code(&self, n: usize) -> bool {
        self.composer(n).in_code()
    }

    /// The date selector of the input of slot `n` is open (TEXT-15).
    pub fn date_open(&self, n: usize) -> bool {
        self.composer(n).dating()
    }

    /// The message of the input of slot `n` as the history keeps it: its text, and the text chips
    /// that it shows (HISTORY-1, HISTORY-7).
    pub fn history_entry(&self, n: usize) -> (String, Vec<SavedChip>) {
        self.composer(n).history_entry()
    }

    /// The labels of the chips of the input of slot `n`, in their order.
    pub fn chip_labels(&self, n: usize) -> Vec<String> {
        let chips = self.composer(n).chips();
        chips.iter().map(|c| c.label.clone()).collect()
    }

    /// The files and images of the chips of the input of slot `n` (CLAUDE-57).
    pub fn chip_files(&self, n: usize) -> Vec<PathBuf> {
        let chips = self.composer(n).chips().iter();
        let files = chips.filter_map(|c| c.attach.as_ref());
        files.map(|a| a.path().to_path_buf()).collect()
    }

    /// The text that the chip `label` of the input of slot `n` brings, when it brings one.
    pub fn chip_text(&self, n: usize, label: &str) -> Option<String> {
        let chips = self.composer(n).chips();
        let chip = chips.iter().find(|c| c.label == label)?;
        chip.context.clone()
    }

    /// The file or image of the chip `label` of the input of slot `n`, when it has one.
    pub fn chip_file(&self, n: usize, label: &str) -> Option<PathBuf> {
        let chips = self.composer(n).chips();
        let attach = chips.iter().find(|c| c.label == label)?.attach.as_ref()?;
        Some(attach.path().to_path_buf())
    }

    /// An image waits for the next question of slot `n` (CLAUDE-37).
    pub fn sends_image(&self, n: usize) -> bool {
        self.composer(n).sends_image()
    }

    /// What the context of the input of slot `n` is about, while it has one: "the changes", "the
    /// selection", or empty when no one said.
    pub fn context_about(&self, n: usize) -> Option<&'static str> {
        let c = self.composer(n);
        c.has_context().then(|| c.about())
    }

    /// The file suggestions of `@` show under the input of slot `n` (CLAUDE-22).
    pub fn at_open(&self, n: usize) -> bool {
        self.composer(n).at().is_some()
    }

    /// The suggestions of the slash commands show under the input of slot `n` (ADR 0027).
    pub fn slash_open(&self, n: usize) -> bool {
        self.composer(n).slash().open
    }

    /// The rows that the suggestions under the input of slot `n` take: up to `AT_ROWS`, one for
    /// the line that says that none matches, none while no suggestion shows.
    pub fn pick_rows(&self, n: usize) -> usize {
        let c = self.composer(n);
        let slash = c.slash();
        let hits = c.at().map(|p| p.hits.len());
        match hits.or(slash.open.then_some(slash.hits.len())) {
            Some(len) => len.clamp(1, super::AT_ROWS),
            None => 0,
        }
    }

    /// The names of the slash commands that the input of slot `n` knows (ADR 0027).
    pub fn slash_commands(&self, n: usize) -> Vec<String> {
        let commands = &self.composer(n).slash().commands;
        commands.iter().map(|c| c.name.clone()).collect()
    }

    /// The chat tool with the cursor of the input of slot `n` (TOOLS-6, TOOLS-8).
    pub fn tools_cursor(&self, n: usize) -> Option<usize> {
        self.composer(n).tools().cursor()
    }

    /// The open document `id` goes with the next question of slot `n` (TOOLS-3).
    pub fn doc_selected(&self, n: usize, id: &str) -> bool {
        self.composer(n).tools().doc_selected(id)
    }

    /// The chip window of the input of slot `n` is open (CLAUDE-48).
    pub fn chip_window_open(&self, n: usize) -> bool {
        self.composer(n).chip_view().is_some()
    }

    /// The scroll of the chip window of slot `n`: the line of its top row, and the first byte of
    /// that row in the line (CLAUDE-50).
    pub fn chip_window_scroll(&self, n: usize) -> Option<(usize, usize)> {
        let v = self.composer(n).chip_view()?;
        Some((v.scroll, v.at))
    }
}

/// The reads of the editor of an input, which only the input makes: the facts and the views of the
/// pane go through them.
impl Composer {
    fn text(&self) -> String {
        self.input().text()
    }

    fn empty(&self) -> bool {
        self.input().is_empty()
    }

    fn rows(&self, width: usize) -> usize {
        self.input().segments_kept(width, chip_ranges).len().max(1)
    }

    fn cursor(&self) -> (usize, usize) {
        let e = self.input();
        (e.row, e.col)
    }

    fn selected(&self) -> bool {
        self.input().selection().is_some()
    }

    fn selection(&self) -> Option<String> {
        self.input().selected_text()
    }

    fn dating(&self) -> bool {
        self.input().date.is_some()
    }
}

#[cfg(test)]
#[path = "facts_tests.rs"]
mod tests;
