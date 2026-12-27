//! A three-way merge by lines, the diff3 of `git merge-file` (WRITE-12, WRITE-18, the draft ADR
//! 0034): the changes of two texts from one base, each a list of hunks of lines. Hunks of the two
//! sides that change a common line of the base, or that touch, form one chunk: the two sides of a
//! chunk meet unless they make the same text there (S74-15). Only hunks that stand apart merge,
//! each whole, so no line of either side breaks (S74-4, S74-5). The merge also gives the changes
//! that it puts into `mine`, so that the editor applies them with no second diff (S74-16).
use similar::{Algorithm, DiffOp, capture_diff_slices};
use std::ops::Range;

/// The lines of base `start..end` that a side puts `new` in the place of.
#[derive(Clone, Copy, PartialEq)]
struct Hunk<'a> {
    start: usize,
    end: usize,
    new: &'a [&'a str],
}

/// The lines of `text`, each with its new line; a last line can have none.
fn lines(text: &str) -> Vec<&str> {
    text.split_inclusive('\n').collect()
}

/// The hunks of the Myers diff of `similar` from `base` to `other`, bounded like the one of git and
/// not always a shortest diff on hard inputs (S74-36); next hunks are one.
fn hunks<'a>(base: &[&str], other: &'a [&'a str]) -> Vec<Hunk<'a>> {
    let mut out: Vec<(usize, usize, Range<usize>)> = Vec::new();
    for op in capture_diff_slices(Algorithm::Myers, base, other) {
        let (old, new) = (op.old_range(), op.new_range());
        match out.last_mut() {
            _ if matches!(op, DiffOp::Equal { .. }) => {}
            Some((_, end, was)) if *end == old.start && was.end == new.start => {
                (*end, was.end) = (old.end, new.end)
            }
            _ => out.push((old.start, old.end, new)),
        }
    }
    out.into_iter()
        .map(|(start, end, new)| Hunk {
            start,
            end,
            new: &other[new],
        })
        .collect()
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
/// hunks with no anchor between them, a line of the base that every shortest diff of each side
/// pairs with the same line (`apart` of the gap): there the diffs could have put the lines in other
/// places, as git can (S74-15, S74-24).
fn chunks<'a>(
    mine: Vec<Hunk<'a>>,
    theirs: Vec<Hunk<'a>>,
    apart: impl Fn(Range<usize>) -> bool,
) -> Vec<Chunk<'a>> {
    let mut all: Vec<(Hunk, bool)> = mine
        .into_iter()
        .map(|h| (h, false))
        .chain(theirs.into_iter().map(|h| (h, true)))
        .collect();
    all.sort_by_key(|(h, side)| (h.start, h.end, *side));
    let mut out: Vec<Chunk> = Vec::new();
    for (h, theirs) in all {
        let chunk = match out.last_mut() {
            Some(c) if h.start <= c.end || !apart(c.end..h.start) => c,
            _ => {
                out.push(Chunk {
                    start: h.start,
                    end: h.end,
                    mine: Vec::new(),
                    theirs: Vec::new(),
                });
                out.last_mut().expect("the chunk")
            }
        };
        chunk.end = chunk.end.max(h.end);
        if theirs {
            chunk.theirs.push(h)
        } else {
            chunk.mine.push(h)
        }
    }
    out
}

/// The lines of one side over the base lines `start..end`: the base with its hunks there.
fn side<'a>(base: &[&'a str], (start, end): (usize, usize), hunks: &[Hunk<'a>]) -> Vec<&'a str> {
    let (mut out, mut at) = (Vec::new(), start);
    for h in hunks {
        out.extend(
            base[at..h.start]
                .iter()
                .copied()
                .chain(h.new.iter().copied()),
        );
        at = h.end;
    }
    out.extend(base[at..end].iter().copied());
    out
}

/// A change that the merge puts into `mine`: its lines `start..end` become `lines`.
pub type Edit = (usize, usize, Vec<String>);

/// The texts of the editor `base`, `mine` and `theirs` merged, and the changes that go into
/// `mine`; none when two of them meet. The editor has no new line after its last line: each text
/// merges as a file that ends with one, as git gets it (S74-29).
pub fn merge3_edits(base: &str, mine: &str, theirs: &str) -> Option<(String, Vec<Edit>)> {
    let file = |text: &str| format!("{text}\n");
    let (base, mine, theirs) = (file(base), file(mine), file(theirs));
    let (text, edits) = merge_with(&lines(&base), &lines(&mine), &lines(&theirs))?;
    Some((text.strip_suffix('\n').unwrap_or(&text).to_string(), edits))
}

/// The merge of the lines `b`, `m` and `t`, each with its new line.
fn merge_with(b: &[&str], m: &[&str], t: &[&str]) -> Option<(String, Vec<Edit>)> {
    let (hm, ht) = (hunks(b, m), hunks(b, t));
    let (sm, st) = (pairs::Side::new(b, m, &hm), pairs::Side::new(b, t, &ht));
    // A side with no tables keeps no anchor, with no scan of the gaps: its hunks and those of the
    // other side form one chunk, which asks unless only one side changes or both make the same
    // text (S74-33, S74-35).
    let checks = sm.checks() && st.checks();
    let apart = |gap: Range<usize>| {
        checks
            && sm
                .kept(gap.clone())
                .into_iter()
                .zip(st.kept(gap))
                .any(|(m, t)| m && t)
    };
    let (mut out, mut at, mut edits, mut shift) =
        (Vec::with_capacity(b.len()), 0, Vec::new(), 0isize);
    for c in chunks(hm.clone(), ht.clone(), apart) {
        out.extend(b[at..c.start].iter().copied());
        let (ours, other) = (
            side(b, (c.start, c.end), &c.mine),
            side(b, (c.start, c.end), &c.theirs),
        );
        let take = match (c.mine.is_empty(), c.theirs.is_empty()) {
            (false, true) => ours.clone(),
            (true, false) => other,
            _ if ours == other => ours.clone(),
            _ => return None,
        };
        let from = c.start.checked_add_signed(shift).expect("a line of mine");
        if take != ours {
            edits.push((
                from,
                from + ours.len(),
                take.iter()
                    .map(|l| l.strip_suffix('\n').unwrap_or(l).to_string())
                    .collect(),
            ));
        }
        shift += ours.len() as isize - (c.end - c.start) as isize;
        out.extend(take);
        at = c.end;
    }
    out.extend(b[at..].iter().copied());
    Some((out.concat(), edits))
}

/// The files `base`, `mine` and `theirs` merged; none when two of their changes meet. Chunks
/// stand apart only at a pair that every shortest diff makes, so each shortest diff gives the same
/// merge: where a diff can put the lines of a side in other places, as git can, the merge asks
/// (S74-15, S74-24). Lines compare with their new lines, as git compares them: a last line with no
/// new line is another line than with one (S74-29).
pub fn merge3(base: &str, mine: &str, theirs: &str) -> Option<String> {
    merge_with(&lines(base), &lines(mine), &lines(theirs)).map(|(text, _)| text)
}

#[path = "merge3_pairs.rs"]
mod pairs;

/// The text of zendo `mine` and the text from outside `theirs`, as the editor has them, meet: no
/// merge by lines keeps both (WRITE-18).
pub fn meet(base: &str, mine: &str, theirs: &str) -> bool {
    merge3_edits(base, mine, theirs).is_none()
}

#[cfg(test)]
#[path = "merge3_tests.rs"]
mod tests;
