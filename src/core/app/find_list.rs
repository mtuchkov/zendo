//! The lists of the find panel: the modes, the recent files, the matches by path and in the text,
//! and All as the merge of the other three (FIND-2, FIND-9, FIND-28 to FIND-31, FIND-42).
use super::*;
use crate::docs::find_member::{self, is_md};
use crate::docs::find_rules::Order;
use std::cmp::Reverse;

#[path = "find_dir.rs"]
mod dir;

/// What the find panel looks for (FIND-21).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FindMode {
    Notes,
    #[default]
    Docs,
    Code,
    /// The places of a search of code: only while code opened the panel (NAV-29, NAV-30).
    Symbols,
    All,
}

impl FindMode {
    /// The `tab` order of the modes that search the text, left to right in the mode row.
    pub const ALL: [FindMode; 4] = [FindMode::Notes, FindMode::Docs, FindMode::Code, FindMode::All];

    pub fn name(self) -> &'static str {
        match self {
            FindMode::Notes => "Notes",
            FindMode::Docs => "Docs",
            FindMode::Code => "Code",
            FindMode::Symbols => "Symbols",
            FindMode::All => "All",
        }
    }

    /// The next mode, round from All back to Notes; or the previous one.
    pub fn step(self, back: bool) -> Self {
        self.step_in(back, &Self::ALL)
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
pub(crate) fn make_find_list(app: &mut App, cmds: &mut Commands) {
    let listed = listed(app);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(listed));
}

/// The message of the lists of the query: the counts of every mode, the modes that a limit cut, the
/// rows of the active mode, the files whose titles they lack, and the file of the last row. In dir
/// the rows come in the order of the paths; in rank they sort here (FIND-61, FIND-62).
fn listed(app: &App) -> super::FindMsg {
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
    let last = mine.last().map(|r| r.path.clone());
    let items = mine.into_iter().filter_map(|r| find_item(app, r, &wanted)).collect::<Vec<_>>();
    let wanted = wanted.into_inner().into_iter().collect();
    super::FindMsg::Listed { counts, cut, items, wanted, last }
}

/// The files whose title the list lacks while it is made: the model asks for them.
type Wanted = std::cell::RefCell<std::collections::BTreeSet<PathBuf>>;

/// The notes folders: of the notes, and of the notes repo outside the repository (FIND-18, FIND-30).
pub(crate) fn notes_dirs(app: &App) -> Vec<PathBuf> {
    std::iter::once(app.cfg.notes_dir.clone()).chain(crate::core::app::info::repo_notes_outside(app)).collect()
}

/// The modes Notes, Docs and Code that take the file `p`, each with whether it takes its text too
/// (FIND-49, FIND-51 to FIND-53).
fn modes_of(app: &App, p: &Path) -> [Option<bool>; 3] {
    let find = app.docs.files().find();
    find.modes_of(p, &find.shown(p))
}

/// The modes of `modes` that take the file, split into those that still have room under the limit
/// `limit` and those that are full; `text`: only those that take its text. The rows of a file stay
/// one row: All shows it one time (FIND-54).
fn room(modes: [Option<bool>; 3], per_mode: &[usize; 3], limit: usize, text: bool) -> (Vec<usize>, Vec<usize>) {
    (0..3).filter(|&m| modes[m].is_some_and(|t| t || !text)).partition(|&m| per_mode[m] < limit)
}

/// The rows of rank of the query of the list, with the modes that show each: an empty query lists
/// the recent files, `?` nothing; a query of the text by path and by text, an ID or a tag by text
/// in each mode that has the file (FIND-20, FIND-32, FIND-53, FIND-61, FIND-72).
fn find_rows(app: &App, w: &Wanted) -> Rows {
    let find = app.docs.files().find();
    let rules = find.rules();
    let (rows, cut) = match find.searched() {
        None if find.blank() => return (recent_rows(app), [false; 3]),
        None => (Vec::new(), [false; 3]),
        Some(ask) => {
            // A file whose path matches is a match by path, also where a limit cut it (FIND-61).
            let (by_path, cut) = path_rows(app, w, rules.rank_by_path());
            let (by_text, more) = text_rows(app, ask.text(), rules.rank_by_text());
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
        let modes = modes_of(app, &p);
        let shown: Vec<FindMode> = (1..3).filter(|&m| modes[m].is_some()).map(|m| FindMode::ALL[m]).collect();
        modes.iter().any(Option::is_some).then(|| (shown.into_iter().chain([FindMode::All]).collect(), row(p, i, Some(at))))
    });
    let kept = |p: &Path| modes_of(app, p)[0].is_some();
    let notes = app.docs.files().notes().iter().enumerate().filter(|(_, n)| Some(&n.path) != open && kept(&n.path)).map(|(i, n)| (vec![FindMode::Notes], row(n.path.clone(), i, None)));
    recent.chain(notes).collect()
}

/// The place of each recent file, by its path: the state keeps a file of the repository from its
/// root, and a note of a notes repo outside it as its whole path (FIND-4, FIND-61).
fn recent_places(app: &App) -> std::collections::HashMap<PathBuf, usize> {
    app.state.recent.iter().enumerate().map(|(i, o)| (app.cfg.root.join(&o.path), i)).collect()
}

/// The matches by path: recent files first, then by path; the limit `limit` of each mode cuts after
/// this sort, and the modes that it cut are told (FIND-61, FIND-63). The model matched the paths
/// once for the query: the list reads no path again.
fn path_rows(app: &App, w: &Wanted, limit: usize) -> ModeRows {
    let find = app.docs.files().find();
    let places = recent_places(app);
    // The walk lists the files by path: the recent files first, by their place, then the others
    // in the order of the paths.
    let (mut recent, others): (Vec<_>, Vec<_>) = find.path_matches().map(|(p, m)| (places.get(p).copied().unwrap_or(RECENT), p, m)).partition(|(place, ..)| *place < RECENT);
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
        let text = if is_md(p) { Some(true) } else { find_meta(app, p, w).map(|(_, text)| text) };
        if text != Some(false) {
            modes.iter().for_each(|&m| per_mode[m] += 1);
        }
        if text == Some(true) {
            out.push((modes, Row { path: p.clone(), key: (0, place, Reverse(0)), at: None, snippets: Vec::new(), path_hits: Vec::new() }));
        }
    }
    (out, cut)
}

/// The files with matches in the text, in the order of rank that the model made once for the
/// query, in each mode that takes the text of the file, at most `limit` in a mode; `text`: a mode
/// must take the text, else its files count for an ID (FIND-32, FIND-37, FIND-49, FIND-53, FIND-63).
/// A file whose path matches has no row by text, also where a limit left it out by path: a file has
/// one row, so All shows it one time (FIND-54, FIND-61).
fn text_rows(app: &App, text: bool, limit: usize) -> ModeRows {
    let (mut per_mode, mut cut) = ([0usize; 3], [false; 3]);
    let mut out = Vec::new();
    let matches = app.docs.files().find().text_matches().filter(|(_, t)| !t.by_path);
    for (h, t) in matches {
        if cut.iter().all(|c| *c) {
            break;
        }
        let (modes, full) = room(t.modes, &per_mode, limit, text);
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

#[cfg(test)]
#[path = "find_list_tests.rs"]
mod tests;
