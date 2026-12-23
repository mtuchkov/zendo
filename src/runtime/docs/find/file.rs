//! The search in one file of the find panel: the hits of the lines, and the query across lines.
//! The rules of markdown (the title line, the marks of headings and lists) apply to markdown files
//! only; a line of code shows as it is.
use crate::core::shared::find_grep::{Ask, Hit, Snippet};
use crate::docs::{notes, search_lines as docs_search_lines};
use crate::text::note_names;
use grep_regex::RegexMatcher;
use grep_searcher::{Searcher, sinks::UTF8};
use std::path::Path;
use std::slice;

/// The hit of the file `p` for the ask and its marks; `md`: the file is markdown.
pub(super) fn search_file(
    searcher: &mut Searcher,
    matcher: &RegexMatcher,
    (ask, mark): (&Ask, Option<&regex::Regex>),
    p: &Path,
    md: bool,
) -> Option<Hit> {
    if let Ask::Lines(q) = ask {
        // A file of code must have the longest word of the first line of the query before zendo
        // reads it whole; a markdown file can differ by the marks that read mode shows.
        return (md || any_match(searcher, matcher, p))
            .then(|| search_lines(q, p, mark, md))
            .flatten();
    }
    let mut hit = Hit {
        path: p.to_path_buf(),
        count: 0,
        exact: false,
        snippets: Vec::new(),
    };
    let sink = UTF8(|n, line| {
        let line = line.trim_end_matches(['\n', '\r']);
        let (ok, exact) = line_matches(ask, line);
        if ok {
            let text = matches!(ask, Ask::Text { .. });
            hit.count += if text {
                mark.map_or(1, |m| m.find_iter(line).count().max(1))
            } else {
                1
            };
            hit.exact |= exact;
            let title = md && n == 1 && line.starts_with("# ") && !matches!(ask, Ask::Tag(_));
            if hit.snippets.len() < 2 && !title {
                hit.snippets.push(snippet(n as usize - 1, line, mark, md));
            }
        }
        Ok(true)
    });
    searcher.search_path(matcher, p, sink).ok()?;
    (hit.count > 0).then_some(hit)
}

/// The file has a line that the matcher finds; a file that is not text has none.
fn any_match(searcher: &mut Searcher, matcher: &RegexMatcher, p: &Path) -> bool {
    let mut found = false;
    let sink = UTF8(|_, _| {
        found = true;
        Ok(false)
    });
    searcher.search_path(matcher, p, sink).is_ok() && found
}

/// A query across lines, with the search of lines of `docs::search` on the text from the disk.
fn search_lines(q: &str, p: &Path, mark: Option<&regex::Regex>, md: bool) -> Option<Hit> {
    let note = notes::load(p).ok()?;
    let group = docs_search_lines::search(slice::from_ref(&note), q)
        .into_iter()
        .next()?;
    let lines: Vec<&str> = note.body().lines().collect();
    let snippets = group
        .snippets
        .into_iter()
        .map(|s| {
            snippet(
                s.line,
                lines.get(s.line).copied().unwrap_or(&s.text),
                mark,
                md,
            )
        })
        .collect();
    Some(Hit {
        path: p.to_path_buf(),
        count: group.count,
        exact: false,
        snippets,
    })
}

/// The line has a match for the ask; and for an ID, the whole ID.
fn line_matches(ask: &Ask, line: &str) -> (bool, bool) {
    match ask {
        Ask::Text { .. } | Ask::Lines(_) => (true, false),
        Ask::Tag(w) => {
            let w = w.to_lowercase();
            (
                note_names::tags_in(line)
                    .iter()
                    .any(|t| t.to_lowercase().starts_with(&w)),
                false,
            )
        }
        Ask::Id { word, patterns } => {
            let w = word.to_lowercase();
            let free = |m: &regex::Match| {
                !line[..m.start()]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_alphanumeric() || c == '_')
            };
            let ids = patterns.iter().flat_map(|p| p.find_iter(line)).filter(free);
            ids.map(|m| m.as_str().to_lowercase())
                .filter(|id| id.starts_with(&w))
                .fold((false, false), |(_, e), id| (true, e || id == w))
        }
    }
}

/// The line `line` as a row of the list, with its marks: a line of markdown without the marks of
/// headings and lists, a line of code as it is.
fn snippet(line: usize, text: &str, mark: Option<&regex::Regex>, md: bool) -> Snippet {
    let text = if md {
        text.trim().trim_start_matches(['#', '-', '*', ' '])
    } else {
        text.trim()
    }
    .to_string();
    let hits = mark
        .map(|m| m.find_iter(&text).map(|h| (h.start(), h.end())).collect())
        .unwrap_or_default();
    Snippet { line, text, hits }
}
