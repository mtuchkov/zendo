//! Find (find.md, find-modes.md, find-background.md, find-regex.md): the panel, its modes and keys;
//! the worker searches off the UI thread (ADR 0017), and `find_list.rs` makes the lists.
use super::*;
use crate::docs::grep::{self, Ask, Hit, Out};
pub use find_list::FindMode;

#[path = "find_list.rs"]
mod find_list;

/// The most recent files that zendo keeps for a repository.
pub(crate) const RECENT: usize = 50;

/// One row of the find panel.
#[derive(Clone, Debug)]
pub struct FindItem {
    pub path: PathBuf,
    pub title: String,
    /// When the user opened it, for a recent file.
    pub at: Option<chrono::DateTime<Local>>,
    /// The lines with a match in the text: the first one is where `enter` opens the file.
    pub snippets: Vec<grep::Snippet>,
}

#[derive(Default)]
pub struct Find {
    pub query: crate::text::field::Field,
    pub items: Vec<FindItem>,
    pub sel: usize,
    /// The file of the selected row, read for the preview; the last one shows while the next
    /// one comes.
    pub preview: Latest<Option<Note>>,
    /// The file whose preview the model asked for last.
    previewed: Option<PathBuf>,
    /// The file that zendo saw last in the note pane.
    pub(crate) seen: Option<PathBuf>,
    /// What the panel stands over: the focus and a session on the full screen (FIND-12).
    back: Option<(Focus, Option<usize>)>,
    pub mode: FindMode,
    /// `[.*]`: the query is a regular expression (FIND-44); it stays from one open to the next.
    pub regex: bool,
    /// The regular expression does not compile (FIND-46).
    pub bad_regex: bool,
    /// The search in the text of the query runs (FIND-43).
    pub running: bool,
    /// The number of rows of each mode, in the order of `FindMode::ALL`.
    pub counts: [usize; 4],
    /// The marks of a match in a line, for the preview.
    pub(crate) mark: Option<regex::Regex>,
    /// The files of the repository, walked when the panel opened (FIND-39); None until they come.
    files: Option<Vec<PathBuf>>,
    /// The matches in the text of the query.
    hits: Vec<Hit>,
    /// The number of the query; the worker drops older ones (FIND-40).
    seq: u64,
    /// The forms of a requirement ID: the tag patterns (FIND-34).
    id_patterns: Vec<regex::Regex>,
    /// Titles and the text test of files, read once while the panel is open.
    meta: std::collections::HashMap<PathBuf, (String, bool)>,
    /// The files of the list whose title the model does not know, and the ones it asked for.
    wanted: std::cell::RefCell<std::collections::BTreeSet<PathBuf>>,
    asked: std::collections::BTreeSet<PathBuf>,
}

impl Find {
    /// The panel opens or closes: the titles are read again the next time.
    fn forget_meta(&mut self) {
        self.meta.clear();
        self.asked.clear();
        self.wanted.borrow_mut().clear();
    }

    /// The number of the query whose search runs.
    pub(crate) fn searching(&self) -> Option<u64> {
        self.running.then_some(self.seq)
    }

    /// The file of the preview.
    pub fn preview(&self) -> Option<&Note> {
        self.preview.value().as_ref()
    }

    /// The walk of the files of an open panel has not ended.
    pub(crate) fn walking(&self, open: bool) -> bool {
        open && self.files.is_none()
    }
}

impl App {
    /// `alt-/`, `/`: open the find panel in Docs mode, with the selected text as the query
    /// (FIND-1, FIND-15, FIND-19, FIND-22, FIND-27).
    pub fn open_find(&mut self) {
        if self.overlays.has(Overlay::Find) {
            return;
        }
        self.track_recent();
        // The recent files can be gone: the look tells, and the list follows its answer.
        self.look_now();
        let seed = self.find_seed();
        if self.docs.writer.mode() == Mode::Write {
            self.save();
        }
        self.agent_msg(crate::core::agent::Msg::Hold(crate::core::hold::Msg::Leave));
        let view = self.agent.cli.view;
        self.agent_msg(crate::core::agent::Msg::Terms(crate::core::terms::Msg::View(None)));
        let f = &mut self.docs.files.find;
        f.back = Some((self.focus, view));
        f.query.set(&seed);
        f.mode = FindMode::Docs;
        (f.files, f.hits) = (None, Vec::new());
        f.forget_meta();
        let roots: Vec<PathBuf> = std::iter::once(self.cfg.root.clone()).chain(self.repo_notes_outside()).collect();
        self.out.push(Cmd::Find(FindCmd::Walk(roots)));
        self.docs.files.find.id_patterns = id_patterns(self);
        self.overlays.open(Overlay::Find);
        self.run_find();
    }

