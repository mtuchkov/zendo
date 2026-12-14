//! The walk of an edit over the blocks of a document: from the block that the edit changed to the
//! first block that is the same as before (DOC-15, DOC-16, DOC-18), or to the limit of rows, after
//! which the blocks are not current (DOC-10, DOC-17).
use super::{Block, BlockTags, Change, Kept, Lines, Mark, Parse};
use crate::text::markdown::split::Splits;
use std::ops::Range;
use std::{cell, mem};

/// Where a walk stopped: at the block of the new blocks from which the old blocks stay.
pub(super) enum Stop {
    /// A block that is the same as before (DOC-18), and its place among the blocks of before.
    Same(usize, usize),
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

/// The old blocks that the walk did not pass yet: the first of them in the blocks, and the old
/// line where it starts; the tags of the old blocks that it passed.
struct Old {
    next: usize,
    line: usize,
    tags: Vec<BlockTags>,
}

impl Block {
    /// The place of a block that a walk took away, until the blocks close over it.
    fn taken() -> Block {
        let at = Parse::start(false).light();
        Block { src: Lines::At(0), at: at.clone(), end: at, fenced: false, fenced_end: false, raw: true, skimmed: false, width: 0, text: Vec::new(), rows: Vec::new(), words: Vec::new(), word_sum: 0, starts: Vec::new(), code: Vec::new(), light: None, tags: None }
    }
}

thread_local! {
    /// The old blocks that the walks of this thread took: a test counts the work of a walk.
    static TAKEN: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// The old blocks that the walks of this thread took so far (BUDGET-1).
#[cfg(test)]
pub(super) fn blocks_taken() -> usize {
    TAKEN.get()
}

impl Old {
    /// The next old block, taken out of the blocks `out`, and the old line where it starts.
    fn take(&mut self, out: &mut [Block]) -> Option<(Block, usize)> {
        let block = mem::replace(out.get_mut(self.next)?, Block::taken());
        TAKEN.set(TAKEN.get() + 1);
        let line = self.line;
        self.next += 1;
        self.line += block.src.len();
        self.tags.extend(block.tags.as_deref().cloned());
        Some((block, line))
    }
}

impl Kept {
    /// The new blocks from the block `from` of `out` on, from the old blocks that start there: the
    /// old blocks stay where the walk stops, at their places in `out`. Past the `limit` of rows, a
    /// part comes only from the blocks of earlier texts, with no render, and the walk stops at the
    /// first part that would need a render (DOC-10, DOC-17, DOC-26).
    pub(super) fn walk(&mut self, src: &[(String, Mark)], change: &Change, out: &mut Vec<Block>, from: usize, limit: Option<usize>) -> Stop {
        let (at, fenced) = from.checked_sub(1).map_or((self.first.clone(), false), |k| (out[k].end.clone(), out[k].fenced_end));
        let (line, rows) = self.prefix(out, from);
        let mut w = Walk { line, at, fenced, rows };
        let mut old = Old { next: from, line, tags: Vec::new() };
        let mut made = Vec::new();
        while w.line < src.len() {
            self.state_at(src, w.line, &mut w.at);
            let (range, fenced_end) = self.part(src, w.line, w.fenced);
            let part = &src[range.clone()];
            let target = change.old_line(w.line);
            // The old blocks before the place of the part do not come again; in the change, the
            // tail at the limit can still keep them.
            while target.is_some_and(|t| old.line < t)
                && let Some((b, line)) = old.take(out)
            {
                self.put_spare(b, src, change.shifted(line).unwrap_or(0));
            }
            // An old block at the place of the part is at the line of the part in the new text.
            let same = target == Some(old.line) && out.get(old.next).is_some_and(|b| b.same((src, w.line), part, &w.at, w.fenced));
            let mut block = if same {
                if w.line >= change.new_end {
                    let (k, before) = (from + made.len(), old.next);
                    self.tags_moved(&old.tags, &made);
                    out.splice(from..before, made).for_each(drop);
                    self.kept_tail(out.len() - k);
                    return Stop::Same(k, before);
                }
                old.take(out).expect("the old block is there").0
            } else if self.skims(w.line) {
                // Above the rows that must be current: no render (D16-8).
                let kept = (target == Some(old.line) && out.get(old.next).is_some_and(|b| b.lines(src, w.line) == part)).then(|| old.take(out)).flatten().map(|(b, _)| b);
                self.skim_part(part, (&w.at, w.fenced), (from + made.len(), w.rows + self.notes_of(w.line, part.len())), kept)
            } else if self.limit_now(limit).is_some_and(|l| w.rows >= l) {
                let Some(b) = self.spared(part, &w.at) else {
                    let k = from + made.len();
                    self.tags_moved(&old.tags, &made);
                    // The old blocks from here on are the text of before at their places: they
                    // stay as they are, and the walk does not pass them (BUDGET-1, DOC-25).
                    if target == Some(old.line) && change.after(old.line) && old.next < out.len() {
                        let rest = out.len() - old.next;
                        out.splice(from..old.next, made).for_each(drop);
                        self.kept_tail(rest);
                        return Stop::Limit(k);
                    }
                    let tail = self.keep_tail(src, change, (&mut made, &mut out[..]), old, &w);
                    self.kept_tail(tail);
                    out.truncate(from);
                    out.append(&mut made);
                    return Stop::Limit(k);
                };
                b
            } else {
                self.block(part, w.at.clone())
            };
            (block.fenced, block.fenced_end) = (w.fenced, fenced_end);
            let rows = w.rows + block.height() + self.notes_of(w.line, range.len());
            (w.line, w.rows, w.at, w.fenced) = (range.end, rows, block.end.clone(), fenced_end);
            made.push(block);
        }
        while let Some((b, line)) = old.take(out) {
            self.put_spare(b, src, change.shifted(line).unwrap_or(0));
        }
        self.tags_moved(&old.tags, &made);
        self.kept_tail(0);
        out.truncate(from);
        out.append(&mut made);
        Stop::End
    }

    /// The rest of the text from the place of the walk `w`, where it stopped at the limit, into
    /// `made`: each old block of `out` whose text, and the line after it that ends it, are the new
    /// lines at its shifted place stays with its rows; the lines that no such block holds are
    /// blocks that are not rendered (DOC-10, DOC-17). The old blocks at the end that stay, with no
    /// block put in or taken away after them: the blocks at the end of before.
    fn keep_tail(&mut self, src: &[(String, Mark)], change: &Change, (made, out): (&mut Vec<Block>, &mut [Block]), mut old: Old, w: &Walk) -> usize {
        let (mut line, mut fenced, mut kept) = (w.line, w.fenced, 0);
        while let Some((b, from)) = old.take(out) {
            let len = b.src.len();
            // A block out of the change is at its shifted place; one in it keeps a copy of its lines.
            let next = change.shifted(from + len).unwrap_or(0);
            let after = out.get(old.next).and_then(|n| n.lines(src, next).first());
            let held = from < change.held && from + len >= change.same();
            let same = |p: usize| !held && (change.unchanged(from, len + 1) || (src.get(p..p + len) == Some(b.lines(src, p)) && src.get(p + len) == after));
            let place = change.shifted(from).filter(|&p| p >= line && same(p));
            let Some(p) = place else {
                self.note_tags(&b);
                self.put_spare(b, src, change.shifted(from).unwrap_or(0));
                kept = 0;
                continue;
            };
            let count = made.len();
            self.push_raw(src, line..p, (&w.at, fenced), made);
            kept = if made.len() > count { 1 } else { kept + 1 };
            (line, fenced) = (p + len, b.fenced_end);
            made.push(b);
        }
        let count = made.len();
        self.push_raw(src, line..src.len(), (&w.at, fenced), made);
        if made.len() > count { 0 } else { kept }
    }

    /// The lines `lines` of `src` not rendered, a block for each part that a parse with the split
    /// state `fenced` at their start finds, so that a walk that renders some of them, and the count
    /// of their words, keep the others (DOC-17).
    fn push_raw(&mut self, src: &[(String, Mark)], lines: Range<usize>, (at, fenced): (&Parse, bool), out: &mut Vec<Block>) {
        let mut splits = Splits::new(src, lines.start, fenced);
        let mut start = lines.start;
        while start < lines.end {
            let end = splits.next().map_or(lines.end, |part| part.end.min(lines.end));
            let block = Block::raw(&src[start..end], at, self.width);
            self.note_tags(&block);
            out.push(block);
            start = end;
        }
    }

    /// The walk of the change `change` over the blocks `out` up to the `limit` of rows. An edit
    /// below a block that is not current, beyond the limit, renders nothing (DOC-17). An edit after
    /// a block rendered from the state at its start that the count of the words found, as in the
    /// window at the end of a long note, walks from its block up to the limit: the blocks above it
    /// keep their states, with no walk over them (D16-8, BUDGET-1).
    pub(super) fn walk_change(&mut self, src: &[(String, Mark)], change: &Change, out: &mut Vec<Block>, limit: Option<usize>) {
        let first = self.first_block(out, change, limit);
        match self.stale.filter(|s| *s < first) {
            Some(s) => {
                let lit = self.lit_before(out, first, limit);
                self.resume(src, change, out, first, if lit { limit } else { Some(0) });
                self.stale = Some(s);
                if lit {
                    return;
                }
            }
            None => self.stale = self.resume(src, change, out, first, limit),
        }
        self.render_stale(src, out, limit);
    }

    /// Whether a walk up to `limit` can start at the block `first` of `out` after the first block
    /// that is not current: the block before it is rendered from the state at its start that the
    /// count of the words found, so its state at its end is the one of a new parse (D16-8).
    fn lit_before(&self, out: &[Block], first: usize, limit: Option<usize>) -> bool {
        limit.is_some() && first.checked_sub(1).is_some_and(|k| out[k].lit(self.width))
    }

    /// The block where the walk starts: the one with the line before the change, or the first
    /// block that is not current, when it is above the limit and the block before the change is
    /// not rendered from the state that the count of the words found (DOC-17, D16-8).
    pub(super) fn first_block(&self, out: &[Block], change: &Change, limit: Option<usize>) -> usize {
        let line = change.same().saturating_sub(1);
        let first = self.offsets.search(1..self.offsets.len(), |(end, _, _)| *end <= line);
        let first = if first < out.len() { first } else { 0 };
        match self.stale {
            Some(s) if s < first && limit.is_none_or(|l| self.offsets.get(s).1 < l) && !self.lit_before(out, first, limit) => s,
            _ => first,
        }
    }

    /// The change `change` with its new lines `lines`, before it replaces the lines of the source,
    /// from the top of a multiline table above it that can hold its first line: the blocks of the
    /// table, which can hold blank lines, come from there (DOC-15, DOC-16, NOTE-47).
    pub(super) fn widened(&self, change: &Change, lines: &[(String, Mark)]) -> Change {
        let (same, after) = (change.same(), self.src.len() - change.old_end);
        let empty = same == change.old_end && same == change.new_end;
        let new = Spliced { old: &self.src, same, lines, old_end: change.old_end };
        let top = (!self.is_code() && !empty).then(|| super::table_dash::opener_above(&new, same)).flatten();
        let mut walked = Change::known(self.src.len(), change.new_end + after, top.unwrap_or(same), after);
        walked.held = same;
        walked
    }

    /// The source lines of the block that starts at `line`, and whether a fence is open after it.
    pub(super) fn part(&self, src: &[(String, Mark)], line: usize, fenced: bool) -> (Range<usize>, bool) {
        if self.is_code() {
            return (line..self.code_part_end(line), false);
        }
        let mut splits = Splits::new(src, line, fenced);
        let range = splits.next().expect("a line is left");
        (range, splits.fenced())
    }
}

/// The text after a change, read through the old lines and the new lines of the change, with no
/// copy of the text.
pub(super) struct Spliced<'a> {
    pub(super) old: &'a [(String, Mark)],
    pub(super) same: usize,
    pub(super) lines: &'a [(String, Mark)],
    pub(super) old_end: usize,
}

impl super::table_find::Source for Spliced<'_> {
    fn line(&self, i: usize) -> Option<&str> {
        let n = self.lines.len();
        let l = if i < self.same { self.old.get(i) } else if i < self.same + n { self.lines.get(i - self.same) } else { self.old.get(i - self.same - n + self.old_end) };
        l.map(|l| l.0.as_str())
    }
}
