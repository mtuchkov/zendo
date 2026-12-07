//! The place of an edit in a document: the lines that stay the same at its start and at its end,
//! so that the walk of the blocks finds the old block at each place after it (DOC-15, DOC-16).
use super::Mark;

thread_local! {
    /// The lines of the texts that the models compared or copied on this thread.
    static LINES_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The lines of the texts that the models compared or copied on this thread: a test sees that a
/// key costs no work in the size of the note (DOC-7, BUDGET-1).
pub fn lines_read() -> usize {
    LINES_READ.get()
}

/// The model compared or copied `n` lines.
pub(super) fn read(n: usize) {
    LINES_READ.set(LINES_READ.get() + n);
}

/// Where the text changed: the lines that stay the same at the start, and the lines of the old and
/// of the new text where the lines that stay the same at the end start.
pub(super) struct Change {
    same: usize,
    pub(super) old_end: usize,
    pub(super) new_end: usize,
}

impl Change {
    /// The change from the old text `old` to the new text `new`, whose lines are the same as the
    /// old ones by `eq`: a compare of the lines from both ends.
    pub(super) fn of<T>(old: &[(String, Mark)], new: &[T], eq: impl Fn(&(String, Mark), &T) -> bool) -> Change {
        let same = old.iter().zip(new).take_while(|(a, b)| eq(a, b)).count();
        let room = old.len().min(new.len()) - same;
        let after = old.iter().rev().zip(new.iter().rev()).take(room).take_while(|(a, b)| eq(a, b)).count();
        read(same + after);
        Change::known(old.len(), new.len(), same, after)
    }

    /// The change from a text of `old` lines to one of `new` lines whose first `same` lines and
    /// last `after` lines are the old ones, as the editor knows them (DOC-7).
    pub(super) fn known(old: usize, new: usize, same: usize, after: usize) -> Change {
        let same = same.min(old).min(new);
        let after = after.min(old.min(new) - same);
        Change { same, old_end: old - after, new_end: new - after }
    }

    /// The change with no line at its start or at its end that has the same text, but for the
    /// spaces at its ends, in the old text `old` and in its new lines `new`, the lines
    /// `same..new_end` of the new text: an editor can name more lines than changed, and an Enter
    /// at the start of a line moves the line with an indent (D28-12).
    pub(super) fn narrowed(&self, old: &[(String, Mark)], new: &[(String, Mark)]) -> Change {
        let inner = Change::of(&old[self.same..self.old_end], new, |(a, _), (b, _)| a.trim() == b.trim());
        let at = |line: usize| self.same + line;
        Change { same: at(inner.same), old_end: at(inner.old_end), new_end: at(inner.new_end) }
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