    /// `esc`: the screen as it was under the panel (FIND-12).
    pub(crate) fn close_find(&mut self) {
        let (focus, view) = self.docs.files.find.back.take().unwrap_or((self.focus, None));
        self.focus = focus;
        self.agent_msg(crate::core::agent::Msg::Terms(crate::core::terms::Msg::View(view)));
        self.overlays.close(Overlay::Find);
        let f = &mut self.docs.files.find;
        f.seq += 1;
        (f.files, f.hits, f.items, f.running) = (None, Vec::new(), Vec::new(), false);
        f.forget_meta();
        let stop = Cmd::Find(FindCmd::Stop { seq: f.seq });
        self.out.push(stop);
        self.load_preview();
    }

    /// A key in the find panel: the keys of `[list]`, then the field; `esc` is fixed (PANES-48).
    pub(crate) fn key_find(&mut self, k: KeyEvent) {
        match (k.code, self.keys.get::<crate::keys::ListAct>(&k)) {
            (KeyCode::Esc, _) => self.close_find(),
            (_, Some(crate::keys::ListAct::Open)) => find_enter(self),
            (_, Some(crate::keys::ListAct::Down)) => find_move(self, true),
            (_, Some(crate::keys::ListAct::Up)) => find_move(self, false),
            (_, Some(crate::keys::ListAct::NextMode)) => find_mode(self, false),
            (_, Some(crate::keys::ListAct::PrevMode)) => find_mode(self, true),
            (_, Some(crate::keys::ListAct::Regex)) => self.toggle_find_regex(),
            _ => {
                if self.field_key(&k, |a| Some(&mut a.docs.files.find.query)) == Some(true) {
                    self.run_find();
                }
            }
        }
    }

    /// `[.*]` or `alt-r`: the regular expression on or off (FIND-44).
    pub fn toggle_find_regex(&mut self) {
        self.docs.files.find.regex = !self.docs.files.find.regex;
        self.run_find();
    }

    /// The query changed: the search by path now, the search in the text on the worker (FIND-37).
    pub(crate) fn run_find(&mut self) {
        let ask = find_ask(self);
        let f = &mut self.docs.files.find;
        f.bad_regex = matches!(&ask, Some(Ask::Text { query, regex: true }) if regex::Regex::new(query).is_err());
        if f.bad_regex {
            // FIND-46: the list keeps the results of the last valid query.
            return;
        }
        f.seq += 1;
        f.hits.clear();
        f.mark = ask.as_ref().and_then(Ask::mark);
        f.running = ask.is_some();
        let seq = f.seq;
        f.sel = 0;
        self.out.push(Cmd::Find(match ask {
            Some(ask) => FindCmd::Search { seq, ask },
            None => FindCmd::Stop { seq },
        }));
        self.make_find_list();
    }

    /// After a key or a tick: the file in the note pane is the most recent file, unless the float,
    /// the preview of the tree or a session on the full screen shows (FIND-6).
    pub(crate) fn track_recent(&mut self) {
        let shows = !self.picker.open && self.docs.writer.float().is_none() && self.focus != Focus::Tree && self.agent.cli.view.is_none();
        let Some(path) = self.docs.files.current().cloned().filter(|_| shows) else { return };
        self.track_session_doc(&path);
        if self.docs.files.find.seen.as_ref() != Some(&path) {
            self.docs.files.find.seen = Some(path.clone());
            self.add_recent(&path);
        }
    }

