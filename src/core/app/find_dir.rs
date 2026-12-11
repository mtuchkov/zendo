//! The order dir of the find panel: one row for each file, in the order of the paths, with the
//! match in its path and up to two lines of the matches in its text (FIND-62, FIND-68, FIND-69).
use super::*;
use std::collections::BTreeMap;

/// The files of dir before their rows, in the order of the paths that the query matches, then of
/// the whole paths: whether the path matches, and the matches in the text.
type Found<'a> = BTreeMap<(PathBuf, &'a PathBuf), (bool, Option<&'a grep::Hit>)>;

/// The rows of dir: the files in the order of the paths component by component, a note of the
/// notes repo as `notes/…` and beside a file of the same path; up to a page of files of the mode in
/// view (All too) and none after them; an empty query and `?` list as in rank (FIND-18, FIND-62,
/// FIND-69, FIND-74).
pub(super) fn dir_rows(app: &App, w: &Wanted) -> Rows {
    let q = app.docs.files().find().query().trim();
    // `#`: an ID, found in every text file of a mode (FIND-49).
    let text = match q.chars().next() {
        None | Some('?') => return find_rows(app, w),
        Some(c) => c != '#',
    };
    let page = app.docs.files().find().rules().page();
    (dir_page(app, w, dir_found(app, q, text), page, (text, path_mark(app, q))), [false; 3])
}

/// The files whose path matches, and those with matches in the text.
fn dir_found<'a>(app: &'a App, q: &str, text: bool) -> Found<'a> {
    let mut found: Found = BTreeMap::new();
    let by_path = if text { path_matches(app, q) } else { Vec::new() };
    found.extend(by_path.into_iter().map(|(p, shown)| ((PathBuf::from(shown), p), (true, None))));
    for h in app.docs.files().find().text_hits() {
        found.entry((PathBuf::from(shown_path(app, &h.path)), &h.path)).or_insert((false, None)).1 = Some(h);
    }
    found
}

/// The rows of `found` until the mode in view has `limit` files. A file found by its path alone is a
/// row when it is text; one of the mode in view that the model does not know yet has a place, and
/// asks: its row comes with the answer. No file after the stop asks (FIND-62, FIND-74).
fn dir_page(app: &App, w: &Wanted, found: Found, limit: usize, (text, mark): (bool, Option<regex::Regex>)) -> Vec<(Vec<FindMode>, Row)> {
    let view = app.docs.files().find().mode();
    let (mut rows, mut in_view) = (Vec::new(), 0);
    for ((shown, p), (by_path, hit)) in found {
        if in_view >= limit {
            break;
        }
        let taken = modes_of(app, p, &shown.to_string_lossy());
        let modes: Vec<usize> = (0..3).filter(|&m| taken[m].is_some_and(|t| by_path || (hit.is_some() && (t || !text)))).collect();
        if modes.is_empty() {
            continue;
        }
        let modes = in_modes(&modes);
        let shows = modes.contains(&view);
        let is_text = match hit.is_some() || is_md(p) {
            true => Some(true),
            false if shows => find_meta(app, p, w).map(|(_, t)| t),
            false => app.docs.files().find().meta_of(p).map(|(_, t)| *t),
        };
        in_view += usize::from(shows && is_text != Some(false));
        if is_text == Some(true) {
            let path_hits = mark.as_ref().filter(|_| by_path).map(|re| marks(re, &crate::core::app::info::rel(app, p))).unwrap_or_default();
            let snippets = hit.map(|h| h.snippets.iter().take(2).cloned().collect()).unwrap_or_default();
            rows.push((modes, Row { path: p.clone(), key: (0, 0, Reverse(0)), at: None, snippets, path_hits }));
        }
    }
    rows
}

/// The byte ranges of the matches of `re` in `path`.
fn marks(re: &regex::Regex, path: &str) -> Vec<(usize, usize)> {
    re.find_iter(path).filter(|m| !m.is_empty()).map(|m| (m.start(), m.end())).collect()
}

/// What marks the match in a path: the expression of `[.*]`, else each word, without regard to
/// letter case (FIND-9, FIND-45, FIND-68).
fn path_mark(app: &App, q: &str) -> Option<regex::Regex> {
    let pattern = if app.docs.files().find().regex() { q.to_string() } else { q.split_whitespace().map(regex::escape).collect::<Vec<_>>().join("|") };
    (!pattern.is_empty()).then(|| regex::RegexBuilder::new(&pattern).case_insensitive(true).build().ok()).flatten()
}
