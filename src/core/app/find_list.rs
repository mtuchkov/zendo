//! The lists of the find panel: the modes, the recent files, the matches by path and in the text,
//! and All as the merge of the other three (FIND-2, FIND-9, FIND-28 to FIND-31, FIND-42).
use super::*;
use crate::docs::find_rules::{Order, Verdict};
use std::cmp::Reverse;
use std::collections::HashSet;

#[path = "find_dir.rs"]
mod dir;

/// What the find panel looks for (FIND-21).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FindMode {
    Notes,
    #[default]
    Docs,
    Code,
    All,
}

impl FindMode {
    /// The `tab` order, left to right in the mode row.
    pub const ALL: [FindMode; 4] = [FindMode::Notes, FindMode::Docs, FindMode::Code, FindMode::All];

    pub fn name(self) -> &'static str {
        match self {
            FindMode::Notes => "Notes",
            FindMode::Docs => "Docs",
            FindMode::Code => "Code",
            FindMode::All => "All",
        }
    }

    fn index(self) -> usize {
        Self::ALL.iter().position(|m| *m == self).unwrap_or(0)
    }

    /// The next mode, round from All back to Notes; or the previous one.
    pub fn step(self, back: bool) -> Self {
        let n = Self::ALL.len();
        Self::ALL[(self.index() + if back { n - 1 } else { 1 }) % n]
    }

}

/// A row before its title is read: the file, how it sorts, and the lines of its matches.
struct Row {
    path: PathBuf,
    key: (u8, usize, Reverse<usize>),
    at: Option<chrono::DateTime<Local>>,
    snippets: Vec<grep::Snippet>,
    /// The match in the path that the row marks, in dir (FIND-68).
    path_hits: Vec<(usize, usize)>,
}

/// The rows with the modes that show each, and the modes Notes, Docs and Code whose limit left out
/// matches (FIND-63).
type Rows = (Vec<(Vec<FindMode>, Row)>, [bool; 3]);

/// Rows by the index of their modes in `FindMode::ALL`, with the modes that a limit cut.
type ModeRows = (Vec<(Vec<usize>, Row)>, [bool; 3]);


/// What the find service sent: the list of files, the matches of the query (FIND-36).
pub(crate) fn found(app: &mut App, cmds: &mut Commands, out: Out) {
    let open = app.overlays.has(Overlay::Find);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(super::FindMsg::Found { out, open }));
}

/// The walk or the search of an open panel has not ended: a test waits for it.
pub fn finding(app: &App) -> bool {
    (app.docs.files().find().running() || app.docs.files().find().files().is_none()) && app.overlays.has(Overlay::Find)
}

/// The titles of files came: the rows that waited for them show.
pub(crate) fn find_meta_read(app: &mut App, cmds: &mut Commands, metas: Vec<(PathBuf, String, bool)>) {
    let open = app.overlays.has(Overlay::Find);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(super::FindMsg::Titles { metas, open }));
}

/// The lists of every mode for the query: the counts, and the rows of the active mode.
/// In dir the rows come in the order of the paths; in rank they sort here (FIND-61, FIND-62).
pub(crate) fn make_find_list(app: &mut App, cmds: &mut Commands) {
    let wanted = Wanted::default();
    let rank = app.docs.files().find().order() == Order::Rank;
    let (rows, cut) = if rank { find_rows(app, &wanted) } else { dir::dir_rows(app, &wanted) };
    let counts = FindMode::ALL.map(|m| rows.iter().filter(|(ms, _)| ms.contains(&m)).count());
    let cut = [cut[0], cut[1], cut[2], cut.contains(&true)];
    let mode = app.docs.files().find().mode();
    let mut mine: Vec<Row> = rows.into_iter().filter(|(ms, _)| ms.contains(&mode)).map(|(_, r)| r).collect();
    if rank {
        mine.sort_by(|a, b| (a.key, &a.path).cmp(&(b.key, &b.path)));
    }
    let items = mine.into_iter().filter_map(|r| find_item(app, r, &wanted)).collect::<Vec<_>>();
    let wanted = wanted.into_inner().into_iter().collect();
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(super::FindMsg::Listed { counts, cut, items, wanted }));
}