    /// The file is the most recent one, and the state keeps it (FIND-4).
    pub(crate) fn add_recent(&mut self, path: &Path) {
        let rel = self.rel(path);
        self.state.recent.retain(|o| o.path != rel);
        self.state.recent.insert(0, crate::setup::state::Opened { path: rel, at: self.now.local });
        self.state.recent.truncate(RECENT);
        self.save_state();
    }

    /// A rename or a move in zendo keeps the place of the file in the recent files (FIND-8).
    pub(crate) fn rename_recent(&mut self, old: &str, new: &str) {
        for o in self.state.recent.iter_mut().filter(|o| o.path == old) {
            o.path = new.to_string();
        }
        self.save_state();
    }
}

/// The forms of a requirement ID: the `tag_patterns` of `project-structure.toml` that compile,
/// or the default when none is left (FIND-34, FIND-35).
fn id_patterns(app: &App) -> Vec<regex::Regex> {
    let set = app.docs.files.structure().and_then(|s| s.project.tag_patterns.clone());
    let ok: Vec<regex::Regex> = set.into_iter().flatten().filter_map(|p| regex::Regex::new(&p).ok()).collect();
    if ok.is_empty() { vec![regex::Regex::new(grep::DEFAULT_ID).expect("the default compiles")] } else { ok }
}

/// `tab`, `shift-tab`: the next or the previous mode; the query stays (FIND-21, FIND-24).
fn find_mode(app: &mut App, back: bool) {
    app.docs.files.find.mode = app.docs.files.find.mode.step(back);
    app.docs.files.find.sel = 0;
    app.make_find_list();
}

fn find_move(app: &mut App, down: bool) {
    let last = app.docs.files.find.items.len().saturating_sub(1);
    app.docs.files.find.sel = if down { (app.docs.files.find.sel + 1).min(last) } else { app.docs.files.find.sel.saturating_sub(1) };
    app.load_preview();
}

/// `enter`: open the selected file in the note pane at the line of the match (FIND-11); after
/// `?` in Notes mode, ask the agent about all notes (FIND-41).
fn find_enter(app: &mut App) {
    if let Some(q) = app.docs.files.find.query.strip_prefix('?').map(|q| q.trim().to_string()) {
        if app.docs.files.find.mode != FindMode::Notes {
            return;
        }
        app.close_find();
        app.docs.writer.set_mode(Mode::Read);
        app.picker_msg(crate::core::picker::Msg::Close);
        app.agent_msg(crate::core::agent::Msg::View(crate::app::ViewMsg::Pin(ALL_KEY.to_string())));
        app.open_panel();
        return app.ask(q, ALL_KEY.into());
    }
    let Some(item) = app.docs.files.find.items.get(app.docs.files.find.sel).cloned() else { return };
    app.close_find();
    app.agent_msg(crate::core::agent::Msg::Terms(crate::core::terms::Msg::View(None)));
    app.open_file(item.path);
    app.docs.writer.set_mode(Mode::Read);
    app.focus = Focus::Note;
    if let Some(line) = item.snippets.first().map(|s| s.line) {
        app.when_open(Place::Line(line));
    }
    app.track_recent();
}

/// What the worker looks for: nothing for an empty query and for `?` (FIND-41).
fn find_ask(app: &App) -> Option<Ask> {
    let q = app.docs.files.find.query.trim();
    // A query across lines is text, also when it starts with `#` or `?` (FIND-20).
    if q.contains(crate::docs::search::NEW_LINE) {
        return Some(Ask::Lines(q.to_string()));
    }
    match q.chars().next()? {
        '?' => None,
        '#' => {
            let w = q[1..].trim().to_string();
            // The patterns that the whole word matches: the word has the form of their IDs.
            let whole = |p: &&regex::Regex| p.find(&w).is_some_and(|m| m.start() == 0 && m.end() == w.len());
            let patterns: Vec<regex::Regex> = app.docs.files.find.id_patterns.iter().filter(whole).cloned().collect();
            (!w.is_empty()).then(|| if patterns.is_empty() { Ask::Tag(w.clone()) } else { Ask::Id { word: w.clone(), patterns } })
        }
        _ => Some(Ask::Text { query: q.to_string(), regex: app.docs.files.find.regex }),
    }
}
