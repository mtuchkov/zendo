//! The blocks of a document that the model keeps with their rows (DOC-2, DOC-7): an edit renders
//! again from the block that it changed, and stops at the first block that is the same as before
//! (DOC-15, DOC-16, DOC-18), or at the end of the screen and the margin, after which the blocks
//! are not current (DOC-10, DOC-17); a resize wraps each block again, up to the limit. In a code
//! file a block is a line, with the state of the highlight at its start (DOC-8, DOC-16).
use super::change::Change;
use super::spare::{Spare, Spared, hash_of};
use super::split::{Parse, render_from};
use super::*;
use walk::Stop;
use words::Light;
pub use view::{BlockState, BlockView};

#[path = "kept_walk.rs"]
mod walk;

#[path = "kept_words.rs"]
mod words;

#[path = "kept_view.rs"]
mod view;

/// One block with its rows: the geometry, with no style of the theme (DOC-3).
#[derive(Clone, Debug)]
struct Block {
    src: Vec<(String, Mark)>,
    at: Parse,
    end: Parse,
    /// Whether a code fence is open for the split at the start of the block and at its end.
    fenced: bool,
    fenced_end: bool,
    /// Not rendered: a row for each source line, its text (DOC-17).
    raw: bool,
    width: usize,
    text: Vec<String>,
    rows: Vec<usize>,
    words: Vec<usize>,
    /// The words of all its rows.
    word_sum: usize,
    /// The source line in the block and the char where each row starts, for write mode.
    starts: Vec<Option<(usize, usize)>>,
    /// Whether each row is code.
    code: Vec<bool>,
    /// The words of its source under the state of the parse that comes before it, while it is not
    /// current (DOC-17).
    light: Option<Light>,
}

impl Block {
    /// Whether the block is current after `before`: both are rendered at the same width, and its
    /// state at its start is the one at the end of `before` (DOC-17).
    fn follows(&self, before: &Block) -> bool {
        !self.raw && !before.raw && self.width == before.width && self.at == before.end && self.fenced == before.fenced_end
    }

    /// Whether the block is the part `part` with the state `at` and the split state `fenced` at its
    /// start, rendered at `width` (DOC-16).
    fn same(&self, part: &[(String, Mark)], at: &Parse, fenced: bool, width: usize) -> bool {
        !self.raw && self.width == width && self.src == part && self.at == *at && self.fenced == fenced
    }

    /// The lines `src` not rendered: a row for each line, its text, with no style, and the words of
    /// its text (DOC-17).
    fn raw(src: &[(String, Mark)], at: &Parse, width: usize) -> Block {
        let n = src.len();
        let text = src.iter().map(|(l, _)| l.clone()).collect();
        let starts = (0..n).map(|i| Some((i, 0))).collect();
        let words: Vec<usize> = src.iter().map(|(l, _)| count_words(l)).collect();
        let word_sum = words.iter().sum();
        Block { src: src.to_vec(), at: at.clone(), end: at.clone(), fenced: false, fenced_end: false, raw: true, width, text, rows: (0..n).collect(), words, word_sum, starts, code: vec![at.is_code(); n], light: None }
    }

    /// The hash of its identity: its text, its state at its start and its width (DOC-16).
    fn hash(&self) -> u64 {
        hash_of(&(&self.src[..], &self.at, self.width))
    }
}

/// The rows of the blocks `blocks`.
fn rows_of(blocks: &[Block]) -> usize {
    blocks.iter().map(|b| b.text.len()).sum()
}

impl Spared for Block {
    fn rows(&self) -> usize {
        self.text.len().max(1)
    }
}

/// The blocks of a document at a width.
#[derive(Clone, Debug)]
pub struct Kept {
    /// The state of the parse at the start of the document. In a code file, each line is a block,
    /// wrapped with no markup, with the state of the highlight at its start (DOC-8).
    first: Parse,
    width: usize,
    blocks: Vec<Block>,
    /// The source line, the row and the words before each block, and the ends of the last one.
    offsets: Vec<(usize, usize, usize)>,
    renders: usize,
    /// The blocks that are not current whose words were counted so far: a test counts the work.
    counted: usize,
    /// The first block that is not current (DOC-17).
    stale: Option<usize>,
    /// The blocks of earlier texts (DOC-26).
    spare: Spare<Block>,
}

impl Kept {
    pub fn new(skip_title: bool) -> Self {
        Kept { first: Parse::start(skip_title), width: 0, blocks: Vec::new(), offsets: vec![(0, 0, 0)], renders: 0, counted: 0, stale: None, spare: Spare::default() }
    }

    /// The lines of a code file in the language `lang`, the extension of the file or its name
    /// (DOC-8).
    pub fn code(lang: &str) -> Self {
        Kept { first: Parse::code_file(lang), ..Kept::new(false) }
    }

    /// Whether the document is a code file.
    pub fn is_code(&self) -> bool {
        self.first.is_code()
    }

    /// The document `src` at `width`, rendered from the first block that changed up to the first
    /// block that is the same as before; with a `limit` of rows from the top, the walk stops there
    /// too, and the blocks after it are not current: the old blocks keep their rows, and the other
    /// lines are not rendered (DOC-10, DOC-15 to DOC-18). A resize renders each block again, up to
    /// the limit; the blocks after it keep their rows of the old width, not current (DOC-17).
    pub fn update(&mut self, src: &[(String, Mark)], width: usize, limit: Option<usize>) {
        if width != self.width {
            (self.width, self.stale) = (width, (!self.blocks.is_empty()).then_some(0));
        }
        let mut out = std::mem::take(&mut self.blocks);
        let change = Change::of(out.iter().map(|b| &b.src[..]), src);
        let first = self.first_block(&out, &change, limit);
        // An edit below a block that is not current, beyond the limit, renders nothing (DOC-17).
        self.stale = match self.stale.filter(|s| *s < first) {
            Some(s) => {
                self.resume(src, &change, &mut out, first, Some(0));
                Some(s)
            }
            None => self.resume(src, &change, &mut out, first, limit),
        };
        self.render_stale(src, &mut out, limit);
        self.finish(src, out);
    }

