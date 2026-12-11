//! The search of the find panel, off the UI thread, with the search engine of ripgrep (ADR 0017):
//! one worker walks the repository when the panel opens and searches the text of the files on the
//! disk for each query. It keeps no copy of the text (FIND-36 to FIND-40).
use crate::text::code_kinds::CodeKinds;

#[path = "grep_file.rs"]
mod file;
#[path = "grep_pages.rs"]
mod pages;
#[path = "grep_read.rs"]
mod read;
#[path = "grep_worker.rs"]
mod worker;
pub use pages::DirAsk;
pub use worker::{Out, Settings, Walk, Where, Worker, shown_of};
use std::path::{Path, PathBuf};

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
    fn source(&self) -> String {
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
    pub fn path_query(&self) -> Option<crate::docs::find_member::PathQuery> {
        match self {
            Ask::Text { query, regex } => Some(crate::docs::find_member::PathQuery::new(query, *regex)),
            Ask::Lines(q) => Some(crate::docs::find_member::PathQuery::new(q, false)),
            Ask::Id { .. } | Ask::Tag(_) => None,
        }
    }

    /// A mode must take the text of a file to list it by its text; an ID or a tag counts in each
    /// mode that has the file (FIND-32, FIND-49, FIND-53).
    pub fn text(&self) -> bool {
        !matches!(self, Ask::Id { .. } | Ask::Tag(_))
    }

    /// Whether the search reads the file `p`: an ID every file, a tag the markdown files only (a
    /// file of code has no tags, FIND-33), the text the markdown and the code files (FIND-49).
    fn reads(&self, p: &Path, text: &TextFiles) -> bool {
        match self {
            Ask::Id { .. } => true,
            Ask::Tag(_) => is_md(p),
            _ => is_md(p) || text.code.is_code(p) || text.included.contains(p),
        }
    }
}

/// Every file under the roots that git does not ignore, outside hidden folders, sorted by path, with
/// no limit on the number (FIND-67); no backup `name~~` of zendo (WRITE-24).
pub fn walk(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = roots
        .iter()
        .flat_map(|r| ignore::WalkBuilder::new(r).hidden(true).git_ignore(true).require_git(false).build().flatten())
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()) && !crate::atomic::is_backup(e.path()))
        .map(ignore::DirEntry::into_path)
        .collect();
    files.sort();
    files
}

fn is_md(p: &Path) -> bool {
    p.extension().is_some_and(|e| e == "md")
}

/// The files with a match, in parallel: the markdown files, the files of `text` (FIND-49, FIND-51), and
/// for an ID every file; None when `stop` says the search is old.
pub fn search(files: &[PathBuf], ask: &Ask, text: &TextFiles, stop: &(dyn Fn() -> bool + Sync)) -> Option<Vec<Hit>> {
    let Some(query) = read::Compiled::of(ask) else { return Some(Vec::new()) };
    read::with_readers(ask, &query, stop, |r| r.read(files.iter().filter(|p| ask.reads(p, text))))
}

/// The words of the first line of a query across lines, without the marks of headings, quotes,
/// lists and numbered lists, as the search of lines reads a line (FIND-20).
fn first_words(q: &str) -> std::str::SplitWhitespace<'_> {
    let numbered = |w: &str| w.strip_suffix(['.', ')']).is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    // The marks stand only at the start of the line, as the search of lines reads them.
    let mut line = q.split(crate::docs::search::NEW_LINE).next().unwrap_or("").trim_start();
    loop {
        let rest = line.trim_start_matches(['#', '>', '-', '*', '+', '•']).trim_start();
        let rest = rest.split_whitespace().next().filter(|w| numbered(w)).map_or(rest, |w| rest[w.len()..].trim_start());
        if rest.len() == line.len() {
            return line.split_whitespace();
        }
        line = rest;
    }
}

/// The files whose text the search reads besides the markdown files: the code files, and the files
/// that an include of a mode names (FIND-49, FIND-51).
#[derive(Clone, Debug, Default)]
pub struct TextFiles {
    pub code: CodeKinds,
    pub included: std::collections::HashSet<PathBuf>,
}

#[cfg(test)]
#[path = "grep_tests.rs"]
mod tests;
