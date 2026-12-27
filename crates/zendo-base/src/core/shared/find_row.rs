//! The plain data of a row of the list of the find panel that the screen draws (VIEW-1, FIND-2,
//! FIND-68): the file, its path with the match in it, when the user opened it, and the lines of its
//! matches. The find panel of the docs group decides; no model lives here.
use std::path::Path;

/// A row of the list: the title of the file, its path with the match in it, when the user opened
/// it, and the lines of its matches (FIND-2, FIND-68).
#[derive(Clone, Debug)]
pub struct Row<'a> {
    pub title: &'a str,
    pub path: &'a Path,
    pub at: Option<chrono::DateTime<chrono::Local>>,
    pub path_hits: &'a [(usize, usize)],
    pub snippets: Vec<Match<'a>>,
}

/// A line with a match: its line in the file from 0, its text, and the byte ranges of the match.
#[derive(Clone, Copy, Debug)]
pub struct Match<'a> {
    pub line: usize,
    pub text: &'a str,
    pub hits: &'a [(usize, usize)],
}
