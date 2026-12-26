//! The comments of documentation of a code file in read mode (FILES-119, FILES-120): the language
//! server gives their lines, and each comment is one block that renders as markdown
//! (`doc_comment.rs`, FILES-125); every other line stays code, a block of its own. Write mode hides
//! them: it shows the source (FILES-23). A change of the text moves them with their lines and cuts
//! a comment where it took lines out of it, until the server gives them again for the new text.
//! The lines whose blocks change render again as after an edit, up to the limit of rows (DOC-10,
//! DOC-16).
use super::change::Change;
use super::{Block, Kept, Mark, Parse};
use std::collections::BTreeSet;
use std::ops::Range;
use std::{cell, iter, mem};

/// The lines of the comments of documentation, sorted, with no line in two of them, whether they
/// show, and the version of the text that the server gave them for. Two comments touch only where
/// the kind of their marks changes.
#[derive(Clone, Debug)]
pub(super) struct Docs {
    lines: Vec<Range<usize>>,
    on: bool,
    version: Option<u64>,
}

impl Default for Docs {
    fn default() -> Self {
        Docs {
            lines: Vec::new(),
            on: true,
            version: None,
        }
    }
}

impl Docs {
    /// The comment that holds the line `line`, while the comments show.
    fn of(&self, line: usize) -> Option<&Range<usize>> {
        let i = self.lines.partition_point(|r| r.end <= line);
        self.lines.get(i).filter(|r| self.on && r.start <= line)
    }

    /// The lines from the first to the last one that is in a comment.
    fn span(&self) -> Option<Range<usize>> {
        Some(self.lines.first()?.start..self.lines.last()?.end)
    }
}

/// The comments `lines` sorted, with no empty one, and the ones that meet or touch as one: a
/// comment is one block (FILES-125).
fn joined(mut lines: Vec<Range<usize>>) -> Vec<Range<usize>> {
    lines.retain(|r| !r.is_empty());
    lines.sort_by_key(|r| r.start);
    lines.dedup_by(|b, a| {
        b.start <= a.end && {
            a.end = a.end.max(b.end);
            true
        }
    });
    lines
}

