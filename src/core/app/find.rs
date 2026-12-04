//! Find (find.md, find-modes.md, find-background.md, find-regex.md): the panel, its modes and keys;
//! the worker searches off the UI thread (ADR 0017), and `find_list.rs` makes the lists.
use super::*;
use crate::docs::grep::{self, Hit, Out};
pub use find_list::FindMode;

#[path = "find_list.rs"]
pub(crate) mod find_list;

#[path = "find_msg.rs"]
pub(crate) mod find_msg;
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
    query: crate::text::field::Field,
    items: Vec<FindItem>,
    sel: usize,
    /// The file of the selected row, read for the preview; the last one shows while the next
    /// one comes.
    preview: Latest<Option<Note>>,
    /// The blocks of the body of the preview, with the rows around the match rendered: the view
    /// styles its window from them and renders no file (BUDGET-1).
    rows: Option<Box<crate::text::markdown::Kept>>,
    /// The file and the source line of the match whose preview the model asked for last.
    previewed: Option<(PathBuf, usize)>,
    /// The width and the height of the preview on the screen; none before the first fit.
    size: Option<(usize, usize)>,
    /// The file that zendo saw last in the note pane.
    seen: Option<PathBuf>,
    mode: FindMode,
    /// `[.*]`: the query is a regular expression (FIND-44); it stays from one open to the next.
    regex: bool,
    /// The regular expression does not compile (FIND-46).
    bad_regex: bool,
    /// The search in the text of the query runs (FIND-43).
    running: bool,
    /// The number of rows of each mode, in the order of `FindMode::ALL`.
    counts: [usize; 4],
    /// The marks of a match in a line, for the preview.
    mark: Option<regex::Regex>,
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
    pub fn query(&self) -> &crate::text::field::Field {
        &self.query
    }

    pub fn items(&self) -> &[FindItem] {
        &self.items
    }

    pub fn sel(&self) -> usize {
        self.sel
    }

    pub fn mode(&self) -> FindMode {
        self.mode
    }

    /// `[.*]` is on; the regular expression does not compile; the search runs.
    pub fn regex(&self) -> bool {
        self.regex
    }

    pub fn bad_regex(&self) -> bool {
        self.bad_regex
    }

    pub fn running(&self) -> bool {
        self.running
    }

    pub fn counts(&self) -> [usize; 4] {
        self.counts
    }

    pub fn mark(&self) -> Option<&regex::Regex> {
        self.mark.as_ref()
    }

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

    /// The blocks of the preview, and the source line that they were rendered around.
    pub fn preview_rows(&self) -> Option<(&crate::text::markdown::Kept, usize)> {
        self.rows.as_deref().zip(self.previewed.as_ref().map(|(_, line)| *line))
    }

    /// The size of the preview on the screen that the panel knows.
    pub(crate) fn preview_size(&self) -> Option<(usize, usize)> {
        self.size
    }

    /// The walk of the files of an open panel has not ended.
    pub(crate) fn walking(&self, open: bool) -> bool {
        open && self.files.is_none()
    }
}

/// `alt-/`, `/`: open the find panel in Docs mode, with the selected text as the query
/// (FIND-1, FIND-15, FIND-19, FIND-22, FIND-27).
pub fn open_find(app: &mut App, cmds: &mut Commands) {
    if app.overlays.has(Overlay::Find) {
        return;
    }
    track_recent(app, cmds);
    // The recent files can be gone: the look tells, and the list follows its answer.
    crate::core::app::files::look_now(app, cmds);
    let seed = crate::core::app::selection::find_seed(app);
    if app.docs.writer().mode() == Mode::Write {
        crate::core::app::files::save(app, cmds);
    }
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Hold(crate::core::hold::Msg::Leave));
    let view = app.agent.cli().view();
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::View(None)));
    let roots: Vec<PathBuf> = std::iter::once(app.cfg.root.clone()).chain(crate::core::app::info::repo_notes_outside(app)).collect();
    let patterns = id_patterns(app);
    app.overlays.update(overlays::Msg::Open(Overlay::Find));
    app.find_back = Some((app.focus, view));
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(FindMsg::Open { seed, patterns, roots }));
}

/// `esc`: the screen as it was under the panel (FIND-12).
pub(crate) fn close_find(app: &mut App, cmds: &mut Commands) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(FindMsg::Close));
}

/// A key in the find panel: the keys of `[list]`, then the field; `esc` is fixed (PANES-48).
pub(crate) fn key_find(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    let msg = match (k.code, app.keys.get::<crate::keys::ListAct>(&k)) {
        (KeyCode::Esc, _) => FindMsg::Close,
        (_, Some(crate::keys::ListAct::Open)) => return find_enter(app, cmds),
        (_, Some(crate::keys::ListAct::Down)) => FindMsg::Move { down: true },
        (_, Some(crate::keys::ListAct::Up)) => FindMsg::Move { down: false },
        (_, Some(crate::keys::ListAct::NextMode)) => FindMsg::Mode { back: false },
        (_, Some(crate::keys::ListAct::PrevMode)) => FindMsg::Mode { back: true },
        (_, Some(crate::keys::ListAct::Regex)) => FindMsg::Regex,
        _ if crate::core::app::field_keys::field_key(app, cmds, &k, crate::core::docs::FieldAt::Find) == Some(true) => FindMsg::Run,
        _ => return,
    };
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(msg));
}

