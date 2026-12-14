//! The navigation history of the agent session (docs/zendo/panes/history.md) and the jumps inside a
//! document (docs/zendo/panes/jumps.md): a link, a jump, a place of code navigation and an open
//! from the file tree, find or the notes list are moves of the history; back and forward walk it,
//! and a back button at the line where the last move landed leads back.
use super::note_tabs::{tabs, tabs_msg};
use super::{App, Commands, Focus, Pass, Path, PathBuf, Place, Pointed, Target};
use crate::core::tabs::{Out as TabsOut, SessionMsg as TabsMsg};
use crate::setup::state::LastDoc;

/// The key of the document that the note pane shows.
fn open_key(app: &App) -> Option<String> {
    app.docs
        .library_view()
        .current
        .map(|c| crate::core::app::version::doc_key(app, c))
}

/// The note pane shows the document `p`, in any version.
pub(crate) fn shows(app: &App, p: &Path) -> bool {
    open_key(app).is_some_and(|key| key == crate::core::app::version::doc_key(app, p))
}

/// The place of the read cursor in the open document: the place that a move leaves (HIST-2).
pub(crate) fn here(app: &App) -> Option<LastDoc> {
    let path = open_key(app)?;
    let (view, open) = (app.docs.writer().view(), app.docs.library_view().current);
    // The place is in the text: it leads to the same line at each width (DOC-4).
    let text = view
        .at()
        .filter(|at| Some(&at.doc) == open && !at.in_head.0)
        .map(|at| at.cursor);
    Some(LastDoc {
        path,
        scroll: view.scroll(),
        row: view.row(),
        col: view.col(),
        text,
    })
}

/// The place of the char `column` of the line `line`, both from 0, of the document `doc`.
fn place_at(doc: String, line: usize, column: usize) -> LastDoc {
    LastDoc {
        path: doc,
        text: Some((line, column)),
        ..LastDoc::default()
    }
}

/// A move from the place `from` to the place `to`; the back button stands at the line `landed`.
/// The state keeps the history with the tabs (HIST-2, HIST-6).
fn moved(
    app: &mut App,
    cmds: &mut Commands,
    from: Option<LastDoc>,
    to: LastDoc,
    landed: Option<u32>,
) {
    tabs_msg(app, cmds, TabsMsg::Move { from, to, landed });
    crate::core::app::cmd::save_state(app, cmds);
}

/// A link to the line `line`, from 1, of the open document: the cursor goes there (JUMP-1).
pub(super) fn jump_in_doc(app: &mut App, cmds: &mut Commands, line: u32) {
    jump_to(
        app,
        cmds,
        Place::LinkLine(line.saturating_sub(1) as usize),
        line,
        0,
    );
}

/// A jump to `place` of the open document, on the line `line` from 1 and the char `column` from 0:
/// a move of the history, whose button stands at that line (JUMP-1, NAV-2, HIST-2).
pub(super) fn jump_to(app: &mut App, cmds: &mut Commands, place: Place, line: u32, column: usize) {
    let Some(from) = here(app) else { return };
    let lines = crate::core::app::fit::shown(app, Pass::Front)
        .rows
        .len()
        .max(1) as u32;
    crate::core::app::files::when_open(app, cmds, place);
    app.focus = Focus::Note;
    // A line past the end jumped to the last line: the button stands there.
    let line = line.min(lines).max(1);
    let to = place_at(from.path.clone(), line as usize - 1, column);
    moved(app, cmds, Some(from), to, Some(line));
}

/// A place of a name in another document: it opens in its tab with the cursor on the name, a move
/// of the history (NAV-2, NAV-3, HIST-2).
pub(super) fn open_name(
    app: &mut App,
    cmds: &mut Commands,
    path: PathBuf,
    line: usize,
    column: usize,
) {
    let (from, doc) = (here(app), crate::core::app::version::doc_key(app, &path));
    crate::core::app::note_tabs::open_in_tab(app, cmds, path, None);
    crate::core::app::files::when_open(app, cmds, Place::Name { line, column });
    moved(
        app,
        cmds,
        from,
        place_at(doc, line, column),
        Some(line as u32 + 1),
    );
}

