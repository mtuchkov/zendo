//! A three-way merge by lines (WRITE-12, WRITE-18, the draft ADR 0032): the changes of two texts
//! from one base, each a list of hunks of lines. Two hunks meet when they change a common line of
//! the base, or when one puts new lines right above a line that the other changes (S74-4); new
//! lines of both sides at one place both stay, the lines of `mine` first. Hunks that do not meet go
//! into the base whole, so no line of either side breaks (S74-5). A merge that keeps fewer copies
//! of a line than both sides keep took equal lines next to each other for each other: it meets
//! (S74-15).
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

/// The hunks of the change from `base` to `other`; next hunks are one.
fn hunks<'a>(base: &[&str], other: &'a [&'a str]) -> Vec<Hunk<'a>> {
    let mut out: Vec<(usize, usize, std::ops::Range<usize>)> = Vec::new();
    for op in capture_diff_slices(Algorithm::Myers, base, other) {
        let (old, new) = (op.old_range(), op.new_range());
        match out.last_mut() {
            _ if matches!(op, DiffOp::Equal { .. }) => {}
            Some((_, end, was)) if *end == old.start && was.end == new.start => (*end, was.end) = (old.end, new.end),
            _ => out.push((old.start, old.end, new)),
        }
    }
    out.into_iter().map(|(start, end, new)| Hunk { start, end, new: &other[new] }).collect()
}

/// Two hunks of the two sides change a common line, or one puts new lines right above a line
/// that the other changes. The same change on both sides does not meet.
fn meets(a: &Hunk, b: &Hunk) -> bool {
    let inside = |at: usize, h: &Hunk| h.start <= at && at < h.end;
    match (a.start == a.end, b.start == b.end) {
        _ if a == b => false,
        (true, true) => false,
        (true, false) => inside(a.start, b),
        (false, true) => inside(b.start, a),
        (false, false) => a.start < b.end && b.start < a.end,
    }
}

/// Each line keeps at least as many copies as the side that keeps fewer of it has: else the two
/// diffs took equal lines for each other, and the merge would lose a line (S74-15).
fn keeps_lines(merged: &[&str], mine: &[&str], theirs: &[&str]) -> bool {
    let (got, m, t) = (count(merged), count(mine), count(theirs));
    m.iter().all(|(line, n)| got.get(line).copied().unwrap_or(0) >= (*n).min(t.get(line).copied().unwrap_or(0)))
}

/// The number of each line of `lines`.
fn count<'a>(lines: &[&'a str]) -> std::collections::HashMap<&'a str, usize> {
    let mut n = std::collections::HashMap::new();
    lines.iter().for_each(|l| *n.entry(*l).or_default() += 1);
    n
}

/// `base` with the changes to `mine` and to `theirs`; none when two of them meet.
pub fn merge3(base: &str, mine: &str, theirs: &str) -> Option<String> {
    let (b, m, t) = (lines(base), lines(mine), lines(theirs));
    let (ours, other) = (hunks(&b, &m), hunks(&b, &t));
    if ours.iter().any(|x| other.iter().any(|y| meets(x, y))) {
        return None;
    }
    let theirs_only = other.iter().filter(|y| !ours.contains(y));
    let mut all: Vec<(usize, usize, u8, &[&str])> = ours.iter().map(|h| (h.start, h.end, 0, h.new)).chain(theirs_only.map(|h| (h.start, h.end, 1, h.new))).collect();
    all.sort_by_key(|&(start, end, side, _)| (start, end, side));
    let (mut out, mut at) = (Vec::with_capacity(b.len()), 0);
    for (start, end, _, new) in all {
        out.extend(b[at..start].iter().copied().chain(new.iter().copied()));
        at = end;
    }
    out.extend(b[at..].iter().copied());
    keeps_lines(&out, &m, &t).then(|| out.join("\n"))
}

#[cfg(test)]
#[path = "merge3_tests.rs"]
mod tests;
