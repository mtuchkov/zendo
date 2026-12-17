//! The values of the search of the find panel that the core and the worker share (ADR 0017,
//! ADR 0038): what to look for, the matches, and what the worker sends. The worker, with its walk
//! and its reads of the files, is a service of the runtime; this module does no IO.
use crate::text::find_member::PathQuery;
use crate::core::shared::find_rules::FindRules;
use crate::text::code_kinds::CodeKinds;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use crate::text::find_member::NEW_LINE;
use std::str::SplitWhitespace;

/// The form of a requirement ID when `project-structure.toml` sets no tag pattern (FIND-34).
pub const DEFAULT_ID: &str = "[A-Z][A-Z0-9]*-[0-9]+";
/// A line with a match.
#[derive(Clone, Debug)]
pub struct Snippet {
    /// The line in the file, from 0.
    pub line: usize,
    pub text: String,
    /// Byte ranges of the matches in `text`.
    pub hits: Vec<(usize, usize)>,
}

/// A file with matches in its text.
#[derive(Clone, Debug)]
pub struct Hit {
    pub path: PathBuf,
    /// The number of matches: of the text in each line, or of the lines with the tag or the ID.
    pub count: usize,
    /// For an ID: the file has the whole ID, not only an ID that starts with it.
    pub exact: bool,
    /// Up to two lines, not the title line.
    pub snippets: Vec<Snippet>,
}

/// What to look for in the text.
#[derive(Clone, Debug)]
pub enum Ask {
    /// The query in the markdown and the code files: plain text, or a regular expression (FIND-49).
    Text { query: String, regex: bool },
    /// A tag that starts with the word, in markdown files (FIND-33).
    Tag(String),
    /// Lines that follow one another, a `⏎` between two lines of the query, in the markdown and the
    /// code files (FIND-20, FIND-53).
    Lines(String),
    /// A requirement ID of one of the patterns that starts with the word, in every text file
    /// (FIND-32, FIND-34).
    Id { word: String, patterns: Vec<regex::Regex> },
}

impl Ask {
    /// The expression that finds the candidate lines; the line test of `Tag` and `Id` comes after
    /// it.
    pub fn source(&self) -> String {
        match self {
            Ask::Text { query, regex: true } => query.clone(),
            Ask::Text { query, .. } => regex::escape(query),
            Ask::Tag(w) => format!("#{}", regex::escape(w)),
            Ask::Id { word, .. } => regex::escape(word),
            // The words of the first line of the query mark the match, with any white space between.
            Ask::Lines(q) => first_words(q).map(regex::escape).collect::<Vec<_>>().join(r"\s+"),
        }
    }

    /// The marks of a match in a line, without regard to letter case; None for a bad expression.
    pub fn mark(&self) -> Option<regex::Regex> {
        let source = self.source();
        (!source.is_empty()).then(|| regex::RegexBuilder::new(&source).case_insensitive(true).build().ok()).flatten()
    }

    /// The query of the path of the files: the text of the query, none for an ID or a tag
    /// (FIND-9, FIND-45, FIND-62).
    pub fn path_query(&self) -> Option<PathQuery> {
        match self {
            Ask::Text { query, regex } => Some(PathQuery::new(query, *regex)),
            Ask::Lines(q) => Some(PathQuery::new(q, false)),
            Ask::Id { .. } | Ask::Tag(_) => None,
        }
    }

    /// A mode must take the text of a file to list it by its text; an ID or a tag counts in each
    /// mode that has the file (FIND-32, FIND-49, FIND-53).
    pub fn text(&self) -> bool {
        !matches!(self, Ask::Id { .. } | Ask::Tag(_))
    }
}

/// The words of the first line of a query across lines, without the marks of headings, quotes,
/// lists and numbered lists, as the search of lines reads a line (FIND-20).
pub fn first_words(q: &str) -> SplitWhitespace<'_> {
    let numbered = |w: &str| w.strip_suffix(['.', ')']).is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    // The marks stand only at the start of the line, as the search of lines reads them.
    let mut line = q.split(NEW_LINE).next().unwrap_or("").trim_start();
    loop {
        let rest = line.trim_start_matches(['#', '>', '-', '*', '+', '•']).trim_start();
        let rest = rest.split_whitespace().next().filter(|w| numbered(w)).map_or(rest, |w| rest[w.len()..].trim_start());
        if rest.len() == line.len() {
            return line.split_whitespace();
        }
        line = rest;
    }
}

/// What a search of dir asks besides its query: the mode in view (3: All), and the number of its
/// files that make the page.
#[derive(Clone, Debug)]
pub struct DirAsk {
    pub view: usize,
    pub want: usize,
}

/// What the worker of the find panel sends.
#[derive(Debug)]
pub enum Out {
    /// The rules of `[find]`, read again at each walk before the files (FIND-57); `open` is the
    /// number of the open of the panel that asked for the walk, as for `Files` and `Code`.
    Rules { open: u64, rules: Box<FindRules> },
    /// The files of the repository, for the search by path while the panel is open (FIND-39), with
    /// their paths in lower case as the rules match them, made on the worker (FIND-36, FIND-56).
    Files { open: u64, files: Arc<[PathBuf]>, lower: Vec<String> },
    /// Which files are code, when the walk read the syntaxes (FIND-50).
    Code { open: u64, code: CodeKinds },
    /// The matches in the text for the query with this number.
    Hits { seq: u64, hits: Vec<Hit> },
    /// The next page of dir of the query with this number (FIND-62, FIND-66); `fill`: the number of
    /// the `more` that asked for it, none for the first page of the query (FIND-75). A place is an
    /// index in the order of dir: the page went from the place `from`, which the panel sent, to the
    /// place `to`, after its last file, where the next page starts (FIND-74).
    Page { seq: u64, fill: Option<u64>, from: usize, to: usize, paths: Vec<PathBuf>, hits: Vec<Hit>, end: bool },
}

/// The path of `p` as the rules match it: from the root of the repository, the first root; a file
/// of another root, the notes repo, as `notes/…` (FIND-56).
pub fn shown_of(roots: &[PathBuf], p: &Path) -> String {
    let (first, rest) = roots.split_first().map_or((None, &[][..]), |(f, r)| (Some(f), r));
    if let Some(rel) = first.and_then(|r| p.strip_prefix(r).ok()) {
        return rel.to_string_lossy().into_owned();
    }
    rest.iter().find_map(|r| p.strip_prefix(r).ok()).map_or_else(|| p.to_string_lossy().into_owned(), |rel| format!("notes/{}", rel.to_string_lossy()))
}

#[cfg(test)]
#[path = "grep_tests.rs"]
mod tests;
