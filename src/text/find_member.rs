//! The modes of the find panel that take a file, and the match of a query in a path: one source for
//! the lists of the core and for the search of dir on the worker (FIND-9, FIND-28 to FIND-30,
//! FIND-45, FIND-49, FIND-53, FIND-55).
use crate::core::shared::find_rules::{FindRules, Verdict};
use crate::text::code_kinds::CodeKinds;
use std::array;
use std::path::{Path, PathBuf};
use std::str::SplitWhitespace;

/// A line break in a query: the find panel shows a new line of the selection as this char (FIND-19).
pub const NEW_LINE: char = '\u{23CE}';

/// The index of All after Notes, Docs and Code.
pub const ALL: usize = 3;

pub fn is_md(p: &Path) -> bool {
    p.extension().is_some_and(|e| e == "md")
}

/// Notes (0), Docs (1) or Code (2): the kind of a file. A note is a markdown file of a notes folder
/// of `notes`, so a file of code there is code (FIND-28 to FIND-30, FIND-49).
pub fn kind(notes: &[PathBuf], p: &Path) -> usize {
    match is_md(p) {
        false => 2,
        true if notes.iter().any(|d| p.starts_with(d)) => 0,
        true => 1,
    }
}

/// The modes Notes, Docs and Code that take the file `p`, with the path `shown`, each with whether
/// it takes its text too: the rules of `[find]`, else the kind of the file; Code takes the text of a
/// code file only (FIND-49, FIND-51 to FIND-53, FIND-55).
pub fn modes_of(
    rules: &FindRules,
    code: &CodeKinds,
    notes: &[PathBuf],
    p: &Path,
    shown: &str,
) -> [Option<bool>; 3] {
    let kind = kind(notes, p);
    let verdicts = rules.verdicts(shown);
    array::from_fn(|m| match verdicts[m] {
        Verdict::Out => None,
        Verdict::In => Some(true),
        Verdict::Default => (m == kind).then(|| m != 2 || is_md(p) || code.is_code(p)),
    })
}

/// The modes of `taken` whose list has a file of dir: by its path each mode that takes it, by its
/// text each mode that takes its text, or each that takes it for an ID or a tag (`!text`)
/// (FIND-32, FIND-53, FIND-62).
pub fn row_modes(taken: [Option<bool>; 3], by_path: bool, by_text: bool, text: bool) -> Vec<usize> {
    (0..3)
        .filter(|&m| taken[m].is_some_and(|t| by_path || (by_text && (t || !text))))
        .collect()
}

/// A query of the path: every word, without regard to letter case, or the expression of `[.*]`;
/// an expression that does not compile matches as words (FIND-9, FIND-45).
#[derive(Clone, Debug)]
pub struct PathQuery {
    words: Vec<String>,
    re: Option<regex::Regex>,
}

impl PathQuery {
    pub fn new(q: &str, regex: bool) -> Self {
        let re = regex
            .then(|| {
                regex::RegexBuilder::new(q)
                    .case_insensitive(true)
                    .build()
                    .ok()
            })
            .flatten();
        Self {
            words: q
                .to_lowercase()
                .split_whitespace()
                .map(str::to_string)
                .collect(),
            re,
        }
    }

    /// The path `shown`, from the root of the repository, matches.
    pub fn matches(&self, shown: &str) -> bool {
        match &self.re {
            Some(r) => r.is_match(shown),
            None => self.matches_lower(&shown.to_lowercase()),
        }
    }

    /// The path `low`, in lower case, matches: the search by path of each key makes no new string
    /// for each file (FIND-36). The expression of `[.*]` matches without regard to letter case.
    pub fn matches_lower(&self, low: &str) -> bool {
        self.re.as_ref().map_or_else(
            || self.words.iter().all(|w| low.contains(w.as_str())),
            |r| r.is_match(low),
        )
    }
}

/// The form of a requirement ID when `project-structure.toml` sets no tag pattern (FIND-34).
pub const DEFAULT_ID: &str = "[A-Z][A-Z0-9]*-[0-9]+";

/// The words of the first line of a query across lines, without the marks of headings, quotes,
/// lists and numbered lists, as the search of lines reads a line (FIND-20).
pub fn first_words(q: &str) -> SplitWhitespace<'_> {
    let numbered = |w: &str| {
        w.strip_suffix(['.', ')'])
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    };
    // The marks stand only at the start of the line, as the search of lines reads them.
    let mut line = q.split(NEW_LINE).next().unwrap_or("").trim_start();
    loop {
        let rest = line
            .trim_start_matches(['#', '>', '-', '*', '+', '•'])
            .trim_start();
        let rest = rest
            .split_whitespace()
            .next()
            .filter(|w| numbered(w))
            .map_or(rest, |w| rest[w.len()..].trim_start());
        if rest.len() == line.len() {
            return line.split_whitespace();
        }
        line = rest;
    }
}

/// The path of `p` as the rules match it: from the root of the repository, the first root; a file
/// of another root, the notes repo, as `notes/…` (FIND-56).
pub fn shown_of(roots: &[PathBuf], p: &Path) -> String {
    let (first, rest) = roots
        .split_first()
        .map_or((None, &[][..]), |(f, r)| (Some(f), r));
    if let Some(rel) = first.and_then(|r| p.strip_prefix(r).ok()) {
        return rel.to_string_lossy().into_owned();
    }
    rest.iter()
        .find_map(|r| p.strip_prefix(r).ok())
        .map_or_else(
            || p.to_string_lossy().into_owned(),
            |rel| format!("notes/{}", rel.to_string_lossy()),
        )
}

#[cfg(test)]
#[path = "find_member_tests.rs"]
mod tests;