/// A link opens another document in its tab, at the line `line` from 1 if it names one: a move of
/// the history (LINK-2, HIST-2).
pub(crate) fn open_link(app: &mut App, cmds: &mut Commands, path: PathBuf, line: Option<u32>) {
    let (from, doc) = (here(app), crate::core::app::version::doc_key(app, &path));
    crate::core::app::note_tabs::open_in_tab(app, cmds, path, line);
    // Without a line the tab shows the document at its place: the place of its tab.
    let tab = tabs(app)
        .and_then(|t| t.active())
        .filter(|d| d.path == doc)
        .cloned();
    let to = line
        .map(|l| place_at(doc.clone(), l.saturating_sub(1) as usize, 0))
        .or(tab)
        .unwrap_or(LastDoc {
            path: doc,
            ..LastDoc::default()
        });
    let landed = line.or_else(|| to.text.map(|(l, _)| l as u32 + 1));
    moved(app, cmds, from, to, landed);
}

/// The file tree, find or the notes list opened the document `path` after the place `from`, at the
/// source line `line` from 0 if one is known: a move of the history; the document that showed
/// already is none (HIST-2).
pub(crate) fn opened(
    app: &mut App,
    cmds: &mut Commands,
    from: Option<LastDoc>,
    path: &Path,
    line: Option<usize>,
) {
    let doc = crate::core::app::version::doc_key(app, path);
    if from.as_ref().is_some_and(|f| f.path == doc) && line.is_none() {
        return;
    }
    let to = line.map_or_else(
        || LastDoc {
            path: doc.clone(),
            ..LastDoc::default()
        },
        |l| place_at(doc.clone(), l, 0),
    );
    moved(app, cmds, from, to, line.map(|l| l as u32 + 1));
}

/// The line where the last move into the open document landed, while that place is the current
/// one of the history: its back button shows (JUMP-1).
pub fn landing(app: &App) -> Option<u32> {
    tabs(app)?.history().landing(&open_key(app)?)
}

/// The documents of the history that the last look did not find, in the checkout of the session
/// (HIST-7).
fn gone(app: &App) -> std::collections::BTreeSet<String> {
    let Some(t) = tabs(app) else {
        return Default::default();
    };
    let missing = |p: &&String| {
        !app.docs.is_there(&crate::core::app::version::session_path(
            app,
            &app.cfg.root.join(p.as_str()),
        ))
    };
    t.history()
        .places()
        .0
        .iter()
        .map(|v| &v.place.path)
        .filter(missing)
        .cloned()
        .collect()
}

/// `read.jump_back` (`forward` false), a click on the back button, or `read.jump_forward`: the tab
/// of the place before or after is active, or opens again, with the cursor and the first row where
/// they were (HIST-3, JUMP-2, NAV-3). A document that is gone is skipped, and the flash line says
/// so (HIST-7). False when there is no such place.
pub(crate) fn go(app: &mut App, cmds: &mut Commands, forward: bool) -> bool {
    let (here, gone) = (here(app), gone(app));
    let TabsOut::Went(went) = tabs_msg(
        app,
        cmds,
        TabsMsg::Go {
            forward,
            here,
            gone,
        },
    ) else {
        return false;
    };
    if !went.gone.is_empty() {
        crate::core::app::info::flash(
            app,
            format!(
                "{} is gone: {} skips it",
                went.gone.join(", "),
                if forward { "forward" } else { "back" }
            ),
        );
    }
    let Some(to) = went.to.map(|v| v.place) else {
        return false;
    };
    let path = crate::core::app::version::session_path(app, &app.cfg.root.join(&to.path));
    if !shows(app, &path) {
        crate::core::app::note_tabs::open_in_tab(app, cmds, path, None);
    }
    crate::core::app::files::when_open(
        app,
        cmds,
        Place::At {
            scroll: to.scroll,
            row: to.row,
            col: to.col,
            text: to.text,
        },
    );
    app.focus = Focus::Note;
    crate::core::app::cmd::save_state(app, cmds);
    true
}

/// A press on the back button (JUMP-2). True when it hit the button. The float over the screen
/// takes the press.
pub(crate) fn click_back(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    let on = p.on(&Target::JumpBack)
        && crate::core::app::info::reads(app, Pass::Front)
        && app.docs.writer().float().is_none();
    on && go(app, cmds, false)
}
