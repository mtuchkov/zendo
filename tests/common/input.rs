//! The chat input that shows, as the tests read it: the queries and the views of the agent group
//! for the slot of the input that shows, the tab of a side chat or a fork, else the active agent
//! session (ASIDE-12, COMP-2).
use std::path::PathBuf;
use zendo::core::app::{query, side_info};
use zendo::core::shared::input_view::Picks;
use zendo::runtime::platform::Driver as App;

/// The slot of the chat input that shows.
pub fn slot(a: &App) -> usize {
    side_info::input_slot(a)
}

/// The text of the input, its lines joined with `\n`.
pub fn text(a: &App) -> String {
    query::agent(a).input_text(slot(a))
}

/// The input has no text.
pub fn empty(a: &App) -> bool {
    query::agent(a).input_empty(slot(a))
}

/// The input has no text and no context.
pub fn blank(a: &App) -> bool {
    query::agent(a).input_blank(slot(a))
}

/// The cursor of the input: its line and its char in the line.
pub fn cursor(a: &App) -> (usize, usize) {
    query::agent(a).input_cursor(slot(a))
}

/// The selected text of the input.
pub fn selection(a: &App) -> Option<String> {
    query::agent(a).input_selection(slot(a))
}

/// The cursor of the input is in a code block.
pub fn in_code(a: &App) -> bool {
    query::agent(a).in_code(slot(a))
}

/// The date selector of the input is open.
pub fn date_open(a: &App) -> bool {
    query::agent(a).date_open(slot(a))
}

/// The input has a context.
pub fn has_context(a: &App) -> bool {
    query::agent(a).context_about(slot(a)).is_some()
}

/// The labels of the chips of the input, in their order.
pub fn chips(a: &App) -> Vec<String> {
    query::agent(a).chip_labels(slot(a))
}

/// The text that the chip `label` brings.
pub fn chip_text(a: &App, label: &str) -> Option<String> {
    query::agent(a).chip_text(slot(a), label)
}

/// The texts of the chips that bring one, in their order.
pub fn chip_texts(a: &App) -> Vec<String> {
    let labels = chips(a);
    labels.iter().filter_map(|l| chip_text(a, l)).collect()
}

/// The file of the chip `label`.
pub fn chip_file(a: &App, label: &str) -> Option<PathBuf> {
    query::agent(a).chip_file(slot(a), label)
}

/// The page of the suggestions under the input.
pub fn picks(a: &App) -> Option<Picks> {
    query::agent(a).picks(slot(a))
}

/// The hits of the page of the file suggestions of `@`, while they show.
pub fn at_hits(a: &App) -> Option<Vec<String>> {
    match picks(a)? {
        Picks::At { hits, .. } => Some(hits.iter().map(|p| p.display().to_string()).collect()),
        Picks::Slash { .. } => None,
    }
}

/// The names of the slash commands that the suggestions show, while they show.
pub fn slash_hits(a: &App) -> Option<Vec<String>> {
    match picks(a)? {
        Picks::Slash { hits, .. } => Some(hits.into_iter().map(|(name, _)| name).collect()),
        Picks::At { .. } => None,
    }
}

/// The suggestions of the slash commands show.
pub fn slash_open(a: &App) -> bool {
    query::agent(a).slash_open(slot(a))
}

/// The names of the slash commands that the input knows.
pub fn slash_commands(a: &App) -> Vec<String> {
    query::agent(a).slash_commands(slot(a))
}

/// The chip window is open.
pub fn window_open(a: &App) -> bool {
    query::agent(a).chip_window_open(slot(a))
}

/// The label of the chip window, while it is open.
pub fn window_label(a: &App) -> Option<String> {
    query::agent(a).chip_window(slot(a)).map(|h| h.label)
}

/// The rows of the chip window from its scroll, up to 1000 of up to 1000 cells, while it is open.
pub fn window_lines(a: &App) -> Option<Vec<String>> {
    let lines = query::agent(a).chip_window_lines(slot(a), 1000, 1000);
    window_open(a).then(|| lines.into_iter().map(|(l, _)| l).collect())
}

/// The scroll of the chip window: the line of its top row and the first byte of that row.
pub fn window_scroll(a: &App) -> Option<(usize, usize)> {
    query::agent(a).chip_window_scroll(slot(a))
}
