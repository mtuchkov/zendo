//! The walk of an edit over the blocks of a document: from the block that the edit changed to the
//! first block that is the same as before (DOC-15, DOC-16, DOC-18), or to the limit of rows, after
//! which the blocks are not current (DOC-10, DOC-17).
use super::*;
use crate::text::markdown::split::Splits;
use std::iter::Peekable;
use std::ops::Range;

/// Where a walk stopped: at the block of the new blocks from which the old blocks stay.
pub(super) enum Stop {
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

/// The old blocks that the walk did not pass yet, and the old line where the first of them starts.
struct Old {
    blocks: Peekable<std::vec::IntoIter<Block>>,
    line: usize,
}

impl Old {
    fn next(&mut self) -> Option<Block> {
        let block = self.blocks.next()?;
        self.line += block.src.len();
        Some(block)
    }
}

impl Kept {
    /// The new blocks from the end of `out` on, from the old blocks `tail` that start there: the
    /// old blocks stay where the walk stops. Past the `limit` of rows, a part comes only from the
    /// blocks of earlier texts, with no render, and the walk stops at the first part that would
    /// need a render (DOC-10, DOC-17, DOC-26).
    pub(super) fn walk(&mut self, src: &[(String, Mark)], change: &Change, out: &mut Vec<Block>, tail: Vec<Block>, limit: Option<usize>) -> Stop {
        let (at, fenced) = out.last().map_or((self.first.clone(), false), |b| (b.end.clone(), b.fenced_end));
        let line = out.iter().map(|b| b.src.len()).sum();
        let mut w = Walk { line, at, fenced, rows: rows_of(out) };
        let mut old = Old { blocks: tail.into_iter().peekable(), line };
        while w.line < src.len() {
            let (range, fenced_end) = self.part(src, w.line, w.fenced);
            let part = &src[range.clone()];
            let target = change.old_line(w.line);
            // The old blocks before the place of the part do not come again; in the change, the
            // tail at the limit can still keep them.
            while target.is_some_and(|t| old.line < t)
                && let Some(b) = old.next()
            {
                self.put_spare(b);
            }
            let same = target == Some(old.line) && old.blocks.peek().is_some_and(|b| b.same(part, &w.at, w.fenced, self.width));
            let mut block = if same {
                if w.line >= change.new_end {
                    let k = out.len();
                    out.extend(old.blocks);
                    return Stop::Same(k);
                }
                old.next().expect("the old block is there")
            } else if limit.is_some_and(|l| w.rows >= l) {
                let Some(b) = self.spared(part, &w.at) else {
                    let k = out.len();
                    self.keep_tail(src, change, out, old, &w);
                    return Stop::Limit(k);
                };
                b
            } else {
                self.block(part, w.at.clone())
            };
            (block.fenced, block.fenced_end) = (w.fenced, fenced_end);
            (w.line, w.rows, w.at, w.fenced) = (range.end, w.rows + block.text.len(), block.end.clone(), fenced_end);
            out.push(block);
        }
        old.blocks.for_each(|b| self.put_spare(b));
        Stop::End
    }

    /// The rest of the text from the place of the walk `w`, where it stopped at the limit: each old
    /// block whose text, and the line after it that ends it, are the new lines at its shifted place
    /// stays with its rows; the lines that no such block holds are blocks that are not rendered
    /// (DOC-10, DOC-17).
    fn keep_tail(&mut self, src: &[(String, Mark)], change: &Change, out: &mut Vec<Block>, mut old: Old, w: &Walk) {
        let (mut line, mut from, mut fenced) = (w.line, old.line, w.fenced);
        while let Some(b) = old.blocks.next() {
            let len = b.src.len();
            let after = old.blocks.peek().map(|n| &n.src[0]);
            let same = |p: usize| change.unchanged(from, len + 1) || (src.get(p..p + len) == Some(&b.src[..]) && src.get(p + len) == after);
            let place = change.shifted(from).filter(|&p| p >= line && same(p));
            from += len;
            let Some(p) = place else {
                self.put_spare(b);
                continue;
            };
            self.push_raw(src, line..p, (&w.at, fenced), out);
            (line, fenced) = (p + len, b.fenced_end);
            out.push(b);
        }
        self.push_raw(src, line..src.len(), (&w.at, fenced), out);
    }

    /// The lines `lines` of `src` not rendered, a block for each part that a parse with the split
    /// state `fenced` at their start finds, so that a walk that renders some of them, and the count
    /// of their words, keep the others (DOC-17).
    fn push_raw(&self, src: &[(String, Mark)], lines: Range<usize>, (at, fenced): (&Parse, bool), out: &mut Vec<Block>) {
        let mut splits = Splits::new(src, lines.start, fenced);
        let mut start = lines.start;
        while start < lines.end {
            let end = splits.next().map_or(lines.end, |part| part.end.min(lines.end));
            out.push(Block::raw(&src[start..end], at, self.width));
            start = end;
        }
    }

    /// The source lines of the block that starts at `line`, and whether a fence is open after it.
    pub(super) fn part(&self, src: &[(String, Mark)], line: usize, fenced: bool) -> (Range<usize>, bool) {
        if self.is_code() {
            return (line..line + 1, false);
        }
        let mut splits = Splits::new(src, line, fenced);
        let range = splits.next().expect("a line is left");
        (range, splits.fenced())
    }
}