/// The files whose title the list lacks while it is made: the model asks for them.
type Wanted = std::cell::RefCell<std::collections::BTreeSet<PathBuf>>;

/// Notes, Docs or Code: the kind of a file. A note is a markdown file of a notes folder, so a file
/// of code there is code (FIND-28 to FIND-30, FIND-49).
fn find_kind(app: &App, p: &Path) -> FindMode {
    if !is_md(p) {
        return FindMode::Code;
    }
    let mut notes = std::iter::once(app.cfg.notes_dir.clone()).chain(crate::core::app::info::repo_notes_outside(app));
    if notes.any(|d| p.starts_with(&d)) { FindMode::Notes } else { FindMode::Docs }
}

fn is_md(p: &Path) -> bool {
    p.extension().is_some_and(|e| e == "md")
}

/// The modes Notes, Docs and Code that take the file `p`, with the path `shown`, each with
/// whether it takes its text too: the rules of `[find]`, else the kind of the file; Code takes the
/// text of a code file only (FIND-49, FIND-51 to FIND-53).
fn modes_of(app: &App, p: &Path, shown: &str) -> [Option<bool>; 3] {
    let (kind, find) = (find_kind(app, p) as usize, app.docs.files().find());
    let verdicts = find.rules().verdicts(shown);
    std::array::from_fn(|m| match verdicts[m] {
        Verdict::Out => None,
        Verdict::In => Some(true),
        Verdict::Default => (m == kind).then(|| m != 2 || is_md(p) || find.code().is_code(p)),
    })
}

/// The modes of `modes` that take the file, split into those that still have room under the limit
/// `limit` and those that are full; `text`: only those that take its text. The rows of a file stay
/// one row: All shows it one time (FIND-54).
fn room(modes: [Option<bool>; 3], per_mode: &[usize; 3], limit: usize, text: bool) -> (Vec<usize>, Vec<usize>) {
    (0..3).filter(|&m| modes[m].is_some_and(|t| t || !text)).partition(|&m| per_mode[m] < limit)
}

/// The rows of rank, with the modes that show each (FIND-61, FIND-72).
fn find_rows(app: &App, w: &Wanted) -> Rows {
    let q = app.docs.files().find().query().trim();
    let rules = app.docs.files().find().rules();
    let (rows, cut) = match q.chars().next() {
        None => return (recent_rows(app), [false; 3]),
        Some('?') => (Vec::new(), [false; 3]),
        // An ID is found in every text file of a mode (FIND-49).
        Some('#') => text_rows(app, &HashSet::new(), false, rules.rank_by_text()),
        Some(_) => {
            // A file whose path matches is a match by path, also where a limit cut it (FIND-61).
            let ((by_path, cut), seen) = path_rows(app, q, w, rules.rank_by_path());
            let (by_text, more) = text_rows(app, &seen, true, rules.rank_by_text());
            (by_path.into_iter().chain(by_text).collect(), std::array::from_fn(|m| cut[m] || more[m]))
        }
    };
    (rows.into_iter().map(|(modes, r)| (in_modes(&modes), r)).collect(), cut)
}

/// The modes of the indexes `modes` and All.
fn in_modes(modes: &[usize]) -> Vec<FindMode> {
    modes.iter().map(|&m| FindMode::ALL[m]).chain([FindMode::All]).collect()
}

