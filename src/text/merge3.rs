//! A three-way merge by lines, the diff3 of `git merge-file` (WRITE-12, WRITE-18, the draft ADR
//! 0032): the changes of two texts from one base, each a list of hunks of lines. Hunks of the two
//! sides that change a common line of the base, or that touch, form one chunk: the two sides of a
//! chunk meet unless they make the same text there (S74-15). Only hunks that stand apart merge,
//! each whole, so no line of either side breaks (S74-4, S74-5). The merge also gives the changes
//! that it puts into `mine`, so that the editor applies them with no second diff (S74-16).
use similar::{Algorithm, DiffOp, capture_diff_slices};

/// The lines of base `start..end` that a side puts `new` in the place of.
#[derive(Clone, Copy, PartialEq)]
struct Hunk<'a> {
    start: usize,
    end: usize,
    new: &'a [&'a str],
}

/// The lines of `text`, without their new lines; after a last new line comes an empty line.
fn lines(text: &str) -> Vec<&str> {
    if text.is_empty() { Vec::new() } else { text.split('\n').collect() }
}

/// The hunks of the change from `base` to `other`; next hunks are one. With `back`, the diff runs
/// from the end of the texts: where two diffs are as short, it takes the other one (S74-15).
fn hunks<'a>(base: &[&str], other: &'a [&'a str], back: bool) -> Vec<Hunk<'a>> {
    let (nb, no) = (base.len(), other.len());
    let ops = match back {
        false => capture_diff_slices(Algorithm::Myers, base, other),
        true => {
            let (rb, ro): (Vec<&str>, Vec<&str>) = (base.iter().rev().copied().collect(), other.iter().rev().copied().collect());
            let mut ops = capture_diff_slices(Algorithm::Myers, &rb, &ro);
            ops.reverse();
            ops
        }
    };
    let flip = |r: std::ops::Range<usize>, n: usize| if back { n - r.end..n - r.start } else { r };
    let mut out: Vec<(usize, usize, std::ops::Range<usize>)> = Vec::new();
    for op in ops {
        let (old, new) = (flip(op.old_range(), nb), flip(op.new_range(), no));
        match out.last_mut() {
            _ if matches!(op, DiffOp::Equal { .. }) => {}
            Some((_, end, was)) if *end == old.start && was.end == new.start => (*end, was.end) = (old.end, new.end),
            _ => out.push((old.start, old.end, new)),
        }
    }
    out.into_iter().map(|(start, end, new)| Hunk { start, end, new: &other[new] }).collect()
}

/// A run of the base that one side or both change: the base lines `start..end`, and the hunks of
/// `mine` and of `theirs` in it.
struct Chunk<'a> {
    start: usize,
    end: usize,
    mine: Vec<Hunk<'a>>,
    theirs: Vec<Hunk<'a>>,
}

/// The chunks of the hunks of the two sides: hunks that overlap or touch are one chunk, and so are
/// hunks with no anchor between them, a line of the base that stays where it is for each diff
/// (`stays`): there the two diffs could have put the lines in other places, as git can (S74-15,
/// S74-24).
fn chunks<'a>(mine: Vec<Hunk<'a>>, theirs: Vec<Hunk<'a>>, anchor: impl Fn(usize) -> bool) -> Vec<Chunk<'a>> {
    let mut all: Vec<(Hunk, bool)> = mine.into_iter().map(|h| (h, false)).chain(theirs.into_iter().map(|h| (h, true))).collect();
    all.sort_by_key(|(h, side)| (h.start, h.end, *side));
    let mut out: Vec<Chunk> = Vec::new();
    for (h, theirs) in all {
        let chunk = match out.last_mut() {
            Some(c) if h.start <= c.end || !(c.end..h.start).any(&anchor) => c,
            _ => {
                out.push(Chunk { start: h.start, end: h.end, mine: Vec::new(), theirs: Vec::new() });
                out.last_mut().expect("the chunk")
            }
        };
        chunk.end = chunk.end.max(h.end);
        if theirs { chunk.theirs.push(h) } else { chunk.mine.push(h) }
    }
    out
}

