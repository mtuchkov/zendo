//! The order dir of the find panel: one row for each file, in the order of the paths, with the
//! match in its path and up to two lines of the matches in its text (FIND-62, FIND-68, FIND-69).
use super::{FindMode, Of, PathBuf, Reverse, Row, Rows, Wanted, find_member, find_rows, in_modes};
use crate::core::shared::find_grep;
use std::collections::BTreeMap;

/// The files of dir before their rows, in the order of the paths that the query matches, then of
/// the whole paths: whether the path matches, and the matches in the text.
type Found<'a> = BTreeMap<(PathBuf, &'a PathBuf), (bool, Option<&'a find_grep::Hit>)>;

/// The rows of dir: the files of the pages that came, in the order of the paths component by
/// component, a note of the notes repo as `notes/…` and beside a file of the same path; the worker
/// stopped each page, so no file after the stop shows; a query that searches nothing, as an empty
/// one or `?`, lists as in rank (FIND-18, FIND-62, FIND-69, FIND-74). The modes of a row follow
/// the ask, as on the worker.
pub(super) fn dir_rows(of: Of, w: &mut Wanted) -> Rows {
    let Some(ask) = of.find.searched() else {
        return find_rows(of, w);
    };
    (
        dir_list(of, dir_found(of), (ask.text(), path_mark(ask))),
        [false; 3],
    )
}

/// The files whose path matches, and those with matches in the text, of the pages that came.
fn dir_found(of: Of<'_>) -> Found<'_> {
    let find = of.find;
    let mut found: Found = BTreeMap::new();
    found.extend(
        find.dir_paths()
            .iter()
            .map(|p| ((PathBuf::from(find.shown(p)), p), (true, None))),
    );
    for h in find.text_hits() {
        found
            .entry((PathBuf::from(find.shown(&h.path)), &h.path))
            .or_insert((false, None))
            .1 = Some(h);
    }
    found
}

/// The rows of `found`, each in the modes whose list has it, with the match in its path marked and
/// up to two lines of its text (FIND-53, FIND-68).
fn dir_list(
    of: Of,
    found: Found,
    (text, mark): (bool, Option<regex::Regex>),
) -> Vec<(Vec<FindMode>, Row)> {
    let rows = found
        .into_iter()
        .filter_map(|((shown, p), (by_path, hit))| {
            let modes = find_member::row_modes(
                of.find.modes_of(p, &shown.to_string_lossy()),
                by_path,
                hit.is_some(),
                text,
            );
            let path_hits = mark
                .as_ref()
                .filter(|_| by_path)
                .map(|re| marks(re, &of.find.rel(p)))
                .unwrap_or_default();
            let snippets = hit
                .map(|h| h.snippets.iter().take(2).cloned().collect())
                .unwrap_or_default();
            (!modes.is_empty()).then(|| {
                (
                    in_modes(&modes),
                    Row {
                        path: p.clone(),
                        key: (0, 0, Reverse(0)),
                        at: None,
                        snippets,
                        path_hits,
                    },
                )
            })
        });
    rows.collect()
}

/// The byte ranges of the matches of `re` in `path`.
fn marks(re: &regex::Regex, path: &str) -> Vec<(usize, usize)> {
    re.find_iter(path)
        .filter(|m| !m.is_empty())
        .map(|m| (m.start(), m.end()))
        .collect()
}

/// What marks the match in a path for the ask: the expression of `[.*]`, else each word, without
/// regard to letter case; nothing for an ID or a tag (FIND-9, FIND-45, FIND-68).
fn path_mark(ask: &find_grep::Ask) -> Option<regex::Regex> {
    let (q, regex) = match ask {
        find_grep::Ask::Text { query, regex } => (query.as_str(), *regex),
        find_grep::Ask::Lines(q) => (q.as_str(), false),
        find_grep::Ask::Id { .. } | find_grep::Ask::Tag(_) => return None,
    };
    let pattern = if regex {
        q.to_string()
    } else {
        q.split_whitespace()
            .map(regex::escape)
            .collect::<Vec<_>>()
            .join("|")
    };
    (!pattern.is_empty())
        .then(|| {
            regex::RegexBuilder::new(&pattern)
                .case_insensitive(true)
                .build()
                .ok()
        })
        .flatten()
}
