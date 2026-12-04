//! Open a link of the note or of the transcript (docs/zendo/panes/links.md, ADR 0031): the parser
//! gives the candidates at the cursor, the runtime tells the first whose target exists, and it
//! opens: a file in a tab of the note pane, a web address in the program of the system.
use super::note_tabs::TabChange;
use super::*;
use crate::docs::link_find::Opening;
use crate::text::link_ref::{Found, Target as Link, links_at};

/// What goes on where no target of a link is found: `enter` does what it did before (LINK-8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoLink {
    Nothing,
    /// `enter` in read mode starts write mode.
    Write,
    /// `enter` in the transcript goes back to the input.
    Input,
}

/// The candidates of the links at a cursor, and where their targets are (LINK-7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkAsk {
    /// The candidates of each text of the cursor, in the order of the texts.
    pub found: Vec<Vec<Found>>,
    /// The folders of a relative path, in order.
    pub dirs: Vec<PathBuf>,
    pub notes: PathBuf,
    /// The document of the text.
    pub doc: Option<PathBuf>,
}

/// Where the user is: the agent session and the document on the screen.
type Here = (usize, Option<PathBuf>);

/// The search of a link that waits for its answer: only the answer of the latest search counts,
/// and only while the user is where the search was asked (LINK-8, TICKET-1).
#[derive(Debug, Default)]
pub struct LinkWait {
    latest: Latest<Option<Here>>,
}

/// A message of the search that waits.
#[derive(Debug)]
pub enum WaitMsg {
    /// A search is asked for, here.
    Ask(Here),
    /// The answer of the search with this ticket came, and the user is here now.
    Answer(Ticket, Here),
}

/// What the search that waits tells.
#[derive(Debug, PartialEq, Eq)]
pub enum WaitOut {
    Ticket(Ticket),
    /// The answer counts: it is of the latest search, and the user did not go elsewhere.
    Counts(bool),
}

impl LinkWait {
    pub fn update(&mut self, msg: WaitMsg) -> WaitOut {
        match msg {
            WaitMsg::Ask(here) => {
                let (ticket, _) = self.latest.start();
                *self.latest.edit() = Some(here);
                WaitOut::Ticket(ticket)
            }
            WaitMsg::Answer(ticket, here) => {
                let asked = self.latest.value().clone();
                WaitOut::Counts(self.latest.resolve(ticket, None) && asked == Some(here))
            }
        }
    }
}

/// The agent session and the document on the screen now.
fn here(app: &App) -> Here {
    (app.state.session, app.docs.files().opening().or(app.docs.files().current()).cloned())
}

/// The checkout of the active agent session: its worktree, or the main checkout.
fn session_root(app: &App) -> PathBuf {
    app.docs.files().worktree_of(app.state.session).map_or_else(|| app.cfg.root.clone(), |wt| app.cfg.root.join(wt))
}

/// Ask for the target of the link at the char of each text; `doc` is the document of the texts.
/// False when no text has a candidate there: nothing is asked (LINK-1, LINK-8).
fn ask_link(app: &mut App, cmds: &mut Commands, texts: &[(String, usize)], doc: Option<&Path>, or: NoLink) -> bool {
    // A note link counts in markdown and in the transcript, not in code: `[[bin]]` of TOML.
    let notes_ok = doc.is_none_or(|d| d.extension().is_some_and(|e| e == "md"));
    let at = |(text, col): &(String, usize)| links_at(text, *col).into_iter().filter(|f| notes_ok || !matches!(f.target, Link::Note(_))).collect::<Vec<_>>();
    let found: Vec<Vec<Found>> = texts.iter().map(at).filter(|found| !found.is_empty()).collect();
    if found.is_empty() {
        return false;
    }
    let mut dirs: Vec<PathBuf> = doc.and_then(Path::parent).map(Path::to_path_buf).into_iter().collect();
    dirs.push(session_root(app));
    let notes = crate::core::app::version::session_path(app, &app.docs.files().store().dir);
    let WaitOut::Ticket(ticket) = app.link_wait.update(WaitMsg::Ask(here(app))) else { return false };
    cmds.push(Cmd::FindLink { ticket, or, ask: Box::new(LinkAsk { found, dirs, notes, doc: doc.map(Path::to_path_buf) }) });
    true
}

/// The answer of the runtime: what the link opens, or none where no target is there. An answer
/// of a search that is not the latest, or that comes when the user went elsewhere, to another
/// document, tab or agent session, changes nothing (LINK-8, TICKET-1).
pub(crate) fn link_found(app: &mut App, cmds: &mut Commands, ticket: Ticket, or: NoLink, opening: Option<Opening>) {
    if app.link_wait.update(WaitMsg::Answer(ticket, here(app))) != WaitOut::Counts(true) {
        return;
    }
    match opening {
        Some(Opening::File(p, Some(line))) if crate::core::app::jumps::shows(app, &p) => crate::core::app::note_tabs::leave_and_change(app, cmds, TabChange::Jump(line)),
        // The open document itself: it shows already; the keys go to it.
        Some(Opening::File(p, None)) if crate::core::app::jumps::shows(app, &p) => app.focus = Focus::Note,
        Some(Opening::File(p, line)) => crate::core::app::note_tabs::open_in_tab(app, cmds, p, line),
        Some(Opening::Url(url)) => cmds.push(Cmd::OpenOutside(url)),
        Some(Opening::Missing(target)) => crate::core::app::info::flash(app, format!("{target} is not found")),
        None => no_link(app, cmds, or),
    }
}

