//! Find (find.md, find-modes.md, find-background.md, find-regex.md): the panel, its modes and keys;
//! the worker searches off the UI thread (ADR 0017), and `find_list.rs` makes the lists.
use super::*;
use crate::docs::grep::{self, Hit, Out};
pub use find_list::FindMode;

#[path = "find_list.rs"]
mod find_list;

#[path = "find_msg.rs"]
mod find_msg;
pub use find_msg::{Msg as FindMsg, Out as FindOut};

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
    /// The files of the list whose title the model asked for.
    asked: std::collections::BTreeSet<PathBuf>,
}

impl Find {
    /// The panel opens or closes: the titles are read again the next time.
    fn forget_meta(&mut self) {
        self.meta.clear();
        self.asked.clear();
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
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Hold(crate::core::hold::Msg::Leave));
        let view = self.agent.cli.view;
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Terms(crate::core::terms::Msg::View(None)));
        let roots: Vec<PathBuf> = std::iter::once(self.cfg.root.clone()).chain(self.repo_notes_outside()).collect();
        let patterns = id_patterns(self);
        self.overlays.open(Overlay::Find);
        self.find_back = Some((self.focus, view));
        crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Find(FindMsg::Open { seed, patterns, roots }));
    }

    /// `esc`: the screen as it was under the panel (FIND-12).
    pub(crate) fn close_find(&mut self) {
        crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Find(FindMsg::Close));
    }

    /// A key in the find panel: the keys of `[list]`, then the field; `esc` is fixed (PANES-48).
    pub(crate) fn key_find(&mut self, k: KeyEvent) {
        let msg = match (k.code, self.keys.get::<crate::keys::ListAct>(&k)) {
            (KeyCode::Esc, _) => FindMsg::Close,
            (_, Some(crate::keys::ListAct::Open)) => return find_enter(self),
            (_, Some(crate::keys::ListAct::Down)) => FindMsg::Move { down: true },
            (_, Some(crate::keys::ListAct::Up)) => FindMsg::Move { down: false },
            (_, Some(crate::keys::ListAct::NextMode)) => FindMsg::Mode { back: false },
            (_, Some(crate::keys::ListAct::PrevMode)) => FindMsg::Mode { back: true },
            (_, Some(crate::keys::ListAct::Regex)) => FindMsg::Regex,
            _ if crate::app::field_keys::field_key(self, &k, crate::core::docs::FieldAt::Find) == Some(true) => FindMsg::Run,
            _ => return,
        };
        crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Find(msg));
    }

    /// `[.*]` or `alt-r`: the regular expression on or off (FIND-44).
    pub fn toggle_find_regex(&mut self) {
        crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Find(FindMsg::Regex));
    }

    /// After a key or a tick: the file in the note pane is the most recent file, unless the float,
    /// the preview of the tree or a session on the full screen shows (FIND-6).
    pub(crate) fn track_recent(&mut self) {
        let shows = !self.picker.open && self.docs.writer.float().is_none() && self.focus != Focus::Tree && self.agent.cli.view.is_none();
        let Some(path) = self.docs.files.current().cloned().filter(|_| shows) else { return };
        self.track_session_doc(&path);
        crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Find(FindMsg::Seen(path)));
    }

    /// The file is the most recent one, and the state keeps it (FIND-4).
    pub(crate) fn add_recent(&mut self, path: &Path) {
        let rel = self.rel(path);
        self.state.recent.retain(|o| o.path != rel);
        self.state.recent.insert(0, crate::setup::state::Opened { path: rel, at: self.now.local });
        self.state.recent.truncate(RECENT);
        crate::app::cmd::save_state(self);
    }

    /// A rename or a move in zendo keeps the place of the file in the recent files (FIND-8).
    pub(crate) fn rename_recent(&mut self, old: &str, new: &str) {
        for o in self.state.recent.iter_mut().filter(|o| o.path == old) {
            o.path = new.to_string();
        }
        crate::app::cmd::save_state(self);
    }
}

/// What the find panel tells the root: commands for the worker, the list and the preview, the
/// screen under it, the most recent file.
pub(crate) fn find_said(app: &mut App, out: FindOut) {
    match out {
        FindOut::Cmd(cmd) => app.out.push(Cmd::Find(cmd)),
        FindOut::List => app.make_find_list(),
        FindOut::Preview { ticket, path } => app.out.push(Cmd::FindPreview { ticket, path }),
        FindOut::Titles(paths) => app.out.push(Cmd::FindMeta { paths }),
        FindOut::Back => {
            let (focus, view) = app.find_back.take().unwrap_or((app.focus, None));
            app.focus = focus;
            crate::app::events::agent_msg(app, crate::core::agent::Msg::Terms(crate::core::terms::Msg::View(view)));
            app.overlays.close(Overlay::Find);
        }
        FindOut::Recent(path) => app.add_recent(&path),
    }
}

/// The forms of a requirement ID: the `tag_patterns` of `project-structure.toml` that compile,
/// or the default when none is left (FIND-34, FIND-35).
fn id_patterns(app: &App) -> Vec<regex::Regex> {
    let set = app.docs.files.structure().and_then(|s| s.project.tag_patterns.clone());
    let ok: Vec<regex::Regex> = set.into_iter().flatten().filter_map(|p| regex::Regex::new(&p).ok()).collect();
    if ok.is_empty() { find_msg::default_ids() } else { ok }
}

/// `enter`: open the selected file in the note pane at the line of the match (FIND-11); after
/// `?` in Notes mode, ask the agent about all notes (FIND-41).
fn find_enter(app: &mut App) {
    if let Some(q) = app.docs.files.find.query.strip_prefix('?').map(|q| q.trim().to_string()) {
        if app.docs.files.find.mode != FindMode::Notes {
            return;
        }
        app.close_find();
        crate::app::files_apply::docs_msg(app, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read)));
        crate::app::modes::picker_msg(app, crate::core::picker::Msg::Close);
        crate::app::events::agent_msg(app, crate::core::agent::Msg::View(crate::app::ViewMsg::Pin(ALL_KEY.to_string())));
        app.open_panel();
        return app.ask(q, ALL_KEY.into());
    }
    let Some(item) = app.docs.files.find.items.get(app.docs.files.find.sel).cloned() else { return };
    app.close_find();
    crate::app::events::agent_msg(app, crate::core::agent::Msg::Terms(crate::core::terms::Msg::View(None)));
    app.open_file(item.path);
    crate::app::files_apply::docs_msg(app, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read)));
    app.focus = Focus::Note;
    if let Some(line) = item.snippets.first().map(|s| s.line) {
        app.when_open(Place::Line(line));
    }
    app.track_recent();
}
