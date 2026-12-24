//! The three-way merge by lines, alone.
use super::{meet, merge3, merge3_edits};
use crate::text::ot;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use std::{fs, process, thread};
use zendo_test_support::test_folder;
use zendo_test_support::testing;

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
            let Some(merged) = merge3(BASE, m, t) else {
                continue;
            };
            let known = |line: &str| {
                [BASE, m, t]
                    .iter()
                    .any(|text| text.lines().any(|l| l == line))
            };
            assert!(
                merged.lines().all(known),
                "a broken line: {m:?} {t:?} → {merged:?}"
            );
            let new = |side: &str| {
                side.lines()
                    .filter(|l| !BASE.lines().any(|b| b == *l))
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            };
            assert!(
                new(m)
                    .iter()
                    .chain(&new(t))
                    .all(|l| merged.lines().any(|x| x == l)),
                "a new line lost: {m:?} {t:?} → {merged:?}"
            );
        }
    }
}

// WRITE-18: two changes of one line meet; so do a change at the start of a line and a new line
// right above it (S74-4).
#[test]
fn changes_of_one_line_meet() {
    assert_eq!(
        merge3(
            BASE,
            "l0\nl1 mine\nl2\nl3\nl4\n",
            "l0\nl1 theirs\nl2\nl3\nl4\n"
        ),
        None
    );
    assert_eq!(
        merge3(
            "# A\n\nfirst\n",
            "# A\n\nthe first\n",
            "# A\n\nnew\nfirst\n"
        ),
        None
    );
    assert_eq!(
        merge3(BASE, "l0\nl2\nl3\nl4\n", "l0\nl1 theirs\nl2\nl3\nl4\n"),
        None,
        "a deleted line that changed"
    );
}

// WRITE-12 (S74-5): changes of other lines merge, also a change between two changes of the other
// side, and a deleted line of a list beside a change of the next line.
#[test]
fn changes_of_other_lines_merge() {
    let base: String = (0..50).map(|i| format!("line {i}\n")).collect();
    let mine = base.replace("line 25\n", "line 25 mine\n");
    let theirs = base
        .replace("line 2\n", "line 2 theirs\n")
        .replace("line 48\n", "line 48 theirs\n");
    let merged = merge3(&base, &mine, &theirs).expect("no meet");
    assert!(
        merged.contains("line 25 mine\n")
            && merged.contains("line 2 theirs\n")
            && merged.contains("line 48 theirs\n")
    );
    assert_eq!(
        merge3(
            "- a\n- b\n- c\n- d\n",
            "- b\n- c\n- d\n",
            "- a\n- b\n- c\n- d x\n"
        )
        .as_deref(),
        Some("- b\n- c\n- d x\n")
    );
}

// WRITE-18 (S74-15, diff3): changes of lines next to each other, and new lines of both sides at
// one place, meet, as in `git merge-file`.
#[test]
fn changes_next_to_each_other_meet() {
    assert_eq!(merge3("a\nb\nc\n", "a\nB\nc\n", "a\nb\nC\n"), None);
    assert_eq!(merge3("a\n", "a\nmine\n", "a\ntheirs\n"), None);
    assert_eq!(
        merge3("- a\n- b\n- c\n", "- b\n- c\n", "- a\n- b x\n- c\n"),
        None
    );
    assert_eq!(
        merge3(
            "# A\n\nfirst\n",
            "# A\n\nfirst MINE\n",
            "# A theirs\n\nfirst\n\nmore\n"
        ),
        None
    );
    // Where the diffs from the start and from the end of the texts differ, git can align the
    // other way: these ask, as git does.
    assert_eq!(
        merge3("a\nb\ny\nd\n\n", "a\nb\nx\ny\n\n\n", "a\nb\ny\n\n"),
        None
    );
    assert_eq!(merge3("a\n\nb\nd\n", "\nb\nd\n", "\ny\n\nb\nd\n"), None);
}

/// The merge of the files, or of the texts of the editor.
fn merge_of(base: &str, mine: &str, theirs: &str, editor: bool) -> Option<String> {
    if editor {
        merge3_edits(base, mine, theirs).map(|(text, _)| text)
    } else {
        merge3(base, mine, theirs)
    }
}

