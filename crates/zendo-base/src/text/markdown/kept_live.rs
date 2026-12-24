//! The live block of write mode (DOC-7, MODEL-7): the block of the cursor line, rendered by the
//! model with that line as source, as rows with inks and no theme; in a block that is not rendered,
//! the cursor line alone. The view colors its rows as the rows of the other blocks.
use super::{BlockState, Inked, Kept, render_from};

/// The block of the cursor line with that line as source, and its place in the blocks.
#[derive(Clone)]
pub struct Live {
    /// The source line of the cursor, and whether it shows as source: not on the title, which the
    /// head shows.
    pub cursor: usize,
    pub raw: bool,
    /// The first source line of the live part, its first row in the blocks, the rows that it has
    /// there, the words before it and its words there.
    pub line: usize,
    pub row: usize,
    pub rows: usize,
    pub words_before: usize,
    pub words: usize,
    /// Its rows with the cursor line as source, with no theme.
    pub block: Inked,
}

impl Live {
    /// The rows that the live render gains against the blocks, negative when it loses some.
    pub fn gain(&self) -> isize {
        self.block.lines.len() as isize - self.rows as isize
    }
}

impl Kept {
    /// The live block of the cursor line `cursor`, with that line as source when `raw`: the block
    /// of the line, or the line alone in a block that is not rendered; none after the last line. A
    /// line of code shows its source on each row: the line of the cursor renders the same (DOC-8).
    /// It takes the model to change: a view, which reads the model, renders no live block.
    pub fn live(&mut self, cursor: usize, raw: bool) -> Option<Live> {
        let v = self.view(self.block_of_line(cursor)?)?;
        let k = cursor - v.line;
        let (line, row, rows, words_before, words, src) = match v.state {
            BlockState::Raw => (
                cursor,
                v.row + k,
                1,
                v.words_before + v.row_words[..k].iter().sum::<usize>(),
                v.row_words[k],
                &v.src[k..=k],
            ),
            _ => (v.line, v.row, v.rows, v.words_before, v.words, v.src),
        };
        let raw_line = (raw && !v.at.is_code()).then_some(cursor - line);
        let (block, _) = render_from(src, self.width, v.at.clone(), raw_line, true);
        Some(Live {
            cursor,
            raw,
            line,
            row,
            rows,
            words_before,
            words,
            block,
        })
    }
}