/// For an empty query: the notes by age in Notes; the recent files in the other modes that take
/// them; never the open file, nor a file that is gone or that the rules leave out (FIND-2, FIND-7,
/// FIND-30, FIND-31, FIND-52, FIND-58).
fn recent_rows(app: &App) -> Vec<(Vec<FindMode>, Row)> {
    let open = app.docs.files().current();
    let row = |path: PathBuf, i: usize, at| Row { path, key: (0, i, Reverse(0)), at, snippets: Vec::new(), path_hits: Vec::new() };
    let recent = app.state.recent.iter().enumerate().map(|(i, o)| (app.cfg.root.join(&o.path), i, o.at));
    let recent = recent.filter(|(p, _, _)| Some(p) != open && app.docs.files().is_there(p)).filter_map(|(p, i, at)| {
        let modes = modes_of(app, &p, &shown_path(app, &p));
        let shown: Vec<FindMode> = (1..3).filter(|&m| modes[m].is_some()).map(|m| FindMode::ALL[m]).collect();
        modes.iter().any(Option::is_some).then(|| (shown.into_iter().chain([FindMode::All]).collect(), row(p, i, Some(at))))
    });
    let kept = |p: &Path| modes_of(app, p, &shown_path(app, p))[0].is_some();
    let notes = app.docs.files().notes().iter().enumerate().filter(|(_, n)| Some(&n.path) != open && kept(&n.path)).map(|(i, n)| (vec![FindMode::Notes], row(n.path.clone(), i, None)));
    recent.chain(notes).collect()
}

/// The files whose path has every word, or matches the expression, in the order of the walk, each
/// with the path that the query matches (FIND-9, FIND-45).
fn path_matches<'a>(app: &'a App, q: &str) -> Vec<(&'a PathBuf, String)> {
    let Some(files) = app.docs.files().find().files() else { return Vec::new() };
    let re = app.docs.files().find().regex().then(|| regex::RegexBuilder::new(q).case_insensitive(true).build().ok()).flatten();
    let words: Vec<String> = q.to_lowercase().split_whitespace().map(str::to_string).collect();
    let hit = |p: &str| re.as_ref().map_or_else(|| words.iter().all(|w| p.to_lowercase().contains(w.as_str())), |r| r.is_match(p));
    files.iter().map(|p| (p, shown_path(app, p))).filter(|(_, s)| hit(s)).collect()
}

/// The matches by path: recent files first, then by path; the limit `limit` of each mode cuts after
/// this sort, and the modes that it cut are told; with every file whose path matches (FIND-61,
/// FIND-63).
fn path_rows(app: &App, q: &str, w: &Wanted, limit: usize) -> (ModeRows, HashSet<PathBuf>) {
    let recent: std::collections::HashMap<&str, usize> = app.state.recent.iter().enumerate().map(|(i, o)| (o.path.as_str(), i)).collect();
    let mut found: Vec<(usize, &PathBuf, String)> = path_matches(app, q).into_iter().map(|(p, s)| (recent.get(s.as_str()).copied().unwrap_or(RECENT), p, s)).collect();
    let seen = found.iter().map(|(_, p, _)| (*p).clone()).collect();
    // The walk lists the files by path, so a stable sort by the place in the recent files keeps
    // the order of the paths among equals.
    found.sort_by_key(|(place, ..)| *place);
    let (mut per_mode, mut cut) = ([0usize; 3], [false; 3]);
    let mut out = Vec::new();
    for (place, p, shown) in found {
        // Every mode is full and cut: the rest changes nothing.
        if cut.iter().all(|c| *c) {
            break;
        }
        let (modes, full) = room(modes_of(app, p, &shown), &per_mode, limit, false);
        // A file that a full mode leaves out cuts that mode when it can be text.
        if may_be_text(app, p, &shown) {
            full.iter().for_each(|&m| cut[m] = true);
        }
        if modes.is_empty() {
            continue;
        }
        // A file that is not markdown shows when it is text. One that the model does not know
        // yet has a place in the count, and its row comes with the answer of the runtime; only
        // the files within the limit ask for it.
        let text = if is_md(p) { Some(true) } else { find_meta(app, p, w).map(|(_, text)| text) };
        if text != Some(false) {
            modes.iter().for_each(|&m| per_mode[m] += 1);
        }
        if text == Some(true) {
            out.push((modes, Row { path: p.clone(), key: (0, place, Reverse(0)), at: None, snippets: Vec::new(), path_hits: Vec::new() }));
        }
    }
    ((out, cut), seen)
}

