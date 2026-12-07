//! The three-way merge by lines, alone.
use super::*;

const BASE: &str = "l0\nl1\nl2\nl3\nl4\n";

/// The texts of one edit of `BASE` by the side `s`: each line replaced, deleted, changed at its end
/// and at its start, a new line before it, and a new line at the end.
fn edits(s: char) -> Vec<String> {
    let lines: Vec<String> = BASE.lines().map(|l| format!("{l}\n")).collect();
    let with = |k: usize, new: &[String]| [&lines[..k], new, &lines[k + 1..]].concat().concat();
    let mut out = Vec::new();
    for (k, line) in lines.iter().enumerate() {
        out.push(with(k, &[format!("{s}{k}\n")]));
        out.push(with(k, &[]));
        out.push(with(k, &[format!("l{k} {s}\n")]));
        out.push(with(k, &[format!("{s} l{k}\n")]));
        out.push(with(k, &[format!("{s}new\n"), line.clone()]));
    }
    out.push(format!("{BASE}{s}end\n"));
    out
}

// WRITE-12, WRITE-18 (S74-4, S74-5): over every pair of single edits, a merge keeps each line of
// both sides whole: each line of the merge is a line of the base or of a side, and each new line
// of each side is in it; equal sides and one side alone merge to that side.
#[test]
fn a_merge_keeps_each_line_of_both_sides() {
    let (mine, theirs) = (edits('m'), edits('t'));
    for m in &mine {
        assert_eq!(merge3(BASE, m, BASE).as_deref(), Some(m.as_str()));
        assert_eq!(merge3(BASE, BASE, m).as_deref(), Some(m.as_str()));
        assert_eq!(merge3(BASE, m, m).as_deref(), Some(m.as_str()));
        for t in &theirs {
            let Some(merged) = merge3(BASE, m, t) else { continue };
            let known = |line: &str| [BASE, m, t].iter().any(|text| text.lines().any(|l| l == line));
            assert!(merged.lines().all(known), "a broken line: {m:?} {t:?} → {merged:?}");
            let new = |side: &str| side.lines().filter(|l| !BASE.lines().any(|b| b == *l)).map(str::to_string).collect::<Vec<_>>();
            assert!(new(m).iter().chain(&new(t)).all(|l| merged.lines().any(|x| x == l)), "a new line lost: {m:?} {t:?} → {merged:?}");
        }
    }
}

// WRITE-18: two changes of one line meet; so do a change at the start of a line and a new line
// right above it (S74-4).
#[test]
fn changes_of_one_line_meet() {
    assert_eq!(merge3(BASE, "l0\nl1 mine\nl2\nl3\nl4\n", "l0\nl1 theirs\nl2\nl3\nl4\n"), None);
    assert_eq!(merge3("# A\n\nfirst\n", "# A\n\nthe first\n", "# A\n\nnew\nfirst\n"), None);
    assert_eq!(merge3(BASE, "l0\nl2\nl3\nl4\n", "l0\nl1 theirs\nl2\nl3\nl4\n"), None, "a deleted line that changed");
}

// WRITE-12 (S74-5): changes of other lines merge, also a change between two changes of the other
// side, and a deleted line of a list beside a change of the next line.
#[test]
fn changes_of_other_lines_merge() {
    let base: String = (0..50).map(|i| format!("line {i}\n")).collect();
    let mine = base.replace("line 25\n", "line 25 mine\n");
    let theirs = base.replace("line 2\n", "line 2 theirs\n").replace("line 48\n", "line 48 theirs\n");
    let merged = merge3(&base, &mine, &theirs).expect("no meet");
    assert!(merged.contains("line 25 mine\n") && merged.contains("line 2 theirs\n") && merged.contains("line 48 theirs\n"));
    assert_eq!(merge3("- a\n- b\n- c\n", "- b\n- c\n", "- a\n- b x\n- c\n").as_deref(), Some("- b x\n- c\n"));
    assert_eq!(merge3("a\n", "a\nmine\n", "a\ntheirs\n").as_deref(), Some("a\nmine\ntheirs\n"), "new lines at one place: both stay");
}

/// The number of the lines of `text` that are `line`.
fn count(text: &str, line: &str) -> usize {
    text.split('\n').filter(|l| *l == line).count()
}

// WRITE-18, WRITE-12 (S74-15): with two equal lines next to each other the two sides can change
// different copies; a merge that then loses a line that both sides kept is a meet.
#[test]
fn equal_lines_next_to_each_other_lose_no_line() {
    assert_eq!(merge3("x\nTODO\nTODO\ny\n", "x\nTODO done\nTODO\ny\n", "x\nTODO\ny\n"), None);
    assert_eq!(merge3("a\n\n\n", "a\n\n", "a\n\n"), Some("a\n\n".into()), "both delete one empty line: one goes");
}

// WRITE-18 (S74-15): over every pair of single edits of a base with repeated lines, a merge keeps
// each line as often as the side that keeps it more often than the other, at least as often as
// both sides keep it.
#[test]
fn a_merge_keeps_each_line_that_both_sides_keep() {
    for base in ["x\nT\nT\ny\n", "T\nT\nT\n", "a\n\n\nb\n", "T\nx\nT\n"] {
        let lines: Vec<String> = base.lines().map(|l| format!("{l}\n")).collect();
        let edits = |s: char| -> Vec<String> {
            let with = |k: usize, new: &[String]| [&lines[..k], new, &lines[k + 1..]].concat().concat();
            (0..lines.len()).flat_map(|k| [with(k, &[format!("{s}{k}\n")]), with(k, &[]), with(k, &[format!("{} {s}\n", lines[k].trim_end())]), with(k, &[format!("{s}\n"), lines[k].clone()])]).collect()
        };
        for m in edits('m') {
            for t in edits('t') {
                let Some(merged) = merge3(base, &m, &t) else { continue };
                for line in base.split('\n').chain(m.split('\n')).chain(t.split('\n')) {
                    assert!(count(&merged, line) >= count(&m, line).min(count(&t, line)), "{line:?} lost: {base:?} {m:?} {t:?} → {merged:?}");
                }
            }
        }
    }
}
