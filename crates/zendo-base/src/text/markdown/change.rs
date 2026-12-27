//! The place of an edit in a document: the lines that stay the same at its start and at its end,
//! so that the walk of the blocks finds the old block at each place after it (DOC-15, DOC-16).
use super::Mark;
use crate::text::memo::Fast;
use std::collections::HashMap;
use std::hash::BuildHasherDefault;
use std::{cell, iter};

thread_local! {
    /// The lines of the texts that the models compared or copied on this thread.
    static LINES_READ: cell::Cell<usize> = const { cell::Cell::new(0) };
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
    /// The lines from `same` up to it are the same in both texts, but a multiline table over them
    /// can hold them: no block of them comes back for its text alone (NOTE-47).
    pub(super) held: usize,
}

impl Change {
    /// The change from the old text `old` to the new text `new`, whose lines are the same as the
    /// old ones by `eq`: a compare of the lines from both ends.
    pub(super) fn of<T>(
        old: &[(String, Mark)],
        new: &[T],
        eq: impl Fn(&(String, Mark), &T) -> bool,
    ) -> Change {
        let same = old.iter().zip(new).take_while(|(a, b)| eq(a, b)).count();
        let room = old.len().min(new.len()) - same;
        let after = old
            .iter()
            .rev()
            .zip(new.iter().rev())
            .take(room)
            .take_while(|(a, b)| eq(a, b))
            .count();
        read(same + after);
        Change::known(old.len(), new.len(), same, after)
    }

    /// The change from a text of `old` lines to one of `new` lines whose first `same` lines and
    /// last `after` lines are the old ones, as the editor knows them (DOC-7).
    pub(super) fn known(old: usize, new: usize, same: usize, after: usize) -> Change {
        let same = same.min(old).min(new);
        let after = after.min(old.min(new) - same);
        Change {
            same,
            old_end: old - after,
            new_end: new - after,
            held: same,
        }
    }

    /// The change with no line at its start or at its end that has the same text, but for the
    /// spaces at its ends, in the old text `old` and in its new lines `new`, the lines
    /// `same..new_end` of the new text: an editor can name more lines than changed, and an Enter
    /// at the start of a line moves the line with an indent (D28-12).
    pub(super) fn narrowed(&self, old: &[(String, Mark)], new: &[(String, Mark)]) -> Change {
        let inner = Change::of(&old[self.same..self.old_end], new, |(a, _), (b, _)| {
            a.trim() == b.trim()
        });
        let at = |line: usize| self.same + line;
        Change {
            same: at(inner.same),
            old_end: at(inner.old_end),
            new_end: at(inner.new_end),
            held: at(inner.same),
        }
    }

    /// No change: each line is the old line.
    pub(super) fn none() -> Change {
        Change {
            same: 0,
            old_end: 0,
            new_end: 0,
            held: 0,
        }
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
        if line < self.same {
            Some(line)
        } else {
            (line + self.new_end).checked_sub(self.old_end)
        }
    }

    /// Whether each old line from `line` on is after the change: the new lines at their shifted
    /// places are the same.
    pub(super) fn after(&self, line: usize) -> bool {
        line >= self.old_end
    }

    /// Whether the old lines `line..line + len` are out of the change: the new lines at their
    /// shifted place are the same.
    pub(super) fn unchanged(&self, line: usize, len: usize) -> bool {
        line >= self.old_end || line + len <= self.same
    }
}

/// The new line of each old line of a narrowed change, from its old lines `old` to its new lines
/// `new` (D28-15, D28-16). A line whose text, but for the spaces at its ends, the old and the new
/// lines have once goes to its new line, also when it moved. The longest run of such lines in the
/// order of both cuts the change into parts; in each part the other old lines take the other new
/// lines: first the lines of the same text at the ends of the part, then each line the line at its
/// place, an edited line. None for a line that went.
pub(super) fn follow_all(old: &[(String, Mark)], new: &[(String, Mark)]) -> Vec<Option<usize>> {
    read(old.len() + new.len());
    let pairs = pairs(old, new);
    let (mut to, mut taken) = (vec![None; old.len()], vec![false; new.len()]);
    for &(i, j) in &pairs {
        (to[i], taken[j]) = (Some(j), true);
    }
    let run = increasing(pairs);
    let starts = iter::once((0, 0)).chain(run.iter().map(|&(i, j)| (i + 1, j + 1)));
    let (mut olds, mut news) = (Vec::new(), Vec::new());
    for ((old_from, new_from), (old_to, new_to)) in starts.zip(
        run.iter()
            .copied()
            .chain(iter::once((old.len(), new.len()))),
    ) {
        olds.clear();
        olds.extend((old_from..old_to).filter(|&i| to[i].is_none()));
        news.clear();
        news.extend((new_from..new_to).filter(|&j| !taken[j]));
        place(&mut to, (old, &olds), (new, &news));
    }
    to
}