fn no_link(app: &mut App, cmds: &mut Commands, or: NoLink) {
    match or {
        NoLink::Nothing => {}
        NoLink::Write => crate::core::app::files::start_write(app, cmds, false),
        NoLink::Input => crate::core::app::transcript_keys::key_transcript(app, cmds, Some(crate::keys::TranscriptAct::Input)),
    }
}

/// The program of the system took the web address, or failed (LINK-12).
pub(crate) fn opened_outside(app: &mut App, target: &str, failure: Option<String>) {
    if let Some(error) = failure {
        crate::core::app::info::flash(app, format!("could not open {target}: {error}"));
    }
}

/// `enter` in read mode, or a ctrl-click there: the link under the read cursor (LINK-8). False
/// when no link is there.
pub(crate) fn open_link_at_reader(app: &mut App, cmds: &mut Commands, or: NoLink) -> bool {
    let Some(note) = crate::core::app::info::note(app) else { return false };
    let (lines, path) = (crate::core::ui::doc_lines(app, note).into_owned(), note.path.clone());
    let src: Vec<&str> = lines.iter().map(String::as_str).collect();
    let shown = crate::core::app::fit::shown(app);
    // The rows of the model must be of this document.
    if src.is_empty() || shown.rows.len() != src.len() {
        return false;
    }
    let (line, col) = cursor_map::shown_to_source_in(&shown.text, &shown.rows, &shown.code, &src, app.docs.writer().view().cursor());
    let text = src.get(line).copied().unwrap_or_default().to_string();
    ask_link(app, cmds, &[(text, col)], Some(&path), or)
}

/// The left button is up: the selection ends; a click with ctrl and no drag opens the link under
/// the cursor that the click placed (LINK-1, LINK-9). A drag with ctrl stays a free selection.
pub(crate) fn release_left(app: &mut App, cmds: &mut Commands, mods: KeyModifiers) {
    // Only a click that placed a cursor in the text of the note in read mode or in the
    // transcript: no button, tab, overlay or other pane.
    let in_text = |s: Selection| (s.region == Region::Note && crate::core::app::info::reads(app)) || app.pointer.rows();
    let ctrl = mods.contains(KeyModifiers::CONTROL) || app.pointer.ctrl();
    // A hand that moves one char on the row during the click still clicks (LINK-9).
    let Some(s) = app.pointer.sel().filter(|s| ctrl && !app.pointer.moved() && in_text(*s)) else { return crate::core::app::selection::end_selection(app, cmds, mods) };
    // A click, not a selection: nothing goes to the clipboard, and the link is the one of the
    // press.
    let rows = app.pointer.rows();
    app.pointer.update(PointerMsg::Clear);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(ViewMsg::Unselect));
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Unselect));
    if rows {
        let (y, x) = (s.anchor.1.saturating_sub(s.rect.y), s.anchor.0.saturating_sub(s.rect.x));
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(ViewMsg::Click { y: usize::from(y), h: usize::from(s.rect.height), x: usize::from(x) }));
    }
    match crate::core::app::input::key_pane(app) {
        crate::keys::Pane::Read => open_link_at_reader(app, cmds, NoLink::Nothing),
        crate::keys::Pane::Transcript => open_link_at_transcript(app, cmds, NoLink::Nothing),
        _ => false,
    };
}

/// `ctrl-enter` in write mode: the link under the editor cursor (LINK-8).
pub(crate) fn open_link_at_editor(app: &mut App, cmds: &mut Commands) {
    // The float of a new note keeps its text: no link opens from it (LINK-13).
    if app.docs.writer().float().is_some() {
        return crate::core::app::info::flash(app, "links open from the note pane, not from the float");
    }
    // A heading or a line of this document is in the text as it is now: the file has it before
    // the runtime looks for the target (JUMP-3).
    crate::core::app::files::save(app, cmds);
    let editor = app.docs.writer().editor();
    let text = editor.lines.get(editor.row).cloned().unwrap_or_default();
    let (col, doc) = (editor.col, app.docs.writer().path().cloned());
    ask_link(app, cmds, &[(text, col)], doc.as_deref(), NoLink::Nothing);
}

/// `enter` in the transcript, or a ctrl-click there: the link under its cursor. A path that the
/// wrap broke is found in the row joined with the next or the previous row (ADR 0031). False
/// when no link is there.
pub(crate) fn open_link_at_transcript(app: &mut App, cmds: &mut Commands, or: NoLink) -> bool {
    let transcript = app.agent.view().transcript();
    let ((row, col), rows) = (transcript.cursor(), transcript.rows());
    let Some(here) = rows.text(row) else { return false };
    let mut texts = vec![(here.clone(), col)];
    if let Some(next) = rows.text(row + 1) {
        texts.push((format!("{here}{}", next.trim_start()), col));
    }
    if let Some(prev) = row.checked_sub(1).and_then(|r| rows.text(r)) {
        let prev = prev.trim_end();
        texts.push((format!("{prev}{}", here.trim_start()), (col + prev.chars().count()).saturating_sub(lead(&here))));
    }
    ask_link(app, cmds, &texts, None, or)
}

/// The count of the spaces at the start of a row.
fn lead(s: &str) -> usize {
    s.chars().take_while(|c| c.is_whitespace()).count()
}
