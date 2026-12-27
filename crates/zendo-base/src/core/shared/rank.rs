//! The rank of the paths that match a typed name: by the start of the name, by a part, or with a
//! typo or two (edit distance). The `@` suggestions of the chat input and the folders of a
//! question about a file rank with it (CLAUDE-22).
use std::iter;
use std::path::{Path, PathBuf};

/// The edit distance of two strings: inserts, deletes and changes of one char.
pub(crate) fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let first: Vec<usize> = (0..=b.len()).collect();
    let last = a.chars().enumerate().fold(first, |row, (i, ca)| {
        let start = i + 1;
        let tail = b.iter().enumerate().scan(start, |left, (j, cb)| {
            let here = (row[j] + usize::from(ca != *cb))
                .min(*left + 1)
                .min(row[j + 1] + 1);
            *left = here;
            Some(here)
        });
        iter::once(start).chain(tail).collect()
    });
    last[b.len()]
}

/// How well a file matches: lower is better; `None` when it does not match.
fn score(rel: &Path, q: &str) -> Option<usize> {
    let path = rel.to_string_lossy().to_lowercase();
    let name = rel
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let stem = rel
        .file_stem()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if name.starts_with(q) {
        return Some(0);
    }
    if name.contains(q) {
        return Some(1);
    }
    if path.contains(q) {
        return Some(2);
    }
    let head: String = name.chars().take(q.chars().count()).collect();
    let d = distance(q, &head).min(distance(q, &stem));
    (d <= (q.chars().count() / 3).max(1)).then_some(3 + d)
}

/// The files that match `q`, best first.
pub fn rank(files: &[PathBuf], q: &str) -> Vec<PathBuf> {
    let q = q.to_lowercase();
    let mut hits: Vec<(usize, usize, &PathBuf)> = files
        .iter()
        .filter_map(|f| score(f, &q).map(|s| (s, f.as_os_str().len(), f)))
        .collect();
    hits.sort();
    hits.into_iter()
        .take(50)
        .map(|(_, _, f)| f.clone())
        .collect()
}

#[cfg(test)]
#[path = "rank_tests.rs"]
mod tests;
