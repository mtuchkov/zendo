//! The three-way merge of zendo against `git merge-file` (WRITE-12, WRITE-18, ADR 0034): the
//! tests of `zendo::text::merge3` that run git, which the tests of base do not start.
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{fs, process, thread};
use zendo::text::merge3::{merge3, merge3_edits};
use zendo_test_support::test_folder;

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
// minutes:
// `cargo test --release --test editor merge_git::the_sets_of_the_adr -- --ignored --nocapture`.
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
