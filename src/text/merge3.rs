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

/// The lines of `text`, without their new lines: a last line with no new line is the same line
/// as with one, so a new line at the end changes no line.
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
/// hunks with no anchor between them, a blank line or a line that each of the three texts has
/// once: there the two diffs could have put the lines in other places, as git can (S74-15).
fn chunks<'a>(mine: Vec<Hunk<'a>>, theirs: Vec<Hunk<'a>>, base: &[&str], anchor: impl Fn(&str) -> bool) -> Vec<Chunk<'a>> {
    let mut all: Vec<(Hunk, bool)> = mine.into_iter().map(|h| (h, false)).chain(theirs.into_iter().map(|h| (h, true))).collect();
    all.sort_by_key(|(h, side)| (h.start, h.end, *side));
    let mut out: Vec<Chunk> = Vec::new();
    for (h, theirs) in all {
        let chunk = match out.last_mut() {
            Some(c) if h.start <= c.end || !base[c.end..h.start].iter().any(|line| anchor(line)) => c,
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
    // Three texts that end with a new line have no empty line after it, as git counts lines.
    let ends = [base, mine, theirs].iter().all(|t| t.ends_with('\n'));
    let cut = |t: &str| t.len() - usize::from(ends);
    let (b, m, t) = (lines(&base[..cut(base)]), lines(&mine[..cut(mine)]), lines(&theirs[..cut(theirs)]));
    let (text, edits) = merge_with(&b, &m, &t, false)?;
    if merge_with(&b, &m, &t, true)?.0 != text {
        return None;
    }
    Some((if ends { text + "\n" } else { text }, edits))
}

/// The merge of the lines `b`, `m` and `t` with the diffs of one direction.
fn merge_with(b: &[&str], m: &[&str], t: &[&str], back: bool) -> Option<(String, Vec<Edit>)> {
    let counts = [count(b), count(m), count(t)];
    let anchor = |line: &str| line.trim().is_empty() || counts.iter().all(|n| n.get(line) == Some(&1));
    let (mut out, mut at, mut edits, mut shift) = (Vec::with_capacity(b.len()), 0, Vec::new(), 0isize);
    for c in chunks(hunks(b, m, back), hunks(b, t, back), b, anchor) {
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
