//! The languages of a checkout (docs/zendo/language-servers.md, LSP-2, LSP-22): a file whose name
//! a name or a glob of `detect` matches, and that git does not ignore.

use crate::core::shared::lsp::entry::Language;
use std::ffi::OsStr;
use std::mem;
use std::path::Path;

/// The folders of git and of the worktrees of zendo: each worktree is a checkout of its own.
const SKIPPED: [&str; 2] = [".git", ".worktrees"];

/// The bound of the search: the depth of the folders, and the number of the entries that it reads.
#[derive(Clone, Copy, Debug)]
pub struct Bound {
    pub depth: usize,
    pub entries: usize,
}

/// Design: the file that shows a language is near the root, as `Cargo.toml` of a crate or of a
/// workspace, so the search goes 8 folders deep and reads at most 100,000 entries: a large
/// repository without the language does not stall doctor and init.
pub const BOUND: Bound = Bound {
    depth: 8,
    entries: 100_000,
};

/// The languages of `langs` that the checkout at `root` has, within `BOUND`.
pub fn detected<'a>(root: &Path, langs: &'a [Language]) -> Vec<&'a Language> {
    detected_within(root, langs, BOUND)
}

/// The languages of `langs` that the checkout at `root` has: a file named in `detect` that git does
/// not ignore (LSP-2). The files of the root come first, so that folders that sort before them
/// do not spend the bound; then the walk of the tree, within `bound`. Each step stops when it found
/// each language.
pub fn detected_within<'a>(root: &Path, langs: &'a [Language], bound: Bound) -> Vec<&'a Language> {
    let mut left: Vec<&Language> = langs.iter().collect();
    let mut found: Vec<&Language> = Vec::new();
    let root_files = Bound {
        depth: 1,
        entries: usize::MAX,
    };
    for b in [root_files, bound] {
        if !left.is_empty() {
            look(root, b, &mut left, &mut found);
        }
    }
    langs
        .iter()
        .filter(|l| found.iter().any(|f| f.name == l.name))
        .collect()
}

/// Walk the tree at `root` within `bound`, and move each language of `left` whose file comes into
/// `found`. The walk follows the ignore files of git only, not `.ignore`.
fn look<'a>(
    root: &Path,
    bound: Bound,
    left: &mut Vec<&'a Language>,
    found: &mut Vec<&'a Language>,
) {
    let skipped = |e: &ignore::DirEntry| {
        e.depth() > 0
            && e.file_type().is_some_and(|t| t.is_dir())
            && e.file_name().to_str().is_some_and(|n| SKIPPED.contains(&n))
    };
    let walk = ignore::WalkBuilder::new(root)
        .hidden(false)
        .parents(false)
        .ignore(false)
        .git_ignore(true)
        .git_exclude(true)
        .git_global(true)
        .require_git(false)
        .max_depth(Some(bound.depth))
        .sort_by_file_name(OsStr::cmp)
        .filter_entry(move |e| !skipped(e))
        .build();
    let files = walk
        .take(bound.entries)
        .flatten()
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()));
    let names: Vec<(&str, Name)> = left
        .iter()
        .flat_map(|l| l.detect.iter().map(|d| (l.name.as_str(), Name::of(d))))
        .collect();
    for e in files {
        let name = e.file_name().to_string_lossy();
        let hit = |l: &&Language| {
            names
                .iter()
                .any(|(lang, n)| *lang == l.name && n.matches(&name))
        };
        let (here, rest): (Vec<&Language>, Vec<&Language>) =
            mem::take(left).into_iter().partition(hit);
        found.extend(here);
        *left = rest;
        if left.is_empty() {
            break;
        }
    }
}

/// A name of `detect`: a glob of a file name, as `*.proto`, or the name itself where it is no glob
/// that compiles (LSP-22).
enum Name {
    Glob(globset::GlobMatcher),
    Plain(String),
}

impl Name {
    fn of(text: &str) -> Name {
        globset::Glob::new(text).map_or_else(
            |_| Name::Plain(text.to_string()),
            |g| Name::Glob(g.compile_matcher()),
        )
    }

    fn matches(&self, file: &str) -> bool {
        match self {
            Name::Glob(g) => g.is_match(file),
            Name::Plain(p) => p == file,
        }
    }
}

#[cfg(test)]
#[path = "detect_tests.rs"]
mod tests;