/// The file `p`, with the path `shown`, is text as the runtime read it; else by its kind: markdown,
/// code, or included by a rule. The model asks nothing (FIND-63).
fn may_be_text(app: &App, p: &Path, shown: &str) -> bool {
    let find = app.docs.files().find();
    find.meta_of(p).map_or_else(|| is_md(p) || find.code().is_code(p) || find.rules().included(shown), |(_, text)| *text)
}

/// The path that a query and the rules match: a note of the notes repo as `notes/…` (FIND-18,
/// FIND-56).
fn shown_path(app: &App, p: &Path) -> String {
    match crate::core::app::info::repo_notes_outside(app).and_then(|d| p.strip_prefix(d).ok().map(Path::to_path_buf)) {
        Some(rel) => Path::new("notes").join(rel).display().to_string(),
        None => crate::core::app::info::rel(app, p),
    }
}

/// The files with matches in the text, the whole ID and the most hits first, in each mode that
/// takes the text of the file, at most `limit` in a mode; `text`: a mode must take the text, else
/// its files count for an ID (FIND-32, FIND-37, FIND-49, FIND-53, FIND-63). A file of `seen`,
/// whose path matches, has no row by text, also where a limit left it out by path: a file has one
/// row, so All shows it one time (FIND-54, FIND-61).
fn text_rows(app: &App, seen: &HashSet<PathBuf>, text: bool, limit: usize) -> ModeRows {
    let mut hits: Vec<&grep::Hit> = app.docs.files().find().text_hits().iter().filter(|h| !seen.contains(&h.path)).collect();
    hits.sort_by(|a, b| (!a.exact, Reverse(a.count), &a.path).cmp(&(!b.exact, Reverse(b.count), &b.path)));
    let (mut per_mode, mut cut) = ([0usize; 3], [false; 3]);
    let mut out = Vec::new();
    for h in hits {
        let (modes, full) = room(modes_of(app, &h.path, &shown_path(app, &h.path)), &per_mode, limit, text);
        full.iter().for_each(|&m| cut[m] = true);
        modes.iter().for_each(|&m| per_mode[m] += 1);
        if !modes.is_empty() {
            out.push((modes, Row { path: h.path.clone(), key: (1 + u8::from(!h.exact), 0, Reverse(h.count)), at: None, snippets: h.snippets.clone(), path_hits: Vec::new() }));
        }
    }
    (out, cut)
}

/// The title of a file and whether it is text: from the documents of the model, or as the
/// runtime read it once while the panel is open. None: the model asks for it.
fn find_meta(app: &App, p: &Path, w: &Wanted) -> Option<(String, bool)> {
    if let Some(note) = app.docs.files().notes().iter().find(|n| n.path == p) {
        return Some((note.title.clone(), true));
    }
    let known = app.docs.files().find().meta_of(p).cloned();
    if known.is_none() {
        w.borrow_mut().insert(p.to_path_buf());
    }
    known
}

/// The row with its title. A file that is not markdown has its name as the title; with a
/// match in its text it is text. None: the file is not text, or its title has not come.
fn find_item(app: &App, r: Row, w: &Wanted) -> Option<FindItem> {
    let md = r.path.extension().is_some_and(|e| e == "md");
    let (title, text) = match md || r.snippets.is_empty() {
        true => find_meta(app, &r.path, w)?,
        false => (r.path.file_name().unwrap_or_default().to_string_lossy().into_owned(), true),
    };
    (text || !r.snippets.is_empty()).then_some(FindItem { path: r.path, title, at: r.at, snippets: r.snippets, path_hits: r.path_hits })
}


