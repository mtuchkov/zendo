//! The blocks of a document that the model keeps with their rows (DOC-2, DOC-7): an edit renders
//! again from the block that it changed, and stops at the first block that is the same as before
//! (DOC-15, DOC-16, DOC-18), or at the end of the screen and the margin, after which the blocks
//! are not current (DOC-10, DOC-17); a resize wraps each block again. In a code file a block is a
//! line (DOC-8).
use super::change::Change;
use super::spare::{Spare, Spared, hash_of};
use super::split::{Parse, Splits, render_from};
use super::*;
use std::ops::Range;

/// One block with its rows: the geometry, with no style of the theme (DOC-3).
#[derive(Clone, Debug)]
struct Block {
    src: Vec<(String, Mark)>,
    at: Parse,
    end: Parse,
    /// Whether a code fence is open for the split at the start of the block and at its end.
    fenced: bool,
    fenced_end: bool,
    width: usize,
    text: Vec<String>,
    rows: Vec<usize>,
    words: Vec<usize>,
    /// The source line in the block and the char where each row starts, for write mode.
    starts: Vec<Option<(usize, usize)>>,
    /// Whether each row is code.
    code: Vec<bool>,
}

impl Block {
    /// Whether the block is current after `before`: its state at its start is the one at the end
    /// of `before` (DOC-17).
    fn follows(&self, before: &Block) -> bool {
        self.at == before.end && self.fenced == before.fenced_end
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
    skip_title: bool,
    /// A code file: each line is a block, wrapped with no markup.
    code: bool,
    width: usize,
    blocks: Vec<Block>,
    renders: usize,
    /// The first block that is not current (DOC-17).
    stale: Option<usize>,
    /// The blocks of earlier texts (DOC-26).
    spare: Spare<Block>,
}

/// Where a walk stopped: at the block of the new blocks from which the old blocks stay.
enum Stop {
    /// A block that is the same as before (DOC-18).
    Same(usize),
    /// The end of the screen and the margin (DOC-10).
    Limit(usize),
    End,
}

/// The place of a walk in the new text, and the state of the parse there.
struct Walk {
    line: usize,
    at: Parse,
    fenced: bool,
    rows: usize,
}

impl Kept {
    pub fn new(skip_title: bool) -> Self {
        Kept { skip_title, code: false, width: 0, blocks: Vec::new(), renders: 0, stale: None, spare: Spare::default() }
    }

    /// The lines of a code file (DOC-8).
    pub fn code() -> Self {
        Kept { code: true, ..Kept::new(false) }
    }

