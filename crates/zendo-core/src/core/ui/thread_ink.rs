//! The rows of the items of a chat thread with no theme (MODEL-7): the transcript lays them
//! (`transcript::lay`), and the view gives the rows their colors and the time of a run.
#[cfg(test)]
use crate::core::agent::user_inked;
#[cfg(test)]
use crate::core::shared::{ink, theme::Theme};
#[cfg(test)]
use ratatui::text::Line;

/// A message of the user as the view draws it, in the colors of `t`, for a test.
#[cfg(test)]
pub(in crate::core) fn user_lines(s: &str, t: &Theme, w: usize) -> Vec<Line<'static>> {
    ink::lines(&user_inked(s, w).0, t)
}
