//! The view of the composer (VIEW-1, COMP-1): the box of its input as plain data of
//! `shared::input_view`, which the chat pane passes on. It copies only the rows that show, a few
//! short texts each frame.
use super::Composer;
use crate::core::shared::chip_text::chip_ranges;
use crate::core::shared::input_view::InputView;
use std::collections::BTreeSet;
use std::path::PathBuf;

impl Composer {
    /// The box of the input, `width` chars wide and `height` rows high: the rows around the
    /// cursor with their whole lines, the place of the cursor in the box, the chip in focus, and
    /// the chips whose files are in `absent` (TEXT-1, CLAUDE-57). A chip stays on one row while it
    /// fits a row (CLAUDE-70).
    pub fn view(&self, width: usize, height: usize, absent: &BTreeSet<PathBuf>) -> InputView {
        let text = self.input();
        let segs = text.segments_kept(width, chip_ranges);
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
