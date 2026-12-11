//! The lists of the find panel: the modes, the recent files, the matches by path and in the text,
//! and All as the merge of the other three (FIND-2, FIND-9, FIND-28 to FIND-31, FIND-42).
use super::*;
use std::cmp::Reverse;

/// The most files that a mode lists by their path.
const BY_PATH: usize = 50;
/// The most files that a mode lists by their text.
const BY_TEXT: usize = 200;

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
}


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
    let wanted = Wanted::default();
    let rows = find_rows(app, &wanted);
    let counts = FindMode::ALL.map(|m| rows.iter().filter(|(ms, _)| ms.contains(&m)).count());
    let mode = app.docs.files().find().mode();
    let mut mine: Vec<Row> = rows.into_iter().filter(|(ms, _)| ms.contains(&mode)).map(|(_, r)| r).collect();
    mine.sort_by(|a, b| (a.key, &a.path).cmp(&(b.key, &b.path)));
    let items = mine.into_iter().filter_map(|r| find_item(app, r, &wanted)).collect::<Vec<_>>();
    let wanted = wanted.into_inner().into_iter().collect();
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(super::FindMsg::Listed { counts, items, wanted }));
}

/// The files whose title the list lacks while it is made: the model asks for them.
type Wanted = std::cell::RefCell<std::collections::BTreeSet<PathBuf>>;

/// Notes, Docs or Code: the kind of a file. A note is a markdown file of a notes folder, so a file
/// of code there is code (FIND-28 to FIND-30, FIND-49).
fn find_kind(app: &App, p: &Path) -> FindMode {
    if p.extension().is_none_or(|e| e != "md") {
        return FindMode::Code;
    }
    let mut notes = std::iter::once(app.cfg.notes_dir.clone()).chain(crate::core::app::info::repo_notes_outside(app));
    if notes.any(|d| p.starts_with(&d)) { FindMode::Notes } else { FindMode::Docs }
}

/// Every row, with the modes that show it.
fn find_rows(app: &App, w: &Wanted) -> Vec<(Vec<FindMode>, Row)> {
    let q = app.docs.files().find().query().trim();
    let rows = match q.chars().next() {
        None => return recent_rows(app),
        Some('?') => Vec::new(),
        Some('#') => text_rows(app, &[]),
        Some(_) => {
            let by_path = path_rows(app, q, w);
            let seen: Vec<PathBuf> = by_path.iter().map(|(_, r)| r.path.clone()).collect();
            by_path.into_iter().chain(text_rows(app, &seen)).collect()
        }
    };
    rows.into_iter().map(|(k, r)| (vec![k, FindMode::All], r)).collect()
}

/// For an empty query: the notes by age in Notes; the recent files of their kind in the other
/// modes; never the open file, nor a file that is gone (FIND-2, FIND-7, FIND-30, FIND-31).
fn recent_rows(app: &App) -> Vec<(Vec<FindMode>, Row)> {
    let open = app.docs.files().current();
    let row = |path: PathBuf, i: usize, at| Row { path, key: (0, i, Reverse(0)), at, snippets: Vec::new() };
    let recent = app.state.recent.iter().enumerate().map(|(i, o)| (app.cfg.root.join(&o.path), i, o.at));
    let recent = recent.filter(|(p, _, _)| Some(p) != open && app.docs.files().is_there(p)).map(|(p, i, at)| {
        let kind = find_kind(app, &p);
        let modes = if kind == FindMode::Notes { vec![FindMode::All] } else { vec![kind, FindMode::All] };
        (modes, row(p, i, Some(at)))
    });
    let notes = app.docs.files().notes().iter().enumerate().filter(|(_, n)| Some(&n.path) != open).map(|(i, n)| (vec![FindMode::Notes], row(n.path.clone(), i, None)));
    recent.chain(notes).collect()
}

/// The files whose path has every word, or matches the expression; recent files first, then by
/// path; the limit of each mode cuts after this sort (FIND-9, FIND-45, FIND-61).
fn path_rows(app: &App, q: &str, w: &Wanted) -> Vec<(FindMode, Row)> {
    let Some(files) = app.docs.files().find().files() else { return Vec::new() };
    let re = app.docs.files().find().regex().then(|| regex::RegexBuilder::new(q).case_insensitive(true).build().ok()).flatten();
    let words: Vec<String> = q.to_lowercase().split_whitespace().map(str::to_string).collect();
    let hit = |p: &str| re.as_ref().map_or_else(|| words.iter().all(|w| p.to_lowercase().contains(w.as_str())), |r| r.is_match(p));
    let recent: std::collections::HashMap<&str, usize> = app.state.recent.iter().enumerate().map(|(i, o)| (o.path.as_str(), i)).collect();
    let mut found: Vec<(usize, &PathBuf)> =
        files.iter().map(|p| (shown_path(app, p), p)).filter(|(s, _)| hit(s)).map(|(s, p)| (recent.get(s.as_str()).copied().unwrap_or(RECENT), p)).collect();
    // The walk lists the files by path, so a stable sort by the place in the recent files keeps
    // the order of the paths among equals.
    found.sort_by_key(|(place, _)| *place);
    let mut per_kind = [0usize; 3];
    let mut out = Vec::new();
    for (place, p) in found {
        let kind = find_kind(app, p);
        let n = &mut per_kind[kind as usize];
        if *n >= BY_PATH {
            continue;
        }
        // A code file shows when it is text. One that the model does not know yet has a
        // place in the count, and its row comes with the answer of the runtime; only the files
        // within the limit ask for it.
        let text = if kind == FindMode::Code { find_meta(app, p, w).map(|(_, text)| text) } else { Some(true) };
        *n += usize::from(text != Some(false));
        if text == Some(true) {
            out.push((kind, Row { path: p.clone(), key: (0, place, Reverse(0)), at: None, snippets: Vec::new() }));
        }
    }
    out
}

/// The path that a query matches: a note of the notes repo as `notes/…` (FIND-18).
fn shown_path(app: &App, p: &Path) -> String {
    match crate::core::app::info::repo_notes_outside(app).and_then(|d| p.strip_prefix(d).ok().map(Path::to_path_buf)) {
        Some(rel) => Path::new("notes").join(rel).display().to_string(),
        None => crate::core::app::info::rel(app, p),
    }
}

/// The files with matches in the text, the whole ID and the most hits first (FIND-32, FIND-37).
fn text_rows(app: &App, seen: &[PathBuf]) -> Vec<(FindMode, Row)> {
    let mut hits: Vec<&grep::Hit> = app.docs.files().find().text_hits().iter().filter(|h| !seen.contains(&h.path)).collect();
    hits.sort_by(|a, b| (!a.exact, Reverse(a.count), &a.path).cmp(&(!b.exact, Reverse(b.count), &b.path)));
    let mut per_kind = [0usize; 3];
    let mut out = Vec::new();
    for h in hits {
        let kind = find_kind(app, &h.path);
        let n = &mut per_kind[kind as usize];
        if *n < BY_TEXT {
            *n += 1;
            out.push((kind, Row { path: h.path.clone(), key: (1 + u8::from(!h.exact), 0, Reverse(h.count)), at: None, snippets: h.snippets.clone() }));
        }
    }
    out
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
    (text || !r.snippets.is_empty()).then_some(FindItem { path: r.path, title, at: r.at, snippets: r.snippets })
}