/// The lines of one side over the base lines `start..end`: the base with its hunks there.
fn side<'a>(base: &[&'a str], (start, end): (usize, usize), hunks: &[Hunk<'a>]) -> Vec<&'a str> {
    let (mut out, mut at) = (Vec::new(), start);
    for h in hunks {
        out.extend(base[at..h.start].iter().copied().chain(h.new.iter().copied()));
        at = h.end;
    }
    out.extend(base[at..end].iter().copied());
    out
}

/// The lines that `a` and `b` have in common, in one longest run of them.
fn common(a: &[&str], b: &[&str]) -> usize {
    capture_diff_slices(Algorithm::Myers, a, b).iter().map(|op| if let DiffOp::Equal { len, .. } = op { *len } else { 0 }).sum()
}

/// The hunks around a line that the check of an anchor takes in, on each side of the line.
const AROUND: usize = 3;

/// The line `i` of `base` stands where it is in `other` for each diff, as for git: each shortest
/// diff keeps it, so none crosses it with another line (S74-24); and for a line that repeats, as a
/// blank line, each shortest diff keeps its partner in `other` too, so that no diff slides a hunk
/// over it in a run of equal lines, as git does. The check of the shortest diffs takes in the
/// parts of the texts from `AROUND` hunks of `other` before the line to `AROUND` hunks after it.
fn stays(base: &[&str], other: &[&str], hunks: &[Hunk], i: usize, repeats: bool) -> bool {
    let before = hunks.iter().take_while(|h| h.end <= i).count();
    let shift = |n: usize| hunks[..n].iter().map(|h| h.new.len() as isize - (h.end - h.start) as isize).sum::<isize>();
    let at = |x: usize, n: usize| x.checked_add_signed(shift(n)).expect("a line of the other text");
    let (first, last) = (before.saturating_sub(AROUND), (before + AROUND).min(hunks.len()));
    let lo = if first == 0 { 0 } else { hunks[first - 1].end };
    let hi = if last == hunks.len() { base.len() } else { hunks[last].start };
    let (b, o) = (&base[lo..hi], &other[at(lo, first)..at(hi, last)]);
    // The diff of the whole is a shortest one, so its part here is a shortest diff of the parts.
    let all = b.len() - hunks[first..last].iter().map(|h| h.end - h.start).sum::<usize>();
    // A line that repeats is kept with its own partner: each shortest diff keeps that one too.
    let j = at(i, before) - at(lo, first);
    common(&without(b, i - lo), o) < all && (!repeats || common(b, &without(o, j)) < all)
}

/// `lines` with no line `k`.
fn without<'a>(lines: &[&'a str], k: usize) -> Vec<&'a str> {
    lines[..k].iter().chain(&lines[k + 1..]).copied().collect()
}

/// The number of each line of `lines`.
fn count<'a>(lines: &[&'a str]) -> std::collections::HashMap<&'a str, usize> {
    let mut n = std::collections::HashMap::new();
    lines.iter().for_each(|l| *n.entry(*l).or_default() += 1);
    n
}

/// A change that the merge puts into `mine`: its lines `start..end` become `lines`.
pub type Edit = (usize, usize, Vec<String>);

/// `base` with the changes to `mine` and to `theirs`, and the changes that go into `mine`; none
/// when two of them meet. The diffs run from the start and from the end of the texts, and both
/// must give the same merge: where the two diffs of a side can put its lines in other places, as
/// git can, the merge asks (S74-15).
pub fn merge3_edits(base: &str, mine: &str, theirs: &str) -> Option<(String, Vec<Edit>)> {
    // The empty line after a last new line is a line of its own; where git counts the lines
    // otherwise, the check of the anchors asks (S74-28).
    let (b, m, t) = (lines(base), lines(mine), lines(theirs));
    let (text, edits) = merge_with(&b, &m, &t, false)?;
    if merge_with(&b, &m, &t, true)?.0 != text {
        return None;
    }
    Some((text, edits))
}

/// The merge of the lines `b`, `m` and `t` with the diffs of one direction.
fn merge_with(b: &[&str], m: &[&str], t: &[&str], back: bool) -> Option<(String, Vec<Edit>)> {
    let counts = [count(b), count(m), count(t)];
    let (hm, ht) = (hunks(b, m, back), hunks(b, t, back));
    let once = |line: &str| counts.iter().all(|n| n.get(line) == Some(&1));
    let anchor = |i: usize| stays(b, m, &hm, i, !once(b[i])) && stays(b, t, &ht, i, !once(b[i]));
    let (mut out, mut at, mut edits, mut shift) = (Vec::with_capacity(b.len()), 0, Vec::new(), 0isize);
    for c in chunks(hm.clone(), ht.clone(), anchor) {
        out.extend(b[at..c.start].iter().copied());
        let (ours, other) = (side(b, (c.start, c.end), &c.mine), side(b, (c.start, c.end), &c.theirs));
        let take = match (c.mine.is_empty(), c.theirs.is_empty()) {
            (false, true) => ours.clone(),
            (true, false) => other,
            _ if ours == other => ours.clone(),
            _ => return None,
        };
        let from = c.start.checked_add_signed(shift).expect("a line of mine");
        if take != ours {
            edits.push((from, from + ours.len(), take.iter().map(|l| l.to_string()).collect()));
        }
        shift += ours.len() as isize - (c.end - c.start) as isize;
        out.extend(take);
        at = c.end;
    }
    out.extend(b[at..].iter().copied());
    Some((out.join("\n"), edits))
}

/// `base` with the changes to `mine` and to `theirs`; none when two of them meet.
pub fn merge3(base: &str, mine: &str, theirs: &str) -> Option<String> {
    merge3_edits(base, mine, theirs).map(|(text, _)| text)
}

#[cfg(test)]
#[path = "merge3_tests.rs"]
mod tests;
