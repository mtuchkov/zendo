//! The place of an edit in a document: the lines that stay the same at its start and at its end,
//! so that the walk of the blocks finds the old block at each place after it (DOC-15, DOC-16).
use super::Mark;

/// Where the text changed: the lines that stay the same at the start, and the lines of the old and
/// of the new text where the lines that stay the same at the end start.
pub(super) struct Change {
    same: usize,
    old_end: usize,
    pub(super) new_end: usize,
}

impl Change {
    /// The change from the old text, block by block, to `src`.
    pub(super) fn of<'a, I>(old: I, src: &[(String, Mark)]) -> Change
    where
        I: DoubleEndedIterator<Item = &'a [(String, Mark)]> + Clone,
    {
        let old_len: usize = old.clone().map(<[_]>::len).sum();
        let same = old.clone().flatten().zip(src).take_while(|(a, b)| a == b).count();
        let room = old_len.min(src.len()) - same;
        let after = old.rev().flat_map(|b| b.iter().rev()).zip(src.iter().rev()).take(room).take_while(|(a, b)| a == b).count();
        Change { same, old_end: old_len - after, new_end: src.len() - after }
    }

    /// No change: each line is the old line.
    pub(super) fn none() -> Change {
        Change { same: 0, old_end: 0, new_end: 0 }
    }

    /// The lines that stay the same at the start.
    pub(super) fn same(&self) -> usize {
        self.same
    }

    /// The line of the old text that is the new line `line`: none in the change.
    pub(super) fn old_line(&self, line: usize) -> Option<usize> {
        if line < self.same {
            Some(line)
        } else {
            (line >= self.new_end).then(|| line - self.new_end + self.old_end)
        }
    }

    /// The place in the new text of the old line `line`: the same before the change, and shifted by
    /// the change from its start on. The old lines there are the new ones only out of the change.
    pub(super) fn shifted(&self, line: usize) -> Option<usize> {
        if line < self.same { Some(line) } else { (line + self.new_end).checked_sub(self.old_end) }
    }

    /// Whether the old lines `line..line + len` are out of the change: the new lines at their
    /// shifted place are the same.
    pub(super) fn unchanged(&self, line: usize, len: usize) -> bool {
        line >= self.old_end || line + len <= self.same
    }
}
