//! The lists of the find panel: the modes, the recent files, the matches by path and in the text,
//! and All as the merge of the other three (FIND-2, FIND-9, FIND-28 to FIND-31, FIND-42). The
//! panel makes them from its matches and from the library that the root gives it with
//! `Msg::List`.
use super::{Find, FindItem, FindMode, Msg, Out, Path, PathBuf, mode};
use crate::core::shared::find_grep;
use crate::core::shared::find_rules::Order;
use crate::text::find_member::{self, is_md};
use chrono::{DateTime, Local};
use std::array;
use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap};

#[path = "dir.rs"]
mod dir;

/// What the lists take from outside the panel: the recent files, each with when the user opened
/// it and whether it is there; the documents of the library with their titles; and the open
/// document, which no list shows (FIND-2, FIND-4, FIND-7).
pub(super) struct Library {
    pub(super) recent: Vec<(PathBuf, DateTime<Local>, bool)>,
    pub(super) notes: Vec<(PathBuf, String)>,
    pub(super) open: Option<PathBuf>,
    /// How many of the recent files count first by their place (FIND-61).
    pub(super) places: usize,
}

impl Find {
    /// The lists of the query again, made of the library (FIND-2, FIND-9, FIND-42).
    pub(super) fn list(&mut self, lib: Library) -> Vec<Out> {
        let listed = listed(self, &lib);
        self.update(listed)
    }
}

/// The panel and the library that a list is made of.
#[derive(Clone, Copy)]
struct Of<'a> {
    find: &'a Find,
    lib: &'a Library,
}

/// A row before its title is read: the file, how it sorts, and the lines of its matches.
struct Row {
    path: PathBuf,
    key: (u8, usize, Reverse<usize>),
    at: Option<DateTime<Local>>,
    snippets: Vec<find_grep::Snippet>,
    /// The match in the path that the row marks, in dir (FIND-68).
    path_hits: Vec<(usize, usize)>,
}

/// The rows with the modes that show each, and the modes Notes, Docs and Code whose limit left out
/// matches (FIND-63).
type Rows = (Vec<(Vec<FindMode>, Row)>, [bool; 3]);

/// Rows by the index of their modes in `mode::TEXT`, with the modes that a limit cut.
type ModeRows = (Vec<(Vec<usize>, Row)>, [bool; 3]);

/// The message of the lists of the query: the counts of every mode, the modes that a limit cut, the
/// rows of the active mode, the files whose titles they lack, and the file of the last row. In dir
/// the rows come in the order of the paths; in rank they sort here (FIND-61, FIND-62).
pub(super) fn listed(find: &Find, lib: &Library) -> Msg {
    let of = Of { find, lib };
    let mut wanted = Wanted::new();
    let rank = find.order() == Order::Rank;
    let (rows, cut) = if rank {
        find_rows(of, &mut wanted)
    } else {
        dir::dir_rows(of, &mut wanted)
    };
    let counts = mode::TEXT.map(|m| rows.iter().filter(|(ms, _)| ms.contains(&m)).count());
    let cut = [cut[0], cut[1], cut[2], cut.contains(&true)];
    let mode = find.mode();
    let mut mine: Vec<Row> = rows
        .into_iter()
        .filter(|(ms, _)| ms.contains(&mode))
        .map(|(_, r)| r)
        .collect();
    if rank {
        mine.sort_by(|a, b| (a.key, &a.path).cmp(&(b.key, &b.path)));
    }
    let last = mine.last().map(|r| r.path.clone());
    let items = mine
        .into_iter()
        .filter_map(|r| find_item(of, r, &mut wanted))
        .collect::<Vec<_>>();
    let wanted = wanted.into_iter().collect();
    Msg::Listed {
        counts,
        cut,
        items,
        wanted,
        last,
    }
}

/// The files whose title the list lacks while it is made: the model asks for them. Each step of
/// the list that reads a title gets the set and adds to it.
type Wanted = BTreeSet<PathBuf>;

/// The modes Notes, Docs and Code that take the file `p`, each with whether it takes its text too
/// (FIND-49, FIND-51 to FIND-53).
fn modes_of(of: Of, p: &Path) -> [Option<bool>; 3] {
    of.find.modes_of(p, &of.find.shown(p))
}