thread_local! {
    /// The lines whose mark the cuts of the comments of this thread read: a test counts the work.
    static MARKS: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// The lines whose mark the cuts of the comments of this thread read so far (BUDGET-1).
#[cfg(test)]
pub(super) fn marks_read() -> usize {
    MARKS.get()
}

/// The comments `lines` of the text `src`, cut where the kind of the mark of their lines changes:
/// each kind documents another thing, as the module or the item below (FILES-119).
fn by_kind(
    lines: impl IntoIterator<Item = Range<usize>>,
    src: &(impl super::table_find::Source + ?Sized),
) -> Vec<Range<usize>> {
    let opener = |i: usize| {
        MARKS.set(MARKS.get() + 1);
        src.line(i).and_then(super::doc_comment::opener)
    };
    let cut = |r: Range<usize>| {
        let mut kind = opener(r.start);
        let cuts: Vec<usize> = (r.start + 1..r.end)
            .filter(|&i| opener(i).is_some_and(|k| kind.replace(k) != Some(k)))
            .collect();
        let ends = cuts.iter().copied().chain(iter::once(r.end));
        iter::once(r.start)
            .chain(cuts.iter().copied())
            .zip(ends)
            .map(|(a, b)| a..b)
            .collect::<Vec<_>>()
    };
    lines.into_iter().flat_map(cut).collect()
}

/// The lines whose state differs between the comments `a` and `b`: from the first one to the last.
/// A start and an end are apart, so two comments that touch differ from one comment.
fn differ(a: &[Range<usize>], b: &[Range<usize>]) -> Option<Range<usize>> {
    let edges = |rs: &[Range<usize>]| {
        rs.iter()
            .flat_map(|r| [(r.start, false), (r.end, true)])
            .collect::<BTreeSet<(usize, bool)>>()
    };
    let (ea, eb) = (edges(a), edges(b));
    let mut changed = ea.symmetric_difference(&eb).map(|e| e.0);
    let first = changed.next()?;
    let last = changed.last().unwrap_or(first);
    // A comment that starts at the first edge that changed starts a line before it at most.
    Some(first.saturating_sub(1)..last + 1)
}

impl Kept {
    /// The state `at` at the start of the line `line` of `src`, after the state at the end of the
    /// line before: in a code file a block has the state of its own kind, of code or of the
    /// comment that holds it, with no state from the block before (DOC-16, FILES-119).
    pub(super) fn state_at(&self, src: &[(String, Mark)], line: usize, at: &mut Parse) {
        if !self.is_code() {
            return;
        }
        *at = match self.docs.of(line) {
            None => self.first.clone(),
            Some(r) => {
                Parse::doc_start(src.get(r.start).map_or("", |(l, _)| l.as_str()), &self.lang)
            }
        };
    }

    /// The end of the block of a code file that starts at the line `line`: the end of the comment
    /// that holds it, else the line after it (DOC-8, FILES-125).
    pub(super) fn code_part_end(&self, line: usize) -> usize {
        self.docs.of(line).map_or(line + 1, |r| r.end)
    }

    /// The block of `out` where a walk from the block `from` starts: the block that holds the first
    /// line of the comment that the block `from` starts in, as a block that is not rendered can
    /// (DOC-16, FILES-125).
    pub(super) fn comment_head(&self, out: &[Block], from: usize) -> usize {
        let line = self.prefix(out, from).0;
        let Some(r) = self
            .docs
            .of(line)
            .filter(|r| self.is_code() && r.start < line)
        else {
            return from;
        };
        let (mut i, mut at) = (from, line);
        while i > 0 && at > r.start {
            i -= 1;
            at -= out[i].src.len();
        }
        i
    }

    /// The comments of documentation of a code file are the lines `lines` of the text of the
    /// version `version`: each line whose state changed renders again, up to the end of the rows
    /// `rows` from the top, and the rows above them are skimmed (DOC-10, D16-8). False when no
    /// row changed.
    pub fn comment(
        &mut self,
        mut lines: Vec<Range<usize>>,
        version: Option<u64>,
        rows: Option<Range<usize>>,
    ) -> bool {
        let n = self.src.len();
        lines
            .iter_mut()
            .for_each(|r| *r = r.start.min(n)..r.end.min(n));
        let lines = by_kind(joined(lines), &self.src[..]);
        let changed = differ(&self.docs.lines, &lines).filter(|_| self.docs.on && self.is_code());
        (self.docs.lines, self.docs.version) = (lines, version);
        changed.is_some_and(|c| self.restate(c, rows))
    }

    /// The comments of documentation show, or not: write mode shows the source (FILES-23). Their
    /// lines render again up to the end of the rows `rows`, as `comment`.
    pub fn show_comments(&mut self, on: bool, rows: Option<Range<usize>>) {
        if self.docs.on == on {
            return;
        }
        let span = self.docs.span();
        self.docs.on = on;
        if let Some(span) = span.filter(|_| self.is_code()) {
            self.restate(span, rows);
        }
    }

    /// The lines of the comments of documentation, and the version of the text that they are of.
    pub fn comments(&self) -> (&[Range<usize>], Option<u64>) {
        (&self.docs.lines, self.docs.version)
    }

    /// The line `line` shows as a line of a comment of documentation: no highlight of the file
    /// paints it (FILES-119).
    pub fn shows_comment(&self, line: usize) -> bool {
        self.is_code() && self.docs.of(line).is_some()
    }

    /// The lines of each comment after the change `change` of the text, with its new lines
    /// `lines`: the ones before it stay, the ones after it move with it, and the ones in it go
    /// (FILES-120); comments that touch then are one comment, as the places that the server gives
    /// are, unless the kind of their marks differs (FILES-119, FILES-125).
    pub(super) fn shift_docs(&mut self, change: &Change, lines: &[(String, Mark)]) {
        let (same, old_end, new_end) = (change.same(), change.old_end, change.new_end);
        if self.docs.lines.is_empty() || (same == old_end && same == new_end) {
            return;
        }
        let moved = |l: usize| l - old_end + new_end;
        let parts = |r: &Range<usize>| {
            [
                r.start..r.end.min(same),
                moved(r.start.max(old_end))..moved(r.end.max(old_end)),
            ]
        };
        let mut parts: Vec<Range<usize>> = self
            .docs
            .lines
            .iter()
            .flat_map(parts)
            .filter(|r| !r.is_empty())
            .collect();
        // Only the part that ends at the change and the part after it can touch now: the others
        // were cut already, and move (BUDGET-1).
        let i = parts.partition_point(|r| r.end < same);
        if let [a, b, ..] = &parts[i..]
            && a.end == same
            && b.start == same
            && same == new_end
        {
            let text = super::walk::Spliced {
                old: &self.src,
                same,
                lines,
                old_end,
            };
            let cut = by_kind(iter::once(a.start..b.end), &text);
            parts.splice(i..i + 2, cut);
        }
        self.docs.lines = parts;
    }

    /// The lines `lines` of the same text render again from the states at their starts, as an edit
    /// of them does, up to the end of the rows `rows`; the rows above them are skimmed (DOC-10,
    /// D16-8). False before the first update, which has no blocks yet.
    fn restate(&mut self, lines: Range<usize>, rows: Option<Range<usize>>) -> bool {
        if self.blocks.is_empty() {
            return false;
        }
        let n = self.src.len();
        let change = Change::known(n, n, lines.start, n.saturating_sub(lines.end));
        if let Some(r) = &rows {
            self.skim_above(r.start);
        }
        let owned = self.own_changed(&change);
        let src = mem::take(&mut self.src);
        let mut out = mem::take(&mut self.blocks);
        self.begin(out.len(), false);
        self.pass.owned = owned;
        self.skim_before(&change);
        self.changed = 0;
        self.walk_change(&src, &change, &mut out, rows.map(|r| r.end));
        self.unrender(&src, &mut out, lines);
        self.finish(&src, out);
        self.src = src;
        true
    }

    /// The blocks of `out` from the first one that is not current, whose lines meet `lines` and
    /// that keep the rows of a state of before that is wrong for their line, go back to their
    /// source, not rendered: a window renders them from the state of their lines (DOC-17, DOC-25,
    /// FILES-119).
    fn unrender(&mut self, src: &[(String, Mark)], out: &mut [Block], lines: Range<usize>) {
        let Some(first) = self.stale.filter(|s| *s < out.len()) else {
            return;
        };
        let count = out.len();
        let starts = out[first..]
            .iter()
            .scan(self.prefix(out, first).0, |line, b| {
                Some(mem::replace(line, *line + b.src.len()))
            });
        // Only a block whose state is of the wrong kind for its line, or a comment of other lines
        // than the comment of its line: a line of code that stays keeps its rows.
        let wrong = |b: &Block, line: usize| {
            self.docs.of(line).map_or(b.at.is_doc(), |r| {
                !b.at.is_doc() || r.start != line || r.len() != b.src.len()
            })
        };
        let meet = |(i, line): &(usize, usize)| {
            line + out[*i].src.len() > lines.start && out[*i].known() && wrong(&out[*i], *line)
        };
        let old: Vec<(usize, usize)> = (first..)
            .zip(starts)
            .take_while(|(_, line)| *line < lines.end)
            .filter(meet)
            .collect();
        for (i, line) in old {
            let at = out[i].at.clone();
            let raw = Block::raw(out[i].lines(src, line), &at, self.width);
            self.changed = self.changed.min(i);
            self.touch(i, count);
            let old = mem::replace(&mut out[i], raw);
            self.put_spare(old, src, line);
        }
    }
}

#[cfg(test)]
#[path = "kept_docs_tests.rs"]
mod tests;
