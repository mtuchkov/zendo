//! The views of the chat input of each slot (VIEW-1, COMP-1): what the screen draws, as plain
//! data of `shared::input_view`, which the parents of the chat input pass on. Each view copies only the rows that show, a few short texts each frame: the box of the
//! input, the page of the suggestions under it, and the rows of the chip window. The screen keeps
//! the theme and the styles of the chips, which the transcript shares; a draw here would take them
//! into the component.
use super::{AT_ROWS, ChatPane, Composer};
use crate::core::shared::agent::Command;
use crate::core::shared::input_view::{ChipHead, InputView, Picks};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// The first hit of the page that has the selection `sel`.
fn page_start(sel: usize) -> usize {
    sel / AT_ROWS * AT_ROWS
}

impl ChatPane {
    /// The input of slot `n` in a box `width` chars wide and `height` rows high: the rows around
    /// the cursor, and the chips whose files are in `absent` (TEXT-1, CLAUDE-57).
    pub fn input_view(
        &self,
        n: usize,
        width: usize,
        height: usize,
        absent: &BTreeSet<PathBuf>,
    ) -> InputView {
        self.composer(n).shown(width, height, absent)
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
        let v = self.composer(n).view()?;
        Some(ChipHead {
            label: v.label.clone(),
            style: v.style,
            widest: v.widest,
        })
    }

    /// The rows of the text of the chip window of slot `n` wrapped at `width` cells, up to
    /// `most`: none while it is closed (CLAUDE-50).
    pub fn chip_window_rows(&self, n: usize, width: usize, most: usize) -> usize {
        let v = self.composer(n).view();
        v.map_or(0, |v| v.wrapped_rows(width, most))
    }

    /// The rows of the chip window of slot `n` that show in `width` cells and `height` rows from
    /// its scroll, each with true for a dim one (CLAUDE-50, BUDGET-1).
    pub fn chip_window_lines(&self, n: usize, width: usize, height: usize) -> Vec<(String, bool)> {
        let Some(v) = self.composer(n).view() else {
            return Vec::new();
        };
        v.shown(width, height)
            .map(|(l, dim)| (l.to_string(), dim))
            .collect()
    }
}

/// The view of an input, which reads its editor.
impl Composer {
    fn shown(&self, width: usize, height: usize, absent: &BTreeSet<PathBuf>) -> InputView {
        let text = self.input();
        let segs = text.segments(width);
        let (vrow, vx) = text.cursor_visual(&segs, width);
        let top = vrow.saturating_sub(height.max(1) - 1);
        let rows: Vec<(usize, usize, usize)> = segs
            .iter()
            .skip(top)
            .take(height)
            .map(|s| (s.line, s.start, s.end))
            .collect();
        let lines = rows
            .iter()
            .map(|&(line, ..)| (line, text.lines[line].clone()))
            .collect();
        InputView {
            lines,
            rows,
            cursor: (vrow - top, vx),
            hot: self.chip_in_focus(),
            gone: self.gone(absent),
        }
    }
}

#[cfg(test)]
#[path = "shown_tests.rs"]
mod tests;
