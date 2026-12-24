//! The text of a save of a document (UNDO-16, BUDGET-1). A save makes the text once, in the bytes
//! of an older text that no other part holds, so the text takes no new pages. While the editor
//! knows the lines that changed since the last save, the lines before them and after them come
//! from the text of that save in one copy each, with no walk over each line, and the diff of the
//! loglet scans only the bytes between them.
use super::{Editor, History, Op, Shared};
use std::ops::Range;
use std::{cell, mem};

/// The lines that changed since the text of the last save, which was the text of the editor: the
/// lines of that text, and the lines at the start and at the end that each change since kept
/// (DOC-7).
#[derive(Clone, Copy, Debug)]
pub(super) struct Mark {
    lines: usize,
    same: usize,
    after: usize,
    /// The chars of that text, when a diff counted them.
    chars: Option<usize>,
}

/// A text that a save made over the text `old` of the last save: the bytes at its start and at its
/// end that are the bytes of `old`. A text is named by its place and its length.
#[derive(Clone, Copy, Debug)]
pub(super) struct Known {
    old: (usize, usize),
    new: (usize, usize),
    start: usize,
    end: usize,
}

thread_local! {
    static JOINED: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// The lines that the saves on this thread took one by one: a test sees that a save after a save
/// takes only the lines that changed (BUDGET-1).
pub fn lines_joined() -> usize {
    JOINED.get()
}

/// Each line of `lines` with a new line after it, at the end of `text`.
fn join(text: &mut String, lines: &[String]) {
    JOINED.set(JOINED.get() + lines.len());
    lines
        .iter()
        .for_each(|line| text.extend([line.as_str(), "\n"]));
}

/// A document from this many bytes takes its first save in room that the runtime made: the new
/// pages of a smaller text take a millisecond or two (BUDGET-1).
pub const SPARE_FROM: usize = 4 << 20;

impl History {
    /// A change of the text kept `same` lines at its start and `after` lines at its end.
    pub(in crate::text::editor) fn fold(&mut self, same: usize, after: usize) {
        if let Some(mark) = &mut self.mark {
            (mark.same, mark.after) = (mark.same.min(same), mark.after.min(after));
        }
    }
}

impl Editor {
    /// The text of the editor is `logged`, the text of the last save: the changes after it are
    /// folded into its mark.
    pub(super) fn mark_saved(&mut self) {
        self.mark_counted(None);
    }

    /// The text of the editor is `logged` as under the mark `before`, when there is one: the chars
    /// that it counted stay.
    pub(super) fn mark_again(&mut self, before: Option<Mark>) {
        self.mark_counted(before.and_then(|m| m.chars));
    }

    fn mark_counted(&mut self, chars: Option<usize>) {
        self.history.mark = Some(Mark {
            lines: self.lines.len(),
            same: usize::MAX,
            after: usize::MAX,
            chars,
        });
    }

    /// The room that the next save of a document of `SPARE_FROM` bytes or more takes, when the
    /// editor keeps none: the runtime makes it, so the first save takes no new pages on the loop
    /// (BUDGET-1).
    pub fn spare_wanted(&self) -> Option<usize> {
        let h = &self.history;
        let bytes = h.logged.len() + h.logged.len() / 64 + 64;
        (h.document && h.logged.len() >= SPARE_FROM && h.spare.capacity() <= h.logged.len())
            .then_some(bytes)
    }

    /// Room for the text of the next save, which the runtime made: the editor takes it while it keeps
    /// less.
    pub fn take_spare(&mut self, room: String) {
        if self.history.spare.capacity() < room.capacity() {
            self.history.spare = Shared::new(room);
        }
    }

    /// The document is on disk as `saved`: the change since the last save is one operation
    /// (UNDO-16). A new operation trims the undone ones (UNDO-3). The loglet shares the text; with
    /// `whole`, the text of the editor is `saved`, and a document of it takes it with no copy
    /// (BUDGET-1). The diff skips the bytes that `saved_text` knows are the ones of before, and
    /// counts the chars of the text only at its shorter end.
    pub fn flush(&mut self, saved: Shared, whole: bool) {
        let h = &mut self.history;
        let named = |text: &Shared| (text.place(), text.len());
        let known = h
            .known
            .take()
            .filter(|k| k.old == named(&h.logged) && k.new == named(&saved));
        let (op, chars) = Op::diff_counted(
            &h.logged,
            &saved,
            known.map_or((0, 0), |k| (k.start, k.end)),
            h.mark.and_then(|m| m.chars),
        );
        h.log.record(op);
        // A save of the same text shares the bytes of the last save: the older text stays spare.
        let old = mem::replace(&mut h.logged, saved);
        if old.place() != h.logged.place() {
            h.spare = old;
        }
        h.logged_at = whole.then_some(self.version);
        h.mark = None;
        if whole {
            self.mark_counted(Some(chars));
        }
    }

    /// A change made the text of the editor the text of the loglet, as the trim of its end after
    /// a save of the trimmed text: a document of it takes that text with no copy, and the store
    /// that shares it stays its head (BUDGET-1). Only an equal text is taken.
    pub fn logged_again(&mut self) {
        let len = self.lines.iter().map(|l| l.len() + 1).sum::<usize>() - 1;
        let h = &mut self.history;
        if h.logged.len() == len
            && h.logged
                .split('\n')
                .eq(self.lines.iter().map(String::as_str))
        {
            h.logged_at = Some(self.version);
            self.mark_saved();
        }
    }

    /// The text as a save writes it to its file: its end trimmed as `str::trim_end` trims it, then
    /// one new line, made once and shared, with its lines counted (BUDGET-1). True when the trim
    /// took nothing: the text without the new line is the text of the editor.
    pub fn saved_text(&mut self) -> (Shared, bool) {
        if let Some(same) = self.unchanged_text() {
            return same;
        }
        let mut text = mem::take(&mut self.history.spare)
            .reuse()
            .unwrap_or_default();
        let known = self
            .history
            .mark
            .map(|mark| self.copy_kept(&mut text, mark));
        if known.is_none() {
            room(&mut text, self.lines.iter().map(|l| l.len() + 1).sum());
            join(&mut text, &self.lines);
        }
        debug_assert!(
            text[..text.len() - 1]
                .split('\n')
                .eq(self.lines.iter().map(String::as_str)),
            "the text of a save is the text of the editor"
        );
        let kept = text[..text.len() - 1].trim_end().len();
        let whole = kept == text.len() - 1;
        let gone = text.as_bytes()[kept..]
            .iter()
            .filter(|b| **b == b'\n')
            .count()
            - 1;
        text.truncate(kept);
        text.push('\n');
        let saved = Shared::counted(text, self.lines.len() - gone);
        let old = (self.history.logged.place(), self.history.logged.len());
        let new = (saved.place(), saved.len() - 1);
        self.history.known = known.map(|(start, end)| Known {
            old,
            new,
            start,
            end: if whole { end.saturating_sub(1) } else { 0 },
        });
        (saved, whole)
    }

    /// The text of the last save, when no change came since and the trim takes nothing: its bytes
    /// hold the new line after it, and the save shares them with no copy (BUDGET-1).
    fn unchanged_text(&mut self) -> Option<(Shared, bool)> {
        let h = &self.history;
        h.mark.filter(|m| {
            m.same == usize::MAX && m.after == usize::MAX && m.lines == self.lines.len()
        })?;
        let saved = h
            .logged
            .and_new_line(self.lines.len())
            .filter(|_| h.logged.trim_end().len() == h.logged.len())?;
        let (old, new) = (
            (h.logged.place(), h.logged.len()),
            (saved.place(), h.logged.len()),
        );
        self.history.known = Some(Known {
            old,
            new,
            start: old.1,
            end: 0,
        });
        Some((saved, true))
    }

    /// The text of the editor with a new line after each line, in `text`: the lines that the mark
    /// names as kept are copied from the text of the last save in one piece at the start and one
    /// at the end. The bytes at the start and at the end that are the ones of that text.
    fn copy_kept(&self, text: &mut String, mark: Mark) -> (usize, usize) {
        // The text of the last save with its new line at the end, as this text has one.
        let old: &str = &self.history.logged;
        let body = old.len() + 1;
        let lines = mark.lines.min(self.lines.len());
        let same = mark.same.min(lines);
        let after = mark.after.min(lines - same);
        let start = if same <= mark.lines - same {
            self.lines[..same].iter().map(|l| l.len() + 1).sum()
        } else {
            after_new_lines_back(old, mark.lines - same)
        };
        let end = after_new_lines(old, start, mark.lines - after - same);
        let changed = &self.lines[same..self.lines.len() - after];
        room(
            text,
            body - (end - start) + changed.iter().map(|l| l.len() + 1).sum::<usize>(),
        );
        push_part(text, old, 0..start);
        join(text, changed);
        push_part(text, old, end..body);
        (start, body - end)
    }
}

/// Room for `bytes` in the empty `text`, with a little more for the growth of the text: bytes that
/// come back as spare are used again (BUDGET-1).
fn room(text: &mut String, bytes: usize) {
    if text.capacity() < bytes {
        text.reserve_exact(bytes + bytes / 64);
    }
}

/// The byte after the `n`-th new line from the end of `old`, with a new line after it.
fn after_new_lines_back(old: &str, n: usize) -> usize {
    match n {
        0 => old.len() + 1,
        n => old
            .rmatch_indices('\n')
            .nth(n - 1)
            .map_or(0, |(at, _)| at + 1),
    }
}

/// The byte after the `n`-th new line from the byte `from` of `old`, with a new line after it.
fn after_new_lines(old: &str, from: usize, n: usize) -> usize {
    match n {
        0 => from,
        n => old[from.min(old.len())..]
            .match_indices('\n')
            .nth(n - 1)
            .map_or(old.len() + 1, |(at, _)| from + at + 1),
    }
}

/// The bytes `part` of `old` with a new line after it.
fn push_part(text: &mut String, old: &str, part: Range<usize>) {
    text.push_str(&old[part.start.min(old.len())..part.end.min(old.len())]);
    if part.end > old.len() && part.start <= old.len() {
        text.push('\n');
    }
}