/// `[.*]` or `alt-r`: the regular expression on or off (FIND-44).
pub fn toggle_find_regex(app: &mut App, cmds: &mut Commands) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(FindMsg::Regex));
}

/// After a key or a tick: the file in the note pane is the most recent file, unless the float,
/// the preview of the tree or a session on the full screen shows (FIND-6).
pub(crate) fn track_recent(app: &mut App, cmds: &mut Commands) {
    crate::core::app::note_tabs::sync_active_tab(app, cmds);
    let shows = !app.picker.open() && app.docs.writer().float().is_none() && app.focus != Focus::Tree && app.agent.cli().view().is_none();
    let Some(path) = app.docs.files().current().cloned().filter(|_| shows) else { return };
    crate::core::app::version::track_session_doc(app, cmds, &path);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(FindMsg::Seen(path)));
}

/// The file is the most recent one, and the state keeps it (FIND-4).
pub(crate) fn add_recent(app: &mut App, cmds: &mut Commands, path: &Path) {
    let rel = crate::core::app::info::rel(app, path);
    app.state.recent.retain(|o| o.path != rel);
    app.state.recent.insert(0, crate::setup::state::Opened { path: rel, at: app.now.local });
    app.state.recent.truncate(RECENT);
    crate::core::app::cmd::save_state(app, cmds);
}

/// A rename or a move in zendo keeps the place of the file in the recent files (FIND-8).
pub(crate) fn rename_recent(app: &mut App, cmds: &mut Commands, old: &str, new: &str) {
    for o in app.state.recent.iter_mut().filter(|o| o.path == old) {
        o.path = new.to_string();
    }
    crate::core::app::cmd::save_state(app, cmds);
}

/// The open panel knows the size of its preview on the screen, and asks for the preview again
/// when the size is another one (LAYOUT-3).
pub(crate) fn fit_preview(app: &mut App, cmds: &mut Commands) {
    if !app.overlays.has(Overlay::Find) {
        return;
    }
    let (width, height) = crate::core::ui::find_preview_size(app);
    if app.docs.files().find().preview_size() != Some((width, height)) {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(FindMsg::Fit { width, height }));
    }
}

/// What the find panel tells the root: commands for the worker, the list and the preview, the
/// screen under it, the most recent file.
pub(crate) fn find_said(app: &mut App, cmds: &mut Commands, out: FindOut) {
    match out {
        FindOut::Cmd(cmd) => cmds.push(Cmd::Find(cmd)),
        FindOut::List => crate::core::app::find::find_list::make_find_list(app, cmds),
        FindOut::Preview { ticket, path, line, size: (width, height) } => cmds.push(Cmd::FindPreview { ticket, path, line, width, height }),
        FindOut::Titles(paths) => cmds.push(Cmd::FindMeta { paths }),
        FindOut::Back => {
            let (focus, view) = app.find_back.take().unwrap_or((app.focus, None));
            app.focus = focus;
            crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::View(view)));
            app.overlays.update(overlays::Msg::Close(Overlay::Find));
        }
        FindOut::Recent(path) => add_recent(app, cmds, &path),
        // The caller of the field reads it (`field_key`).
        FindOut::Typed(_) => {}
    }
}

/// The forms of a requirement ID: the `tag_patterns` of `project-structure.toml` that compile,
/// or the default when none is left (FIND-34, FIND-35).
fn id_patterns(app: &App) -> Vec<regex::Regex> {
    let set = app.docs.files().structure().and_then(|s| s.project.tag_patterns.clone());
    let ok: Vec<regex::Regex> = set.into_iter().flatten().filter_map(|p| regex::Regex::new(&p).ok()).collect();
    if ok.is_empty() { find_msg::default_ids() } else { ok }
}

/// `enter`: open the selected file in the note pane at the line of the match (FIND-11); after
/// `?` in Notes mode, ask the agent about all notes (FIND-41).
fn find_enter(app: &mut App, cmds: &mut Commands) {
    if let Some(q) = app.docs.files().find().query.strip_prefix('?').map(|q| q.trim().to_string()) {
        if app.docs.files().find().mode != FindMode::Notes {
            return;
        }
        close_find(app, cmds);
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read)));
        crate::core::app::modes::picker_msg(app, cmds, crate::core::picker::Msg::Close);
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Pin(ALL_KEY.to_string())));
        crate::core::app::chat::open_panel(app, cmds);
        return crate::core::app::chat::ask(app, cmds, q, ALL_KEY.into());
    }
    let Some(item) = app.docs.files().find().items.get(app.docs.files().find().sel).cloned() else { return };
    close_find(app, cmds);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::View(None)));
    crate::core::app::files::open_file(app, cmds, item.path);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read)));
    app.focus = Focus::Note;
    if let Some(line) = item.snippets.first().map(|s| s.line) {
        crate::core::app::files::when_open(app, cmds, Place::Line(line));
    }
    track_recent(app, cmds);
}