/// The merge of `git merge-file` of `mine` and `theirs` from `base`, in `dir`, with no config of
/// the user; none when git asks.
fn git(dir: &Path, base: &str, mine: &str, theirs: &str) -> Option<String> {
    for (name, body) in [("base", base), ("mine", mine), ("theirs", theirs)] {
        fs::write(dir.join(name), body).unwrap();
    }
    let mut git = process::Command::new("git");
    let out = git
        .args(["merge-file", "-p", "mine", "base", "theirs"])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("HOME", dir)
        .current_dir(dir)
        .output()
        .unwrap();
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Random triples of small texts from `seed`: a base of up to 8 lines of a few repeated lines,
/// blank lines among them, and 1 to 3 edits on each side; each in the form of a file (each line
/// ends with a new line) or in the form of the editor and of `meet` (no new line at the end).
fn triples(seed: u64, n: usize) -> Vec<(String, String, String, bool)> {
    let mut seed = seed;
    let mut next = move || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize
    };
    let pool = ["a", "b", "c", "", "x", "- item", "# A", "TODO"];
    let mut out = Vec::new();
    for _ in 0..n {
        let base: Vec<String> = (0..next() % 9)
            .map(|_| pool[next() % pool.len()].to_string())
            .collect();
        let mut side = |base: &Vec<String>| {
            let mut lines = base.clone();
            for _ in 0..1 + next() % 3 {
                let (at, line) = (
                    next() % (lines.len() + 1),
                    pool[next() % pool.len()].to_string(),
                );
                match next() % 3 {
                    0 => lines.insert(at, line),
                    1 if at < lines.len() => drop(lines.remove(at)),
                    _ if at < lines.len() => lines[at] = line,
                    _ => lines.push(line),
                }
            }
            lines
        };
        let (mine, theirs) = (side(&base), side(&base));
        let file = |lines: &Vec<String>| lines.iter().map(|l| format!("{l}\n")).collect::<String>();
        out.push(match next() % 2 {
            0 => (file(&base), file(&mine), file(&theirs), false),
            _ => (base.join("\n"), mine.join("\n"), theirs.join("\n"), true),
        });
    }
    out
}