/// The modes of `modes` that take the file, split into those that still have room under the limit
/// `limit` and those that are full; `text`: only those that take its text. The rows of a file stay
/// one row: All shows it one time (FIND-54).
fn room(
    modes: [Option<bool>; 3],
    per_mode: &[usize; 3],
    limit: usize,
    text: bool,
) -> (Vec<usize>, Vec<usize>) {
    (0..3)
        .filter(|&m| modes[m].is_some_and(|t| t || !text))
        .partition(|&m| per_mode[m] < limit)
}

/// The rows of rank of the query of the list, with the modes that show each: an empty query lists
/// the recent files, `?` nothing; a query of the text by path and by text, an ID or a tag by text
/// in each mode that has the file (FIND-20, FIND-32, FIND-53, FIND-61, FIND-72).
fn find_rows(of: Of, w: &mut Wanted) -> Rows {
    let find = of.find;
    let rules = find.rules();
    let (rows, cut) = match find.searched() {
        None if find.blank() => return (recent_rows(of), [false; 3]),
        None => (Vec::new(), [false; 3]),
        Some(ask) => {
            // A file whose path matches is a match by path, also where a limit cut it (FIND-61).
            let (by_path, cut) = path_rows(of, w, rules.rank_by_path());
            let (by_text, more) = text_rows(of, ask.text(), rules.rank_by_text());
            (
                by_path.into_iter().chain(by_text).collect(),
                array::from_fn(|m| cut[m] || more[m]),
            )
        }
    };
    (
        rows.into_iter()
            .map(|(modes, r)| (in_modes(&modes), r))
            .collect(),
        cut,
    )
}

/// The modes of the indexes `modes` and All.
fn in_modes(modes: &[usize]) -> Vec<FindMode> {
    modes
        .iter()
        .map(|&m| mode::TEXT[m])
        .chain([FindMode::All])
        .collect()
}

/// For an empty query: the notes by age in Notes; the recent files in the other modes that take
/// them; never the open file, nor a file that is gone or that the rules leave out (FIND-2, FIND-7,
/// FIND-30, FIND-31, FIND-52, FIND-58).
fn recent_rows(of: Of) -> Vec<(Vec<FindMode>, Row)> {
    let open = of.lib.open.as_ref();
    let row = |path: PathBuf, i: usize, at| Row {
        path,
        key: (0, i, Reverse(0)),
        at,
        snippets: Vec::new(),
        path_hits: Vec::new(),
    };
    let recent = of
        .lib
        .recent
        .iter()
        .enumerate()
        .filter(|(_, (p, _, there))| Some(p) != open && *there);
    let recent = recent
        .map(|(i, (p, at, _))| (p.clone(), i, *at))
        .filter_map(|(p, i, at)| {
            let modes = modes_of(of, &p);
            let shown: Vec<FindMode> = (1..3)
                .filter(|&m| modes[m].is_some())
                .map(|m| mode::TEXT[m])
                .collect();
            modes.iter().any(Option::is_some).then(|| {
                (
                    shown.into_iter().chain([FindMode::All]).collect(),
                    row(p, i, Some(at)),
                )
            })
        });
    let kept = |p: &Path| modes_of(of, p)[0].is_some();
    let notes = of
        .lib
        .notes
        .iter()
        .enumerate()
        .filter(|(_, (path, _))| Some(path) != open && kept(path))
        .map(|(i, (path, _))| (vec![FindMode::Notes], row(path.clone(), i, None)));
    recent.chain(notes).collect()
}

/// The place of each recent file, by its path; a file that the state names twice has its last
/// place (FIND-4, FIND-61).
fn recent_places(of: Of<'_>) -> HashMap<&PathBuf, usize> {
    of.lib
        .recent
        .iter()
        .enumerate()
        .map(|(i, (p, _, _))| (p, i))
        .collect()
}