/// The old lines `olds` of a part take its new lines `news`: the lines of the same text at the
/// start and at the end of the part each other, the others the line at their place.
fn place(
    to: &mut [Option<usize>],
    (old, olds): (&[(String, Mark)], &[usize]),
    (new, news): (&[(String, Mark)], &[usize]),
) {
    let same = |(a, b): (&usize, &usize)| old[*a].0.trim() == new[*b].0.trim();
    let head = olds.iter().zip(news).take_while(|&p| same(p)).count();
    let tail = olds[head..]
        .iter()
        .rev()
        .zip(news[head..].iter().rev())
        .take_while(|&p| same(p))
        .count();
    let (olds_mid, news_mid) = (
        &olds[head..olds.len() - tail],
        &news[head..news.len() - tail],
    );
    let ends = olds[..head].iter().zip(&news[..head]).chain(
        olds[olds.len() - tail..]
            .iter()
            .zip(&news[news.len() - tail..]),
    );
    for (&i, &j) in ends.chain(olds_mid.iter().zip(news_mid)) {
        to[i] = Some(j);
    }
}

/// How often a side has a text, and its line when it has it once.
#[derive(Clone, Copy)]
enum Seen {
    No,
    Once(usize),
    More,
}

impl Seen {
    fn and(self, line: usize) -> Seen {
        if let Seen::No = self {
            Seen::Once(line)
        } else {
            Seen::More
        }
    }
}

/// The lines whose text, but for the spaces at its ends, the old lines `old` and the new lines
/// `new` have once each: pairs of the old line and the new line, by the old line. One map with the
/// fast hash of the project: a change of a large file counts each line (D28-17).
fn pairs(old: &[(String, Mark)], new: &[(String, Mark)]) -> Vec<(usize, usize)> {
    let mut seen =
        HashMap::<&str, (Seen, Seen), BuildHasherDefault<Fast>>::with_capacity_and_hasher(
            old.len(),
            Default::default(),
        );
    for (i, (l, _)) in old.iter().enumerate() {
        let at = seen.entry(l.trim()).or_insert((Seen::No, Seen::No));
        at.0 = at.0.and(i);
    }
    for (j, (l, _)) in new.iter().enumerate() {
        if let Some(at) = seen.get_mut(l.trim()) {
            at.1 = at.1.and(j);
        }
    }
    let mut pairs: Vec<(usize, usize)> = seen
        .into_values()
        .filter_map(|at| {
            if let (Seen::Once(i), Seen::Once(j)) = at {
                Some((i, j))
            } else {
                None
            }
        })
        .collect();
    pairs.sort_unstable();
    pairs
}

/// The longest run of `pairs`, in their order, whose second lines grow too.
fn increasing(pairs: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    // No line moved: the pairs are the run already (C34).
    if pairs.windows(2).all(|w| w[0].1 < w[1].1) {
        return pairs;
    }
    let (mut tails, mut before) = (Vec::<usize>::new(), vec![None; pairs.len()]);
    for (i, &(_, j)) in pairs.iter().enumerate() {
        let k = tails.partition_point(|&t| pairs[t].1 < j);
        before[i] = k.checked_sub(1).map(|k| tails[k]);
        if k == tails.len() {
            tails.push(i)
        } else {
            tails[k] = i
        }
    }
    let mut run: Vec<(usize, usize)> = iter::successors(tails.last().copied(), |&i| before[i])
        .map(|i| pairs[i])
        .collect();
    run.reverse();
    run
}

#[cfg(test)]
#[path = "change_tests.rs"]
mod tests;
