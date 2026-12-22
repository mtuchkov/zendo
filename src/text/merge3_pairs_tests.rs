//! The check of the pairs against every longest common run of small texts.
use super::Runs;
use std::cmp::Ordering;

/// The lines of a longest common run of `a` and `b`.
fn common(a: &[&str], b: &[&str]) -> usize {
    similar::capture_diff_slices(similar::Algorithm::Myers, a, b)
        .iter()
        .map(|op| {
            if let similar::DiffOp::Equal { len, .. } = op {
                *len
            } else {
                0
            }
        })
        .sum()
}

/// Each longest common run of `a` and `b`, as its pairs.
fn all_runs(a: &[&str], b: &[&str]) -> Vec<Vec<(usize, usize)>> {
    let mut best: Vec<Vec<(usize, usize)>> = vec![Vec::new()];
    let mut stack = vec![(0usize, 0usize, Vec::new())];
    while let Some((x, y, run)) = stack.pop() {
        match run.len().cmp(&best[0].len()) {
            Ordering::Greater => best = vec![run.clone()],
            Ordering::Equal if !best.contains(&run) => best.push(run.clone()),
            _ => {}
        }
        let pairs = (x..a.len())
            .flat_map(|p| (y..b.len()).map(move |q| (p, q)))
            .filter(|&(p, q)| a[p] == b[q]);
        for (p, q) in pairs {
            let mut next = run.clone();
            next.push((p, q));
            stack.push((p + 1, q + 1, next));
        }
    }
    best
}

// WRITE-18 (S74-24): over every pair of texts of up to five lines of `a` and blank lines, a pair
// is in every longest common run exactly when the check says so.
#[test]
fn the_check_finds_the_pairs_of_every_longest_run() {
    let texts: Vec<Vec<&str>> = (0..=5)
        .flat_map(|n| {
            (0..1usize << n).map(move |bits| {
                (0..n)
                    .map(|k| if bits >> k & 1 == 1 { "a" } else { "" })
                    .collect()
            })
        })
        .collect();
    let mut checked = 0;
    for a in &texts {
        for b in &texts {
            let runs = Runs::of(a, b, common(a, b)).expect("small");
            let every = all_runs(a, b);
            for (i, j) in (0..a.len()).flat_map(|i| (0..b.len()).map(move |j| (i, j))) {
                let expected = every.iter().all(|run| run.contains(&(i, j)));
                assert_eq!(runs.pairs(a, b, (i, j)), expected, "{a:?} {b:?} ({i}, {j})");
                checked += 1;
            }
        }
    }
    assert!(checked > 10_000, "{checked}");
}

// WRITE-12 (S74-32): the tables of two texts that differ too much are not made: the merge asks.
#[test]
fn texts_that_differ_too_much_make_no_tables() {
    let a: Vec<String> = (0..3_000).map(|i| format!("x{i}")).collect();
    let b: Vec<String> = (0..3_000).map(|i| format!("y{i}")).collect();
    let (a, b): (Vec<&str>, Vec<&str>) = (
        a.iter().map(String::as_str).collect(),
        b.iter().map(String::as_str).collect(),
    );
    assert!(Runs::of(&a, &b, 0).is_none());
    assert!(
        Runs::of(&a[..100], &b[..100], 0).is_some(),
        "small texts have tables"
    );
}