/// The matches by path: recent files first, then by path; the limit `limit` of each mode cuts after
/// this sort, and the modes that it cut are told (FIND-61, FIND-63). The model matched the paths
/// once for the query: the list reads no path again.
fn path_rows(of: Of, w: &mut Wanted, limit: usize) -> ModeRows {
    let find = of.find;
    let places = recent_places(of);
    // The walk lists the files by path: the recent files first, by their place, then the others
    // in the order of the paths. A file that is not recent has the place after the places that
    // count; a recent file past them keeps its own place, so it sorts after the others.
    let (mut recent, others): (Vec<_>, Vec<_>) = find
        .path_matches()
        .map(|(p, m)| (places.get(p).copied().unwrap_or(of.lib.places), p, m))
        .partition(|(place, ..)| *place < of.lib.places);
    recent.sort_by_key(|(place, ..)| *place);
    let (mut per_mode, mut cut) = ([0usize; 3], [false; 3]);
    let mut out = Vec::new();
    for (place, p, m) in recent.into_iter().chain(others) {
        // Once every mode is full and cut, the rest changes nothing.
        if cut.iter().all(|c| *c) {
            break;
        }
        let (modes, full) = room(m.modes, &per_mode, limit, false);
        // A file that a full mode leaves out cuts that mode when it can be text.
        if find.meta_of(p).map_or(m.kind_text, |(_, text)| *text) {
            full.iter().for_each(|&m| cut[m] = true);
        }
        if modes.is_empty() {
            continue;
        }
        // A file that is not markdown shows when it is text. One that the model does not know
        // yet has a place in the count, and its row comes with the answer of the runtime; only
        // the files within the limit ask for it.
        let text = if is_md(p) {
            Some(true)
        } else {
            find_meta(of, p, w).map(|(_, text)| text)
        };
        if text != Some(false) {
            modes.iter().for_each(|&m| per_mode[m] += 1);
        }
        if text == Some(true) {
            out.push((
                modes,
                Row {
                    path: p.clone(),
                    key: (0, place, Reverse(0)),
                    at: None,
                    snippets: Vec::new(),
                    path_hits: Vec::new(),
                },
            ));
        }
    }
    (out, cut)
}

/// The files with matches in the text, in the order of rank that the model made once for the
/// query, in each mode that takes the text of the file, at most `limit` in a mode; `text`: a mode
/// must take the text, else its files count for an ID (FIND-32, FIND-37, FIND-49, FIND-53, FIND-63).
/// A file whose path matches has no row by text, also where a limit left it out by path: a file has
/// one row, so All shows it one time (FIND-54, FIND-61).
fn text_rows(of: Of, text: bool, limit: usize) -> ModeRows {
    let (mut per_mode, mut cut) = ([0usize; 3], [false; 3]);
    let mut out = Vec::new();
    let matches = of.find.text_matches().filter(|(_, t)| !t.by_path);
    for (h, t) in matches {
        if cut.iter().all(|c| *c) {
            break;
        }
        let (modes, full) = room(t.modes, &per_mode, limit, text);
        full.iter().for_each(|&m| cut[m] = true);
        modes.iter().for_each(|&m| per_mode[m] += 1);
        if !modes.is_empty() {
            out.push((
                modes,
                Row {
                    path: h.path.clone(),
                    key: (1 + u8::from(!h.exact), 0, Reverse(h.count)),
                    at: None,
                    snippets: h.snippets.clone(),
                    path_hits: Vec::new(),
                },
            ));
        }
    }
    (out, cut)
}

/// The title of a file and whether it is text: from the documents of the model, or as the
/// runtime read it once while the panel is open. None: the model asks for it.
fn find_meta(of: Of, p: &Path, w: &mut Wanted) -> Option<(String, bool)> {
    if let Some((_, title)) = of.lib.notes.iter().find(|(path, _)| path == p) {
        return Some((title.clone(), true));
    }
    let known = of.find.meta_of(p).cloned();
    if known.is_none() {
        w.insert(p.to_path_buf());
    }
    known
}

/// The row with its title. A file that is not markdown has its name as the title; with a
/// match in its text it is text. None: the file is not text, or its title has not come.
fn find_item(of: Of, r: Row, w: &mut Wanted) -> Option<FindItem> {
    let md = r.path.extension().is_some_and(|e| e == "md");
    let (title, text) = match md || r.snippets.is_empty() {
        true => find_meta(of, &r.path, w)?,
        false => (
            r.path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            true,
        ),
    };
    (text || !r.snippets.is_empty()).then_some(FindItem {
        path: r.path,
        title,
        at: r.at,
        snippets: r.snippets,
        path_hits: r.path_hits,
    })
}

#[cfg(test)]
#[path = "list_tests.rs"]
mod tests;
