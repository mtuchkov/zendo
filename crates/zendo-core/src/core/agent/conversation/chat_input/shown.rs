//! The views of the chat input of each slot (VIEW-1, COMP-1): what the screen draws, as plain
//! data of `shared::input_view`, which the parents of the chat input pass on. Each view copies only
//! the rows that show, a few short texts each frame: the box of the input, the page of the
//! suggestions under it, and the rows of the chip window. The screen keeps the theme and the styles
//! of the chips, which the transcript shares; a draw here would take them into the component.
use super::{AT_ROWS, ChatPane};
use crate::core::shared::agent::Command;
use crate::core::shared::input_view::{ChipHead, InputView, Picks};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// The first hit of the page that has the selection `sel`.
fn page_start(sel: usize) -> usize {
    sel / AT_ROWS * AT_ROWS
}

impl ChatPane {
    /// What the screen draws of the input of slot `n`: the view of its composer, the box `width`
    /// chars wide and `height` rows high, with the chips whose files are in `absent` (VIEW-1,
    /// TEXT-1, CLAUDE-57).
    pub fn view(
        &self,
        n: usize,
        width: usize,
        height: usize,
        absent: &BTreeSet<PathBuf>,
    ) -> InputView {
        self.composer(n).view(width, height, absent)
    }

    /// The page of the suggestions under the input of slot `n`, while some show: those of `@`
    /// before the slash commands.
    pub fn picks(&self, n: usize) -> Option<Picks> {
        let c = self.composer(n);
        if let Some(p) = c.at() {
            let first = page_start(p.sel);
            return Some(Picks::At {
                query: p.query.clone(),
                templates: p.templates,
                hits: p.hits.iter().skip(first).take(AT_ROWS).cloned().collect(),
                sel: p.sel,
                first,
                total: p.hits.len(),
            });
        }
        let s = c.slash();
        let first = page_start(s.sel);
        let hit = |c: &Command| (c.name.clone(), c.description.clone());
        s.open.then(|| Picks::Slash {
            hits: s.hits.iter().skip(first).take(AT_ROWS).map(hit).collect(),
            sel: s.sel,
            first,
            total: s.hits.len(),
        })
    }

    /// The head of the chip window of slot `n`, while it is open.
    pub fn chip_window(&self, n: usize) -> Option<ChipHead> {
        let v = self.composer(n).chip_view()?;
        Some(ChipHead {
            label: v.label.clone(),
            style: v.style,
            widest: v.widest,
        })
    }

    /// The rows of the text of the chip window of slot `n` wrapped at `width` cells, up to
    /// `most`: none while it is closed (CLAUDE-50).
    pub fn chip_window_rows(&self, n: usize, width: usize, most: usize) -> usize {
        let v = self.composer(n).chip_view();
        v.map_or(0, |v| v.wrapped_rows(width, most))
    }

    /// The rows of the chip window of slot `n` that show in `width` cells and `height` rows from
    /// its scroll, each with true for a dim one (CLAUDE-50, BUDGET-1).
    pub fn chip_window_lines(&self, n: usize, width: usize, height: usize) -> Vec<(String, bool)> {
        let Some(v) = self.composer(n).chip_view() else {
            return Vec::new();
        };
        v.shown(width, height)
            .map(|(l, dim)| (l.to_string(), dim))
            .collect()
    }
}

#[cfg(test)]
#[path = "shown_tests.rs"]
mod tests;
