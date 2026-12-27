//! The extensions of the text files of a repository that no syntax of zendo covers (SYNTAX-1).

use crate::docs::disk;
use crate::repo;
use crate::runtime::platform::tree_walk;
use crate::text::highlight;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The files of one extension that the search reads at most to find one that is text.
const TRIES: usize = 3;

/// Text files of data with no language to color: logs, locks, tables, sums, leftovers of tools.
const DATA: [&str; 10] = [
    "lock", "log", "csv", "tsv", "sum", "pid", "bak", "tmp", "orig", "rej",
];

/// What the search knows of an extension.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seen {
    /// A syntax covers it, or the user declined it: no file of it is read.
    Skip,
    /// No file of it read so far is text.
    Binary(usize),
    Text,
}

/// The extensions, in small letters and in order, of the text files of the repository at `root`
/// that no syntax of zendo covers and that `declined` does not name. A file that git ignores, a
/// hidden file, a file without an extension and a file of data do not count. Outside a repository,
/// none: a folder such as the home folder has no language of its own (SYNTAX-1, SYNTAX-12).
pub fn uncovered(root: &Path, declined: &[String]) -> Vec<String> {
    uncovered_with(root, declined, highlight::knows)
}

/// `uncovered` with `knows`, which tells whether a syntax covers an extension.
fn uncovered_with(root: &Path, declined: &[String], knows: impl Fn(&str) -> bool) -> Vec<String> {
    if !repo::is_repo(root) {
        return Vec::new();
    }
    let declined: BTreeSet<String> = declined
        .iter()
        .map(|d| d.trim_start_matches('.').to_lowercase())
        .collect();
    let mut seen: BTreeMap<String, Seen> = BTreeMap::new();
    for rel in disk::repo_files(root) {
        let Some(ext) = rel.extension().map(|e| e.to_string_lossy().to_lowercase()) else {
            continue;
        };
        let now = *seen.entry(ext.clone()).or_insert_with(|| {
            if declined.contains(&ext) || DATA.contains(&ext.as_str()) || knows(&ext) {
                Seen::Skip
            } else {
                Seen::Binary(0)
            }
        });
        if let Seen::Binary(tries) = now {
            let next = if tree_walk::is_text(&root.join(&rel)) {
                Seen::Text
            } else if tries + 1 >= TRIES {
                Seen::Skip
            } else {
                Seen::Binary(tries + 1)
            };
            seen.insert(ext, next);
        }
    }
    seen.into_iter()
        .filter(|(_, s)| *s == Seen::Text)
        .map(|(ext, _)| ext)
        .collect()
}

#[cfg(test)]
#[path = "uncovered_tests.rs"]
mod tests;
