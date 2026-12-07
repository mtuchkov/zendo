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
    assert_eq!(merge3("- a\n- b\n- c\n- d\n", "- b\n- c\n- d\n", "- a\n- b\n- c\n- d x\n").as_deref(), Some("- b\n- c\n- d x\n"));
}

// WRITE-18 (S74-15, diff3): changes of lines next to each other, and new lines of both sides at
// one place, meet, as in `git merge-file`.
#[test]
fn changes_next_to_each_other_meet() {
    assert_eq!(merge3("a\nb\nc\n", "a\nB\nc\n", "a\nb\nC\n"), None);
    assert_eq!(merge3("a\n", "a\nmine\n", "a\ntheirs\n"), None);
    assert_eq!(merge3("- a\n- b\n- c\n", "- b\n- c\n", "- a\n- b x\n- c\n"), None);
    assert_eq!(merge3("# A\n\nfirst\n", "# A\n\nfirst MINE\n", "# A theirs\n\nfirst\n\nmore\n"), None);
    // Where the diffs from the start and from the end of the texts differ, git can align the
    // other way: these ask, as git does.
    assert_eq!(merge3("a\nb\ny\nd\n\n", "a\nb\nx\ny\n\n\n", "a\nb\ny\n\n"), None);
    assert_eq!(merge3("a\n\nb\nd\n", "\nb\nd\n", "\ny\n\nb\nd\n"), None);
}

/// The texts of a small random edit of `base`, from the seed `seed`.
fn edit(base: &[&str], seed: &mut u64) -> Vec<String> {
    let mut next = || {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (*seed >> 33) as usize
    };
    let pool = ["a", "b", "c", "", "x", "y"];
    let mut lines: Vec<String> = base.iter().map(|l| l.to_string()).collect();
    for _ in 0..1 + next() % 2 {
        let at = next() % (lines.len() + 1);
        let line = pool[next() % pool.len()].to_string();
        match next() % 3 {
            0 => lines.insert(at, line),
            1 if at < lines.len() => drop(lines.remove(at)),
            _ if at < lines.len() => lines[at] = line,
            _ => lines.push(line),
        }
    }
    lines
}

// WRITE-12, WRITE-18 (S74-15): over random small texts, wherever zendo merges, `git merge-file`
// merges to the same text; zendo may ask where git merges, never merge where git asks.
#[test]
fn a_merge_is_one_that_git_makes() {
    let dir = crate::runtime::test_folder::temp("zendo-merge3-git");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let text = |lines: &[String]| lines.iter().map(|l| format!("{l}\n")).collect::<String>();
    let mut seed = 7u64;
    let (mut merged, mut checked) = (0, 0);
    for _ in 0..1000 {
        let base_lines: Vec<String> = edit(&["a", "b", "c", "d"], &mut seed);
        let base_ref: Vec<&str> = base_lines.iter().map(String::as_str).collect();
        let (base, mine, theirs) = (text(&base_lines), text(&edit(&base_ref, &mut seed)), text(&edit(&base_ref, &mut seed)));
        let Some(ours) = merge3(&base, &mine, &theirs) else { continue };
        checked += 1;
        for (name, body) in [("base", &base), ("mine", &mine), ("theirs", &theirs)] {
            std::fs::write(dir.join(name), body).unwrap();
        }
        let git = std::process::Command::new("git").args(["merge-file", "-p", "mine", "base", "theirs"]).current_dir(&dir).output().unwrap();
        assert!(git.status.success(), "git asks where zendo merges: {base:?} {mine:?} {theirs:?} → {ours:?}");
        assert_eq!(String::from_utf8_lossy(&git.stdout), ours, "{base:?} {mine:?} {theirs:?}");
        merged += 1;
    }
    assert!(checked > 50, "enough merges: {checked}");
    let _ = (merged, std::fs::remove_dir_all(&dir));
}



// WRITE-18, WRITE-12 (S74-15): with two equal lines next to each other, a change of one copy and
// the delete of the other touch: they meet, as in `git merge-file`.
#[test]
fn equal_lines_next_to_each_other_lose_no_line() {
    assert_eq!(merge3("x\nTODO\nTODO\ny\n", "x\nTODO done\nTODO\ny\n", "x\nTODO\ny\n"), None);
    assert_eq!(merge3("a\n\n\n", "a\n\n", "a\n\n"), Some("a\n\n".into()), "both delete one empty line: one goes");
}


// UNDO-13 (S74-16): the changes that a merge gives for `mine` make the merge from `mine`, with
// and with no new line at the end of the texts.
#[test]
fn the_changes_for_mine_make_the_merge() {
    let (mine, theirs) = (edits('m'), edits('t'));
    let mut checked = 0;
    for trim in [false, true] {
        let cut = |t: &str| if trim { t.trim_end_matches('\n').to_string() } else { t.to_string() };
        for m in &mine {
            for t in &theirs {
                let (b, m, t) = (cut(BASE), cut(m), cut(t));
                let Some((merged, changes)) = merge3_edits(&b, &m, &t) else { continue };
                assert_eq!(crate::text::ot::Op::of_line_edits(&m, &changes).apply(&m).as_deref(), Some(merged.as_str()), "{m:?} {t:?}");
                checked += 1;
            }
        }
    }
    assert!(checked > 100, "{checked}");
}