    /// The same text `src`, rendered from the first block that is not current up to the `limit` of
    /// rows: the screen and the margin that a scroll or a move reached (DOC-25). The blocks between
    /// are rendered too: the state at the start of the screen comes from them.
    pub fn extend(&mut self, src: &[(String, Mark)], limit: usize) {
        let mut out = std::mem::take(&mut self.blocks);
        self.render_stale(src, &mut out, Some(limit));
        self.finish(src, out);
    }

    /// A block that is not current above the limit renders, with the blocks after it.
    fn render_stale(&mut self, src: &[(String, Mark)], out: &mut Vec<Block>, limit: Option<usize>) {
        while let Some(s) = self.stale.filter(|&s| limit.is_none_or(|l| rows_of(&out[..s]) < l)) {
            self.stale = self.resume(src, &Change::none(), out, s, limit);
        }
    }

    /// The blocks `out` are the blocks of the document now: the words of the blocks that are not
    /// current are counted, and the sums are made (DOC-17).
    fn finish(&mut self, src: &[(String, Mark)], mut out: Vec<Block>) {
        self.count_tail(src, &mut out);
        self.spare.trim(rows_of(&out));
        self.offsets = Self::offsets_of(&out, self.stale);
        self.blocks = out;
    }

    /// The walk from the block `from` of `out`, and the first block that is not current after it.
    fn resume(&mut self, src: &[(String, Mark)], change: &Change, out: &mut Vec<Block>, from: usize, limit: Option<usize>) -> Option<usize> {
        let stale = self.stale.is_some();
        let tail = out.split_off(from);
        match self.walk(src, change, out, tail, limit) {
            Stop::Limit(k) => Some(k),
            Stop::Same(k) if stale => (k + 1..out.len()).find(|&j| !out[j].follows(&out[j - 1])),
            _ => None,
        }
    }

    /// The block where the walk starts: the one with the line before the change, or the first
    /// block that is not current, when it is above the limit (DOC-17).
    fn first_block(&self, old: &[Block], change: &Change, limit: Option<usize>) -> usize {
        let line = change.same().saturating_sub(1);
        let mut seen = 0;
        let first = old.iter().position(|b| {
            seen += b.src.len();
            seen > line
        });
        let first = first.unwrap_or(0);
        match self.stale {
            Some(s) if s < first && limit.is_none_or(|l| rows_of(&old[..s]) < l) => s,
            _ => first,
        }
    }

    /// The block `part` with the state `at` at its start: from the blocks of earlier texts, else
    /// rendered (DOC-26).
    fn block(&mut self, part: &[(String, Mark)], at: Parse) -> Block {
        self.spared(part, &at).unwrap_or_else(|| self.render(part, at))
    }

    /// The block `part` with the state `at` at its start from the blocks of earlier texts (DOC-26).
    fn spared(&mut self, part: &[(String, Mark)], at: &Parse) -> Option<Block> {
        let width = self.width;
        self.spare.take(hash_of(&(part, at, width)), |b| b.width == width && b.at == *at && b.src == part)
    }

    /// Keep the rendered block `block` for a structure that comes back (DOC-26).
    fn put_spare(&mut self, block: Block) {
        if !block.raw {
            self.spare.put(block.hash(), block);
        }
    }

    fn render(&mut self, part: &[(String, Mark)], at: Parse) -> Block {
        self.renders += 1;
        let t = &crate::core::ui::theme::THEMES[0];
        let (r, end) = render_from(part, self.width, t, at.clone(), None, true);
        let text = r.lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect();
        let word_sum = r.words.iter().sum();
        Block { src: part.to_vec(), at, end, fenced: false, fenced_end: false, raw: false, width: self.width, text, rows: r.rows, words: r.words, word_sum, starts: r.starts, code: r.code, light: None }
    }

    /// The blocks rendered so far: a test counts the work of an edit.
    pub fn renders(&self) -> usize {
        self.renders
    }

    /// The first row of the first block that is not current (DOC-17).
    pub fn stale(&self) -> Option<usize> {
        self.stale.map(|s| self.offsets[s].1)
    }

    /// The rows as plain text.
    pub fn text(&self) -> Vec<String> {
        self.blocks.iter().flat_map(|b| b.text.iter().cloned()).collect()
    }

    /// The row of each source line.
    pub fn rows(&self) -> Vec<usize> {
        let mut first = 0;
        let mut out = Vec::new();
        for b in &self.blocks {
            out.extend(b.rows.iter().map(|r| r + first));
            first += b.text.len();
        }
        out
    }

    /// The source line and the char where each row starts (write mode, NOTE-31).
    pub fn starts(&self) -> Vec<Option<(usize, usize)>> {
        let mut first = 0;
        let mut out = Vec::new();
        for b in &self.blocks {
            out.extend(b.starts.iter().map(|s| s.map(|(line, ch)| (line + first, ch))));
            first += b.src.len();
        }
        out
    }

    /// Whether each row is code (NOTE-28).
    pub fn code_rows(&self) -> Vec<bool> {
        self.blocks.iter().flat_map(|b| b.code.iter().copied()).collect()
    }
}

#[cfg(test)]
#[path = "kept_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "kept_code_tests.rs"]
mod code_tests;

#[cfg(test)]
#[path = "kept_window_tests.rs"]
mod window_tests;