// WRITE-12, WRITE-18 (S74-15, S74-24): over random small texts with runs of blank lines and
// repeated lines, of three seeds, in the form of a file and of the editor: wherever zendo merges,
// `git merge-file` (with no config of the user) merges to the same text, blank lines too; zendo
// may ask where git merges, never merge where git asks.
#[test]
fn a_merge_is_one_that_git_makes() {
    let all: Vec<_> = [7, 12345, 31337]
        .into_iter()
        .flat_map(|seed| triples(seed, 3000))
        .collect();
    let wrong = Mutex::new(Vec::new());
    let merged = AtomicUsize::new(0);
    thread::scope(|scope| {
        for (k, part) in all.chunks(all.len() / 8 + 1).enumerate() {
            let (wrong, merged) = (&wrong, &merged);
            scope.spawn(move || {
                let dir = test_folder::temp(&format!("zendo-merge3-git-{k}"));
                let _ = fs::remove_dir_all(&dir);
                fs::create_dir_all(&dir).unwrap();
                for (base, mine, theirs, editor) in part {
                    let Some(ours) = merge_of(base, mine, theirs, *editor) else {
                        continue;
                    };
                    merged.fetch_add(1, Ordering::Relaxed);
                    // git gets the texts of the editor as files, with a new line at the end.
                    let file = |text: &str| {
                        if *editor {
                            format!("{text}\n")
                        } else {
                            text.to_string()
                        }
                    };
                    let theirs_git = git(&dir, &file(base), &file(mine), &file(theirs));
                    if theirs_git.as_deref() != Some(file(&ours).as_str()) {
                        wrong.lock().unwrap().push(format!(
                            "{base:?} {mine:?} {theirs:?}: zendo {ours:?}, git {theirs_git:?}"
                        ));
                    }
                }
                let _ = fs::remove_dir_all(&dir);
            });
        }
    });
    let (wrong, merged) = (wrong.into_inner().unwrap(), merged.into_inner());
    assert!(
        wrong.is_empty(),
        "{} of {merged} merges differ from git:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert!(merged > 1500, "enough merges: {merged}");
}

// WRITE-18 (S74-24): git slides a change over a run of blank lines, two diffs can keep either of
// two lines that a side moved, and a repeated line can have another partner: zendo asks there, as
// git does. A blank line alone between two paragraphs keeps them apart, as for git.
#[test]
fn a_change_that_a_diff_can_put_elsewhere_asks() {
    let asks = [
        (
            "second\n- item\nfirst\n\n\n",
            "second\n- item\nsecond x\nfirst\n\n",
            "second\n- item\nfirst\n\n\n- item\n",
        ),
        ("\na\n\n\n", "\n\n\n", "\n\n\n\n"),
        ("b\n\nb\n\n", "b\n\n\n", "b\n\n\n\n"),
        ("TODO\nc\n", "TODO\n\n", "c\nTODO\n\n"),
        ("a\nTODO\n", "TODO\na\n# A\n", "a\n# A\n"),
        (
            "x\nc\nTODO\nb\ny\n",
            "c\nx\nTODO\n# A\nb\ny\n",
            "x\nTODO\nb\nc\ny\n",
        ),
        ("TODO\nb", "b\nTODO\n- item", "TODO\n- item"),
        ("- item\ny\n", "y\n- item\nc\n", "y\n- item\ny\n"),
        (
            "- item\nTODO\n\nTODO\n\n",
            "- item\nTODO\n\nTODO\nx\n",
            "- item\n# A\n\nTODO\n# A\nTODO\n\n",
        ),
        (
            "- item\n# A\n- item\nb\n- item\na\n",
            "- item\n# A\n- item\nb\n- item\n# A\na\nTODO\n",
            "- item\n# A\nb\n- item\n# A\n- item\na\n",
        ),
    ];
    // A text with no new line at its end is a text of the editor, as the probes give it to git.
    for (base, mine, theirs) in asks {
        assert_eq!(
            merge_of(base, mine, theirs, !base.ends_with('\n')),
            None,
            "{base:?} {mine:?} {theirs:?}"
        );
    }
    let base = "# A\n\nfirst\n\nlast\n";
    assert_eq!(
        merge3(
            base,
            "# A\n\nfirst\n\nlast mine\n",
            "# A\n\nfirst theirs\n\nlast\n"
        )
        .as_deref(),
        Some("# A\n\nfirst theirs\n\nlast mine\n")
    );
    // Each side deletes one of three blank lines: git keeps two, and so does zendo.
    let (base, mine, theirs) = (
        "text\n\nTODO\n- item\nTODO\n\n\n\nsecond\n",
        "text\n\n- item\nTODO\n\n\nsecond\n",
        "text\n\nTODO\n- item\nTODO\n\n\nsecond\nmore\n",
    );
    assert_eq!(
        merge3(base, mine, theirs).as_deref(),
        Some("text\n\n- item\nTODO\n\n\nsecond\nmore\n")
    );
}

// WRITE-12 (S74-28): texts that end with a new line merge as git merges them, here and where
// only one side ends with one.
#[test]
fn a_last_new_line_merges_as_git_merges_it() {
    assert_eq!(
        merge3("b\n\n# A\nc\n", "b\n\nc\nc\n", "b\na\n\n# A\nc\n").as_deref(),
        Some("b\na\n\nc\nc\n")
    );
    assert_eq!(
        merge3("c\n\n", "c\n\n- item\n", "\n").as_deref(),
        Some("\n- item\n")
    );
}

// WRITE-18, WRITE-12 (S74-15): with two equal lines next to each other, a change of one copy and
// the delete of the other touch: they meet, as in `git merge-file`.
#[test]
fn equal_lines_next_to_each_other_lose_no_line() {
    assert_eq!(
        merge3(
            "x\nTODO\nTODO\ny\n",
            "x\nTODO done\nTODO\ny\n",
            "x\nTODO\ny\n"
        ),
        None
    );
    assert_eq!(
        merge3("a\n\n\n", "a\n\n", "a\n\n"),
        Some("a\n\n".into()),
        "both delete one empty line: one goes"
    );
}

// UNDO-13 (S74-16): the changes that a merge gives for `mine` make the merge from `mine`, with
// and with no new line at the end of the texts.
#[test]
fn the_changes_for_mine_make_the_merge() {
    let (mine, theirs) = (edits('m'), edits('t'));
    let mut checked = 0;
    for trim in [false, true] {
        let cut = |t: &str| {
            if trim {
                t.trim_end_matches('\n').to_string()
            } else {
                t.to_string()
            }
        };
        for m in &mine {
            for t in &theirs {
                let (b, m, t) = (cut(BASE), cut(m), cut(t));
                let Some((merged, changes)) = merge3_edits(&b, &m, &t) else {
                    continue;
                };
                assert_eq!(
                    ot::Op::of_line_edits(&m, &changes).apply(&m).as_deref(),
                    Some(merged.as_str()),
                    "{m:?} {t:?}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 100, "{checked}");
}

/// Every case of two edits a side on the bases of up to five lines of `a` and blank lines where the
/// merge before S74-24 (again) merged where `git merge-file` asks, or gave another text: the base,
/// the two sides, the form of the editor, and the text of git (none: git asks).
const TWO_EDITS: &[(&str, &str, &str, bool, Option<&str>)] = &[
    ("\n\na\n\na", "\n\na\n\n", "\na\n\na\n\n", true, None),
    ("\n\na\n\na", "\na\n\na\n\n", "\n\na\n\n", true, None),
    ("\n\na\n\na", "\na\n\na\n\n", "\na\n\na\n\na", true, None),
    ("\n\na\n\na", "\na\n\na\n\na", "\na\n\na\n\n", true, None),
    ("\n\na\n\na\n", "\n\na\n\n\n", "\na\n\na\n\n\n", false, None),
    ("\n\na\n\na\n", "\na\n\na\n\n\n", "\n\na\n\n\n", false, None),
    (
        "\n\na\n\na\n",
        "\na\n\na\n\n\n",
        "\na\n\na\n\na\n",
        false,
        None,
    ),
    (
        "\n\na\n\na\n",
        "\na\n\na\n\na\n",
        "\na\n\na\n\n\n",
        false,
        None,
    ),
    ("\na\n\na", "\na\n\n", "a\n\na\n\n", true, None),
    ("\na\n\na", "a\n\na\n\n", "\na\n\n", true, None),
    ("\na\n\na", "a\n\na\n\n", "a\n\na\n\na", true, None),
    ("\na\n\na", "a\n\na\n\na", "a\n\na\n\n", true, None),
    ("\na\n\na\n", "\n\na\n\na\n", "\n\na\n\na\na", true, None),
    ("\na\n\na\n", "\n\na\n\na\na", "\n\na\n\na\n", true, None),
    ("\na\n\na\n", "\n\na\n\na\na", "\na\n\na\na", true, None),
    ("\na\n\na\n", "\na\n\n\n", "a\n\na\n\n\n", false, None),
    (
        "\na\n\na\n",
        "\na\n\n\n",
        "a\n\na\n\n\n",
        true,
        Some("a\n\n\n\n\n"),
    ),
    ("\na\n\na\n", "\na\n\na\na", "\n\na\n\na\na", true, None),
    ("\na\n\na\n", "\na\n\na\na", "a\n\na\n\na\na", true, None),
    ("\na\n\na\n", "a\n\na\n\n\n", "\na\n\n\n", false, None),
    (
        "\na\n\na\n",
        "a\n\na\n\n\n",
        "\na\n\n\n",
        true,
        Some("a\n\n\n\n\n"),
    ),
    ("\na\n\na\n", "a\n\na\n\n\n", "a\n\na\n\na\n", false, None),
    ("\na\n\na\n", "a\n\na\n\n\n", "a\n\na\n\na\n", true, None),
    ("\na\n\na\n", "a\n\na\n\na\n", "a\n\na\n\n\n", false, None),
    ("\na\n\na\n", "a\n\na\n\na\n", "a\n\na\n\n\n", true, None),
    ("\na\n\na\n", "a\n\na\n\na\n", "a\n\na\n\na\na", true, None),
    ("\na\n\na\n", "a\n\na\n\na\na", "\na\n\na\na", true, None),
    ("\na\n\na\n", "a\n\na\n\na\na", "a\n\na\n\na\n", true, None),
    (
        "\na\n\na\n\n",
        "\n\na\n\na\n\n",
        "\n\na\n\na\na\n",
        false,
        None,
    ),
    (
        "\na\n\na\n\n",
        "\n\na\n\na\na\n",
        "\n\na\n\na\n\n",
        false,
        None,
    ),
    (
        "\na\n\na\n\n",
        "\n\na\n\na\na\n",
        "\na\n\na\na\n",
        false,
        None,
    ),
    (
        "\na\n\na\n\n",
        "\na\n\n\n\n",
        "a\n\na\n\n\n\n",
        false,
        Some("a\n\n\n\n\n\n"),
    ),
    (
        "\na\n\na\n\n",
        "\na\n\na\na\n",
        "\n\na\n\na\na\n",
        false,
        None,
    ),
    (
        "\na\n\na\n\n",
        "\na\n\na\na\n",
        "a\n\na\n\na\na\n",
        false,
        None,
    ),
    (
        "\na\n\na\n\n",
        "a\n\na\n\n\n\n",
        "\na\n\n\n\n",
        false,
        Some("a\n\n\n\n\n\n"),
    ),
    (
        "\na\n\na\n\n",
        "a\n\na\n\n\n\n",
        "a\n\na\n\na\n\n",
        false,
        None,
    ),
    (
        "\na\n\na\n\n",
        "a\n\na\n\na\n\n",
        "a\n\na\n\n\n\n",
        false,
        None,
    ),
    (
        "\na\n\na\n\n",
        "a\n\na\n\na\n\n",
        "a\n\na\n\na\na\n",
        false,
        None,
    ),
    (
        "\na\n\na\n\n",
        "a\n\na\n\na\na\n",
        "\na\n\na\na\n",
        false,
        None,
    ),
    (
        "\na\n\na\n\n",
        "a\n\na\n\na\na\n",
        "a\n\na\n\na\n\n",
        false,
        None,
    ),
    ("\na\n\na\na", "\na\n\n\na", "a\n\na\n\n\na", true, None),
    ("\na\n\na\na", "\na\n\na\n", "a\n\na\n\na\n", true, None),
    ("\na\n\na\na", "a\n\na\n\n\na", "\na\n\n\na", true, None),
    ("\na\n\na\na", "a\n\na\n\n\na", "a\n\na\n\na\na", true, None),
    ("\na\n\na\na", "a\n\na\n\na\n", "\na\n\na\n", true, None),
    ("\na\n\na\na", "a\n\na\n\na\n", "a\n\na\n\na\na", true, None),
    ("\na\n\na\na", "a\n\na\n\na\na", "a\n\na\n\n\na", true, None),
    ("\na\n\na\na", "a\n\na\n\na\na", "a\n\na\n\na\n", true, None),
    (
        "\na\n\na\na\n",
        "\na\n\n\na\n",
        "a\n\na\n\n\na\n",
        false,
        None,
    ),
    (
        "\na\n\na\na\n",
        "\na\n\na\n\n",
        "a\n\na\n\na\n\n",
        false,
        None,
    ),
    (
        "\na\n\na\na\n",
        "a\n\na\n\n\na\n",
        "\na\n\n\na\n",
        false,
        None,
    ),
    (
        "\na\n\na\na\n",
        "a\n\na\n\n\na\n",
        "a\n\na\n\na\na\n",
        false,
        None,
    ),
    (
        "\na\n\na\na\n",
        "a\n\na\n\na\n\n",
        "\na\n\na\n\n",
        false,
        None,
    ),
    (
        "\na\n\na\na\n",
        "a\n\na\n\na\n\n",
        "a\n\na\n\na\na\n",
        false,
        None,
    ),
    (
        "\na\n\na\na\n",
        "a\n\na\n\na\na\n",
        "a\n\na\n\n\na\n",
        false,
        None,
    ),
    (
        "\na\n\na\na\n",
        "a\n\na\n\na\na\n",
        "a\n\na\n\na\n\n",
        false,
        None,
    ),
    ("a\n\na\n", "\na\n\na\n", "\na\n\na\na", true, None),
    ("a\n\na\n", "\na\n\na\na", "\na\n\na\n", true, None),
    ("a\n\na\n", "\na\n\na\na", "a\n\na\na", true, None),
    ("a\n\na\n", "a\n\na\na", "\na\n\na\na", true, None),
    ("a\n\na\n\n", "\na\n\na\n\n", "\na\n\na\n\na", true, None),
    ("a\n\na\n\n", "\na\n\na\n\n", "\na\n\na\na\n", false, None),
    ("a\n\na\n\n", "\na\n\na\n\n", "\na\n\na\na\n", true, None),
    ("a\n\na\n\n", "\na\n\na\n\na", "\na\n\na\n\n", true, None),
    ("a\n\na\n\n", "\na\n\na\n\na", "a\n\na\n\na", true, None),
    ("a\n\na\n\n", "\na\n\na\na\n", "\na\n\na\n\n", false, None),
    ("a\n\na\n\n", "\na\n\na\na\n", "\na\n\na\n\n", true, None),
    ("a\n\na\n\n", "\na\n\na\na\n", "a\n\na\na\n", false, None),
    ("a\n\na\n\n", "\na\n\na\na\n", "a\n\na\na\n", true, None),
    ("a\n\na\n\n", "a\n\na\n\na", "\na\n\na\n\na", true, None),
    ("a\n\na\n\n", "a\n\na\na\n", "\na\n\na\na\n", false, None),
    ("a\n\na\n\n", "a\n\na\na\n", "\na\n\na\na\n", true, None),
    (
        "a\n\na\n\n\n",
        "\na\n\na\n\n\n",
        "\na\n\na\n\na\n",
        false,
        None,
    ),
    (
        "a\n\na\n\n\n",
        "\na\n\na\n\n\n",
        "\na\n\na\na\n\n",
        false,
        None,
    ),
    (
        "a\n\na\n\n\n",
        "\na\n\na\n\na\n",
        "\na\n\na\n\n\n",
        false,
        None,
    ),
    (
        "a\n\na\n\n\n",
        "\na\n\na\n\na\n",
        "a\n\na\n\na\n",
        false,
        None,
    ),
    (
        "a\n\na\n\n\n",
        "\na\n\na\na\n\n",
        "\na\n\na\n\n\n",
        false,
        None,
    ),
    (
        "a\n\na\n\n\n",
        "\na\n\na\na\n\n",
        "a\n\na\na\n\n",
        false,
        None,
    ),
    (
        "a\n\na\n\n\n",
        "a\n\na\n\na\n",
        "\na\n\na\n\na\n",
        false,
        None,
    ),
    (
        "a\n\na\n\n\n",
        "a\n\na\na\n\n",
        "\na\n\na\na\n\n",
        false,
        None,
    ),
    ("a\n\na\n\na", "\na\n\na\n\n", "\na\n\na\n\na", true, None),
    ("a\n\na\n\na", "\na\n\na\n\n", "a\n\na\n\n", true, None),
    ("a\n\na\n\na", "\na\n\na\n\na", "\na\n\na\n\n", true, None),
    ("a\n\na\n\na", "\na\n\na\n\na", "\na\n\na\na\na", true, None),
    ("a\n\na\n\na", "\na\n\na\na\na", "\na\n\na\n\na", true, None),
    (
        "a\n\na\n\na",
        "\na\n\na\na\na",
        "a\n\na\na\na",
        true,
        Some("\na\na\na\na\na"),
    ),
    ("a\n\na\n\na", "a\n\na\n\n", "\na\n\na\n\n", true, None),
    ("a\n\na\n\na", "a\n\na\n\n", "a\na\n\na\n\n", true, None),
    (
        "a\n\na\n\na",
        "a\n\na\na\na",
        "\na\n\na\na\na",
        true,
        Some("\na\na\na\na\na"),
    ),
    ("a\n\na\n\na", "a\na\n\na\n\n", "a\n\na\n\n", true, None),
    ("a\n\na\n\na", "a\na\n\na\n\n", "a\na\n\na\n\na", true, None),
    ("a\n\na\n\na", "a\na\n\na\n\na", "a\na\n\na\n\n", true, None),
    (
        "a\n\na\n\na\n",
        "\na\n\na\n\n\n",
        "\na\n\na\n\na\n",
        false,
        None,
    ),
    (
        "a\n\na\n\na\n",
        "\na\n\na\n\n\n",
        "a\n\na\n\n\n",
        false,
        None,
    ),
    (
        "a\n\na\n\na\n",
        "\na\n\na\n\na\n",
        "\na\n\na\n\n\n",
        false,
        None,
    ),
    (
        "a\n\na\n\na\n",
        "\na\n\na\n\na\n",
        "\na\n\na\na\na\n",
        false,
        None,
    ),
    (
        "a\n\na\n\na\n",
        "\na\n\na\na\na\n",
        "\na\n\na\n\na\n",
        false,
        None,
    ),
    (
        "a\n\na\n\na\n",
        "\na\n\na\na\na\n",
        "a\n\na\na\na\n",
        false,
        Some("\na\na\na\na\na\n"),
    ),
    (
        "a\n\na\n\na\n",
        "a\n\na\n\n\n",
        "\na\n\na\n\n\n",
        false,
        None,
    ),
    (
        "a\n\na\n\na\n",
        "a\n\na\n\n\n",
        "a\na\n\na\n\n\n",
        false,
        None,
    ),
    (
        "a\n\na\n\na\n",
        "a\n\na\na\na\n",
        "\na\n\na\na\na\n",
        false,
        Some("\na\na\na\na\na\n"),
    ),
    (
        "a\n\na\n\na\n",
        "a\na\n\na\n\n\n",
        "a\n\na\n\n\n",
        false,
        None,
    ),
    (
        "a\n\na\n\na\n",
        "a\na\n\na\n\n\n",
        "a\na\n\na\n\na\n",
        false,
        None,
    ),
    (
        "a\n\na\n\na\n",
        "a\na\n\na\n\na\n",
        "a\na\n\na\n\n\n",
        false,
        None,
    ),
    ("a\na\n\na\n", "a\n\na\n\na\n", "a\n\na\n\na\na", true, None),
    ("a\na\n\na\n", "a\n\na\n\na\na", "a\n\na\n\na\n", true, None),
    ("a\na\n\na\n", "a\n\na\n\na\na", "a\na\n\na\na", true, None),
    ("a\na\n\na\n", "a\na\n\na\na", "a\n\na\n\na\na", true, None),
    (
        "a\na\n\na\n\n",
        "a\n\na\n\na\n\n",
        "a\n\na\n\na\na\n",
        false,
        None,
    ),
    (
        "a\na\n\na\n\n",
        "a\n\na\n\na\na\n",
        "a\n\na\n\na\n\n",
        false,
        None,
    ),
    (
        "a\na\n\na\n\n",
        "a\n\na\n\na\na\n",
        "a\na\n\na\na\n",
        false,
        None,
    ),
    (
        "a\na\n\na\n\n",
        "a\na\n\na\na\n",
        "a\n\na\n\na\na\n",
        false,
        None,
    ),
];

// WRITE-12, WRITE-18 (S74-24, S74-31): where git asks, zendo asks; where git merges, zendo asks or
// gives the text of git. The cases need the check that every shortest diff makes the pair of an
// anchor, not only keeps each of its two lines.
#[test]
fn the_cases_of_two_edits_merge_as_git_or_ask() {
    assert_eq!(TWO_EDITS.len(), 112);
    for (base, mine, theirs, editor, git) in TWO_EDITS {
        let ours = merge_of(base, mine, theirs, *editor);
        assert!(
            ours.is_none() || ours.as_deref() == *git,
            "{base:?} {mine:?} {theirs:?}: zendo {ours:?}, git {git:?}"
        );
    }
    assert_eq!(
        merge3("a\n\na\n\na\n", "\na\n\na\na\na\n", "a\n\na\na\na\n"),
        None
    );
    assert_eq!(
        merge_of("a\n\na\n\na", "\na\n\na\na\na", "\na\n\na\n\na", true),
        None
    );
}

// WRITE-12 (S74-29): lines compare with their new lines, as in git: a file from outside with no
// new line at its end changes its last line.
#[test]
fn a_last_line_with_no_new_line_is_another_line() {
    assert_eq!(
        merge3("a\nb\n\nb", "a\nb\n\nx\nb", "a\nb\na\n\nb\n"),
        None,
        "git asks"
    );
    assert_eq!(
        merge3("a\nb\n", "a\nb\n", "a\nb").as_deref(),
        Some("a\nb"),
        "one side alone"
    );
    assert_eq!(
        merge3("a\nb\nc\n", "a mine\nb\nc\n", "a\nb\nc").as_deref(),
        Some("a mine\nb\nc")
    );
}

// WRITE-12 (S74-32): the work of a merge is bounded: a run of 20,000 equal lines asks at once, and a
// note of 5,000 lines with 50 changes a side merges.
#[test]
fn a_long_run_of_equal_lines_asks_at_once() {
    let equal = vec!["same"; 20_000];
    let (base, mut mine, mut theirs) = (equal.join("\n"), equal.clone(), equal.clone());
    (mine[0], theirs[19_999]) = ("mine", "theirs");
    let (mine, theirs) = (mine.join("\n"), theirs.join("\n"));
    let note: Vec<String> = (0..5_000)
        .map(|i| {
            if i % 4 == 3 {
                String::new()
            } else {
                format!("line {i} of the note")
            }
        })
        .collect();
    let change = |at: usize, tag: &str| {
        note.iter()
            .enumerate()
            .map(|(i, l)| {
                if i % 100 == at {
                    format!("{l} {tag}")
                } else {
                    l.clone()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let (note, ours, others) = (note.join("\n"), change(5, "m"), change(55, "t"));
    // Bounds on the time of a run: the first of at most three runs within them counts (AGENTS.md,
    // Tests).
    testing::within_three_runs_now(|| {
        let start = Instant::now();
        assert_eq!(merge3_edits(&base, &mine, &theirs), None);
        testing::over(
            "the run of equal lines",
            start.elapsed(),
            Duration::from_secs(2),
        )?;
        let start = Instant::now();
        assert!(merge3_edits(&note, &ours, &others).is_some());
        testing::over(
            "the note with 50 changes a side",
            start.elapsed(),
            Duration::from_secs(5),
        )
    });
}

// WRITE-12 (S74-33): a text too large for the tables, with a change on each side every three
// lines, asks in bounded time: the merge does not scan the hunks of each gap again. A busy machine
// can slow one run, so the merge runs at most three times, one after the other, and the first run
// within the bound counts.
#[test]
fn a_large_text_with_many_changes_asks_in_bounded_time() {
    let base: Vec<String> = (0..90_000).map(|i| format!("a{i}")).collect();
    let side = |every: usize| {
        base.iter()
            .enumerate()
            .map(|(i, l)| {
                if i % 3 == every {
                    format!("{l} x")
                } else {
                    l.clone()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let (base, ours, theirs) = (base.join("\n"), side(0), side(1));
    let mut runs = Vec::new();
    for _ in 0..3 {
        let start = Instant::now();
        assert_eq!(merge3_edits(&base, &ours, &theirs), None);
        runs.push(start.elapsed());
        if runs.last().is_some_and(|t| *t < Duration::from_secs(3)) {
            return;
        }
    }
    panic!("no run within 3 s: {runs:?}");
}

/// Each text of up to `most` lines of `pool`.
fn every_text(pool: &[&str], most: usize) -> Vec<Vec<String>> {
    let (mut all, mut layer) = (vec![Vec::new()], vec![Vec::<String>::new()]);
    for _ in 0..most {
        layer = layer
            .iter()
            .flat_map(|text| {
                pool.iter()
                    .map(move |line| [text.clone(), vec![line.to_string()]].concat())
            })
            .collect();
        all.extend(layer.clone());
    }
    all
}

/// Each single edit of `base` with lines of `pool`: a new line at each place, the delete of each
/// line, and each line put in the place of each line that differs from it.
fn single_edits(base: &[String], pool: &[&str]) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    for at in 0..=base.len() {
        out.extend(
            pool.iter()
                .map(|line| [&base[..at], &[line.to_string()], &base[at..]].concat()),
        );
        if at < base.len() {
            out.push([&base[..at], &base[at + 1..]].concat());
            out.extend(
                pool.iter()
                    .filter(|line| **line != base[at])
                    .map(|line| [&base[..at], &[line.to_string()], &base[at + 1..]].concat()),
            );
        }
    }
    out
}

/// A file of `lines`, each with a new line.
fn file_of(lines: &[String]) -> String {
    lines.iter().map(|line| format!("{line}\n")).collect()
}

/// The merges of `triples` against `git merge-file`: how many git merges, where zendo asks among
/// them, and the triples where zendo merges where git asks or gives another text.
fn against_git(name: &str, triples: &[(String, String, String, bool)]) -> usize {
    let (wrong, git_merges, asks) = (Mutex::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
    thread::scope(|scope| {
        for (k, part) in triples.chunks(triples.len() / 16 + 1).enumerate() {
            let (wrong, git_merges, asks) = (&wrong, &git_merges, &asks);
            scope.spawn(move || {
                let dir = test_folder::temp(&format!("zendo-merge3-sets-{name}-{k}"));
                let _ = fs::remove_dir_all(&dir);
                fs::create_dir_all(&dir).unwrap();
                for (base, mine, theirs, editor) in part {
                    let file = |text: &str| {
                        if *editor {
                            format!("{text}\n")
                        } else {
                            text.to_string()
                        }
                    };
                    let (ours, theirs_git) = (
                        merge_of(base, mine, theirs, *editor),
                        git(&dir, &file(base), &file(mine), &file(theirs)),
                    );
                    if theirs_git.is_some() {
                        git_merges.fetch_add(1, Ordering::Relaxed);
                    }
                    match (ours, theirs_git) {
                        (Some(ours), Some(git)) if git == file(&ours) => {}
                        (Some(_), _) => *wrong.lock().unwrap() += 1,
                        (None, Some(_)) => drop(asks.fetch_add(1, Ordering::Relaxed)),
                        (None, None) => {}
                    }
                }
                let _ = fs::remove_dir_all(&dir);
            });
        }
    });
    let wrong = wrong.into_inner().unwrap();
    eprintln!(
        "{name}: {} triples, git merges {}, zendo asks there {}, wrong {wrong}",
        triples.len(),
        git_merges.into_inner(),
        asks.into_inner()
    );
    wrong
}

// WRITE-12, WRITE-18 (S74-24, ADR 0034): the sets of the ADR against `git merge-file`, which take
// minutes: `cargo test --release --lib merge3::tests::the_sets_of_the_adr -- --ignored --nocapture`.
// Single edits: each base of up to four lines of `a`, `b` and blank lines, each single edit a side
// (`single_edits`), each pair, as files and as texts of the editor. Two edits: each base of up to
// five lines of `a` and blank lines, one or two single edits a side. Mixed ends: the single edits
// with the base and `mine` as files and `theirs` with no new line at its end, the base with none,
// and `mine` with none. Random: `triples` of four seeds, 40,000 each.
#[test]
#[ignore = "minutes with git"]
fn the_sets_of_the_adr() {
    let both = |b: &[String], m: &[String], t: &[String]| {
        [
            (file_of(b), file_of(m), file_of(t), false),
            (b.join("\n"), m.join("\n"), t.join("\n"), true),
        ]
    };
    let mut single = Vec::new();
    let mut mixed = Vec::new();
    for base in every_text(&["a", "b", ""], 4) {
        let edits = single_edits(&base, &["a", "b", ""]);
        for (mine, theirs) in edits.iter().flat_map(|m| edits.iter().map(move |t| (m, t))) {
            single.extend(both(&base, mine, theirs));
            let (b, m, t) = (
                (file_of(&base), base.join("\n")),
                (file_of(mine), mine.join("\n")),
                (file_of(theirs), theirs.join("\n")),
            );
            mixed.extend([
                (b.0.clone(), m.0.clone(), t.1.clone(), false),
                (b.1, m.0, t.1, false),
                (b.0, m.1, t.0, false),
            ]);
        }
    }
    let mut two = Vec::new();
    for base in every_text(&["a", ""], 5) {
        let one = single_edits(&base, &["a", ""]);
        let mut sides: Vec<Vec<String>> = one
            .iter()
            .flat_map(|edit| single_edits(edit, &["a", ""]))
            .chain(one.clone())
            .collect();
        sides.sort();
        sides.dedup();
        two.extend(
            sides
                .iter()
                .flat_map(|m| sides.iter().map(move |t| (m, t)))
                .flat_map(|(m, t)| both(&base, m, t)),
        );
    }
    let random: Vec<_> = [101, 202, 303, 404]
        .into_iter()
        .flat_map(|seed| triples(seed, 40_000))
        .collect();
    let wrong: usize = [
        ("single edits", &single),
        ("two edits", &two),
        ("mixed ends", &mixed),
        ("random", &random),
    ]
    .iter()
    .map(|(name, set)| against_git(name, set))
    .sum();
    assert_eq!(wrong, 0);
}

// WRITE-12 (S74-35): a side too large for the tables keeps no anchor, and its hunks form one chunk
// with those of the other side: one side alone, or both with the same text, still merge.
#[test]
fn a_large_change_of_one_side_merges() {
    let base: Vec<String> = (0..5_000).map(|i| format!("a{i}")).collect();
    let reversed: Vec<String> = base.iter().rev().cloned().collect();
    let (base, reversed) = (base.join("\n"), reversed.join("\n"));
    assert_eq!(
        merge3_edits(&base, &reversed, &base)
            .map(|(text, _)| text)
            .as_deref(),
        Some(reversed.as_str())
    );
    assert_eq!(
        merge3_edits(&base, &reversed, &reversed)
            .map(|(text, _)| text)
            .as_deref(),
        Some(reversed.as_str())
    );
}

// WRITE-18: two changes of the editor meet where no merge by lines keeps both: changes of one
// line; changes of two paragraphs, a change of one side only, and the same change on both sides do
// not.
#[test]
fn the_changes_of_the_editor_meet_where_no_merge_keeps_both() {
    let base = "# A\n\nfirst\n\nlast\n";
    assert!(meet(
        base,
        "# A\n\nfirst mine\n\nlast\n",
        "# A\n\nfirst theirs\n\nlast\n"
    ));
    assert!(!meet(
        base,
        "# A\n\nfirst mine\n\nlast\n",
        "# A\n\nfirst\n\nlast\n"
    ));
    assert!(!meet(
        base,
        "# A\n\nfirst\n\nlast mine\n",
        "# A\n\nfirst theirs\n\nlast\n"
    ));
    assert!(!meet(
        base,
        "# A\n\nfirst same\n\nlast\n",
        "# A\n\nfirst same\n\nlast\n"
    ));
    assert!(
        meet(
            base,
            "# A\n\nfirst\n\nlast\nmine\n",
            "# A\n\nfirst\n\nlast\ntheirs\n"
        ),
        "new lines at one place, as git asks"
    );
    assert!(
        meet("a", "a one two", "a\noutside"),
        "a new line right after a changed line, as git asks"
    );
    assert!(
        meet(base, "# A\n\n\nlast\n", "# A\n\nfirst theirs\n\nlast\n"),
        "a deleted line that changed"
    );
}
