//! The chat inputs as the conversation publishes them: the facts of the input of each slot and the
//! views of what the screen draws, as plain data of `shared::input_view` (COMP-2, COMP-11).
use super::Conversation;
use crate::core::shared::history::SavedChip;
use crate::core::shared::input_view::{ChipHead, InputView, Picks};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Instant;

impl Conversation {
    /// The input of slot `n` holds a pasted image, which goes as a link where the agent takes no
    /// image (CLAUDE-37).
    pub(in crate::core::agent) fn sends_image(&self, n: usize) -> bool {
        self.chat.sends_image(n)
    }

    /// The text of the input of slot `n`, its lines joined with `\n`.
    pub(in crate::core::agent) fn input_text(&self, n: usize) -> String {
        self.chat.input_text(n)
    }

    /// The input of slot `n` has no text; it can still have a context.
    pub(in crate::core::agent) fn input_empty(&self, n: usize) -> bool {
        self.chat.input_empty(n)
    }

    /// The input of slot `n` has no text and no context: nothing would go (SPEC-9).
    pub(in crate::core::agent) fn input_blank(&self, n: usize) -> bool {
        self.chat.input_blank(n)
    }

    /// The rows of the text of the input of slot `n`, wrapped at `width` chars: one at least.
    pub(in crate::core::agent) fn input_rows(&self, n: usize, width: usize) -> usize {
        self.chat.input_rows(n, width)
    }

    /// The cursor of the input of slot `n`: its line and its char in the line.
    pub(in crate::core::agent) fn input_cursor(&self, n: usize) -> (usize, usize) {
        self.chat.input_cursor(n)
    }

    /// Text is selected in the input of slot `n` (PANES-37).
    pub(in crate::core::agent) fn input_selected(&self, n: usize) -> bool {
        self.chat.input_selected(n)
    }

    /// The selected text of the input of slot `n`, while some is selected (TEXT-4).
    pub(in crate::core::agent) fn input_selection(&self, n: usize) -> Option<String> {
        self.chat.input_selection(n)
    }

    /// The cursor of the input of slot `n` is in a code block: `enter` is a new line (TEXT-10).
    pub(in crate::core::agent) fn in_code(&self, n: usize) -> bool {
        self.chat.in_code(n)
    }

    /// The date selector of the input of slot `n` is open (TEXT-15).
    pub(in crate::core::agent) fn date_open(&self, n: usize) -> bool {
        self.chat.date_open(n)
    }

    /// The message of the input of slot `n` as the history keeps it: its text, and the text chips
    /// that it shows (HISTORY-1, HISTORY-7).
    pub(in crate::core::agent) fn history_entry(&self, n: usize) -> (String, Vec<SavedChip>) {
        self.chat.history_entry(n)
    }

    /// The labels of the chips of the input of slot `n`, in their order.
    pub(in crate::core::agent) fn chip_labels(&self, n: usize) -> Vec<String> {
        self.chat.chip_labels(n)
    }

    /// The files and images of the chips of the input of slot `n` (CLAUDE-57).
    pub(in crate::core::agent) fn chip_files(&self, n: usize) -> Vec<PathBuf> {
        self.chat.chip_files(n)
    }

    /// The text that the chip `label` of the input of slot `n` brings, when it brings one.
    pub(in crate::core::agent) fn chip_text(&self, n: usize, label: &str) -> Option<String> {
        self.chat.chip_text(n, label)
    }

    /// The file or image of the chip `label` of the input of slot `n`, when it has one.
    pub(in crate::core::agent) fn chip_file(&self, n: usize, label: &str) -> Option<PathBuf> {
        self.chat.chip_file(n, label)
    }

    /// What the context of the input of slot `n` is about, while it has one: "the changes", "the
    /// selection", or empty when no one said.
    pub(in crate::core::agent) fn context_about(&self, n: usize) -> Option<&'static str> {
        self.chat.context_about(n)
    }

    /// The file suggestions of `@` show under the input of slot `n` (CLAUDE-22).
    pub(in crate::core::agent) fn at_open(&self, n: usize) -> bool {
        self.chat.at_open(n)
    }

    /// The suggestions of the slash commands show under the input of slot `n` (ADR 0027).
    pub(in crate::core::agent) fn slash_open(&self, n: usize) -> bool {
        self.chat.slash_open(n)
    }

    /// The rows that the suggestions under the input of slot `n` take: up to `AT_ROWS`, one for
    /// the line that says that none matches, none while no suggestion shows.
    pub(in crate::core::agent) fn pick_rows(&self, n: usize) -> usize {
        self.chat.pick_rows(n)
    }

    /// The names of the slash commands that the input of slot `n` knows (ADR 0027).
    pub(in crate::core::agent) fn slash_commands(&self, n: usize) -> Vec<String> {
        self.chat.slash_commands(n)
    }

    /// The chat tool with the cursor of the input of slot `n` (TOOLS-6, TOOLS-8).
    pub(in crate::core::agent) fn tools_cursor(&self, n: usize) -> Option<usize> {
        self.chat.tools_cursor(n)
    }

    /// The open document `id` goes with the next question of slot `n` (TOOLS-3).
    pub(in crate::core::agent) fn doc_selected(&self, n: usize, id: &str) -> bool {
        self.chat.doc_selected(n, id)
    }

    /// The chip window of the input of slot `n` is open (CLAUDE-48).
    pub(in crate::core::agent) fn chip_window_open(&self, n: usize) -> bool {
        self.chat.chip_window_open(n)
    }

    /// The scroll of the chip window of slot `n`: the line of its top row, and the first byte of
    /// that row in the line (CLAUDE-50).
    pub(in crate::core::agent) fn chip_window_scroll(&self, n: usize) -> Option<(usize, usize)> {
        self.chat.chip_window_scroll(n)
    }

    /// The input of slot `n` in a box `width` chars wide and `height` rows high: the rows around
    /// the cursor, and the chips whose files are in `absent` (TEXT-1, CLAUDE-57).
    pub(in crate::core::agent) fn view(
        &self,
        n: usize,
        width: usize,
        height: usize,
        absent: &BTreeSet<PathBuf>,
    ) -> InputView {
        self.chat.input_view(n, width, height, absent)
    }

    /// The page of the suggestions under the input of slot `n`, while some show: those of `@`
    /// before the slash commands.
    pub(in crate::core::agent) fn picks(&self, n: usize) -> Option<Picks> {
        self.chat.picks(n)
    }

    /// The head of the chip window of slot `n`, while it is open.
    pub(in crate::core::agent) fn chip_window(&self, n: usize) -> Option<ChipHead> {
        self.chat.chip_window(n)
    }

    /// The rows of the text of the chip window of slot `n` wrapped at `width` cells, up to
    /// `most`: none while it is closed (CLAUDE-50).
    pub(in crate::core::agent) fn chip_window_rows(
        &self,
        n: usize,
        width: usize,
        most: usize,
    ) -> usize {
        self.chat.chip_window_rows(n, width, most)
    }

    /// The rows of the chip window of slot `n` that show in `width` cells and `height` rows from
    /// its scroll, each with true for a dim one (CLAUDE-50, BUDGET-1).
    pub(in crate::core::agent) fn chip_window_lines(
        &self,
        n: usize,
        width: usize,
        height: usize,
    ) -> Vec<(String, bool)> {
        self.chat.chip_window_lines(n, width, height)
    }

    /// The time at which the drafts of the inputs that changed are due for their save (ADR 0011).
    pub(in crate::core::agent) fn drafts_due_at(&self) -> Option<Instant> {
        self.chat.due_at()
    }
}
