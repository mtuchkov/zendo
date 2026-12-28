//! The stop of a walk at the limit of rows (DOC-10, DOC-17): the old blocks after it stay where the
//! text of before is at their places, and the other lines are blocks that are not rendered.
use super::{Block, Change, Kept, Mark, Old, Opener, Parse, Splits, Stop, Walk};
use std::ops::Range;

impl Kept {
    /// The stop of the walk `w` at the limit, where no spare block has the part: the new blocks
    /// `made`, then the rest of the text from the old blocks `old` of `out`.
    pub(super) fn stop_at_limit(
        &mut self,
        src: &[(String, Mark)],
        change: &Change,
        out: &mut Vec<Block>,
        mut made: Vec<Block>,
        old: Old,
        w: &Walk,
    ) -> Stop {
        let k = w.from + made.len();
        self.tags_moved(&old.tags, &made);
        // The old blocks from here on are the text of before at their places: they stay as they
        // are, and the walk does not pass them (BUDGET-1, DOC-25).
        if change.old_line(w.line) == Some(old.line)
            && change.after(old.line)
            && old.next < out.len()
        {
            let rest = out.len() - old.next;
            out.splice(w.from..old.next, made).for_each(drop);
            self.kept_tail(rest);
            return Stop::Limit(k);
        }
        let tail = self.keep_tail(src, change, (&mut made, &mut out[..]), old, w);
        self.kept_tail(tail);
        out.truncate(w.from);
        out.append(&mut made);
        Stop::Limit(k)
    }

    /// The rest of the text from the place of the walk `w`, where it stopped at the limit, into
    /// `made`: each old block of `out` whose text, and the line after it that ends it, are the new
    /// lines at its shifted place stays with its rows; the lines that no such block holds are
    /// blocks that are not rendered (DOC-10, DOC-17). The old blocks at the end that stay, with no
    /// block put in or taken away after them: the blocks at the end of before.
    fn keep_tail(
        &mut self,
        src: &[(String, Mark)],
        change: &Change,
        (made, out): (&mut Vec<Block>, &mut [Block]),
        mut old: Old,
        w: &Walk,
    ) -> usize {
        let (mut line, mut fenced, mut kept) = (w.line, w.fenced, 0);
        while let Some((b, from)) = old.take(out) {
            let len = b.src.len();
            // A block out of the change is at its shifted place; one in it keeps a copy of its lines.
            let next = change.shifted(from + len).unwrap_or(0);
            let after = out.get(old.next).and_then(|n| n.lines(src, next).first());
            let held = from < change.held && from + len >= change.same();
            let same = |p: usize| {
                !held
                    && (change.unchanged(from, len + 1)
                        || (src.get(p..p + len) == Some(b.lines(src, p))
                            && src.get(p + len) == after))
            };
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
    fn push_raw(
        &mut self,
        src: &[(String, Mark)],
        lines: Range<usize>,
        (at, fenced): (&Parse, Option<Opener>),
        out: &mut Vec<Block>,
    ) {
        let mut splits = Splits::new(src, lines.start, fenced);
        let mut start = lines.start;
        while start < lines.end {
            let end = splits
                .next()
                .map_or(lines.end, |part| part.end.min(lines.end));
            let block = Block::raw(&src[start..end], at, self.width);
            self.note_tags(&block);
            out.push(block);
            start = end;
        }
    }
}