    /// The document `src` at `width`, rendered from the first block that changed up to the first
    /// block that is the same as before; with a `limit` of rows from the top, the walk stops there
    /// too, and the old blocks after it stay with their rows, not current (DOC-10, DOC-15 to
    /// DOC-18). A resize renders each block again.
    pub fn update(&mut self, src: &[(String, Mark)], width: usize, limit: Option<usize>) {
        if width != self.width {
            std::mem::take(&mut self.blocks).into_iter().for_each(|b| self.spare.put(b.hash(), b));
            (self.width, self.stale) = (width, None);
        }
        let mut out = std::mem::take(&mut self.blocks);
        let change = Change::of(out.iter().map(|b| &b.src[..]), src);
        let first = self.first_block(&out, &change, limit);
        let above = self.stale.filter(|s| *s < first);
        self.stale = above.or(self.resume(src, &change, &mut out, first, limit));
        // A block that is not current above the limit renders too, with the blocks after it.
        while let Some(s) = self.stale.filter(|&s| limit.is_none_or(|l| rows_of(&out[..s]) < l)) {
            self.stale = self.resume(src, &Change::none(), &mut out, s, limit);
        }
        self.spare.trim(rows_of(&out));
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

    /// The new blocks from the end of `out` on, from the old blocks `tail` that start there: the
    /// old blocks stay where the walk stops.
    fn walk(&mut self, src: &[(String, Mark)], change: &Change, out: &mut Vec<Block>, tail: Vec<Block>, limit: Option<usize>) -> Stop {
        let (at, fenced) = out.last().map_or((Parse::start(self.skip_title), false), |b| (b.end.clone(), b.fenced_end));
        let line = out.iter().map(|b| b.src.len()).sum();
        let mut w = Walk { line, at, fenced, rows: rows_of(out) };
        let (mut tail, mut old_line) = (tail.into_iter().peekable(), line);
        while w.line < src.len() {
            let (range, fenced_end) = self.part(src, w.line, w.fenced);
            let part = &src[range.clone()];
            let target = change.old_line(w.line);
            // The old blocks before the place of the part do not come again.
            while old_line < target.unwrap_or(change.old_end())
                && let Some(b) = tail.next()
            {
                old_line += b.src.len();
                self.spare.put(b.hash(), b);
            }
            let here = tail.peek().filter(|_| target == Some(old_line));
            let after = w.line >= change.new_end;
            let block = match here {
                Some(b) if b.src == part && b.at == w.at && b.fenced == w.fenced => {
                    if after {
                        let k = out.len();
                        out.extend(tail);
                        return Stop::Same(k);
                    }
                    let b = tail.next().expect("the old block is there");
                    old_line += b.src.len();
                    b
                }
                Some(_) if after && limit.is_some_and(|l| w.rows >= l) => {
                    let k = out.len();
                    out.extend(tail);
                    return Stop::Limit(k);
                }
                _ => self.block(part, w.at.clone(), (w.fenced, fenced_end)),
            };
            (w.line, w.rows, w.at, w.fenced) = (range.end, w.rows + block.text.len(), block.end.clone(), fenced_end);
            out.push(block);
        }
        tail.for_each(|b| self.spare.put(b.hash(), b));
        Stop::End
    }

    /// The source lines of the block that starts at `line`, and whether a fence is open after it.
    fn part(&self, src: &[(String, Mark)], line: usize, fenced: bool) -> (Range<usize>, bool) {
        if self.code {
            return (line..line + 1, false);
        }
        let mut splits = Splits::new(src, line, fenced);
        let range = splits.next().expect("a line is left");
        (range, splits.fenced())
    }

    /// The block `part` with the state `at` at its start: from the blocks of earlier texts, else
    /// rendered (DOC-26).
    fn block(&mut self, part: &[(String, Mark)], at: Parse, (fenced, fenced_end): (bool, bool)) -> Block {
        let width = self.width;
        let spared = self.spare.take(hash_of(&(part, &at, width)), |b| b.width == width && b.at == at && b.src == part);
        let mut block = spared.unwrap_or_else(|| self.render(part, at));
        (block.fenced, block.fenced_end) = (fenced, fenced_end);
        block
    }

    fn render(&mut self, part: &[(String, Mark)], at: Parse) -> Block {
        self.renders += 1;
        let t = &crate::core::ui::theme::THEMES[0];
        let (r, end) = if self.code {
            // The rows of code need no colors: a file with no language has none to find.
            let lines: Vec<String> = part.iter().map(|(l, _)| l.clone()).collect();
            (crate::text::code::render(&lines, "", self.width, t), at.clone())
        } else {
            render_from(part, self.width, t, at.clone(), None, true)
        };
        let text = r.lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect();
        Block { src: part.to_vec(), at, end, fenced: false, fenced_end: false, width: self.width, text, rows: r.rows, words: r.words, starts: r.starts, code: r.code }
    }

    /// The blocks rendered so far: a test counts the work of an edit.
    pub fn renders(&self) -> usize {
        self.renders
    }

    /// The first row of the first block that is not current (DOC-17).
    pub fn stale(&self) -> Option<usize> {
        self.stale.map(|s| rows_of(&self.blocks[..s]))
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

    /// The words of each row.
    pub fn words(&self) -> Vec<usize> {
        self.blocks.iter().flat_map(|b| b.words.iter().copied()).collect()
    }
}

#[cfg(test)]
#[path = "kept_tests.rs"]
mod tests;
