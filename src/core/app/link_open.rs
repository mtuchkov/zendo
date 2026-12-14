//! Open a link of the note or of the transcript under the root (docs/zendo/panes/links.md, ADR
//! 0031): the root gives the search of a link the texts at the cursor and where the user is, passes
//! its commands to the runtime, and opens what it tells: a file in a tab of the note pane, a key
//! that does what it did before (COMP-3, COMP-6).
use super::note_tabs::TabChange;
use super::{App, Cmd, Commands, Focus, Pass, Path, PathBuf, ViewMsg, cursor_map};
use crate::core::link_open::{CodeLine, Here, Msg as LinkOpenMsg, NoLink, Out as LinkOpenOut};

/// The agent session and the document on the screen now.
pub(super) fn here(app: &App) -> Here {
    (
        app.state.session,
        app.docs
            .library_view()
            .opening
            .or(app.docs.library_view().current)
            .cloned(),
    )
}

/// The checkout of the active agent session: its worktree, or the main checkout.
fn session_root(app: &App) -> PathBuf {
    app.docs
        .worktree_of(app.state.session)
        .map_or_else(|| app.cfg.root.clone(), |wt| app.cfg.root.join(wt))
}

/// Ask for the target of the link at the char of each text; `at` is the document of the texts and
/// the line of the first one. False when no text has a candidate there: nothing is asked (LINK-1,
/// LINK-8).
pub(super) fn ask_link(
    app: &mut App,
    cmds: &mut Commands,
    texts: &[(String, usize)],
    at: Option<(&Path, usize)>,
    or: NoLink,
) -> bool {
    let notes = crate::core::app::version::session_path(app, app.docs.library_view().notes_dir);
    let code = at
        .zip(texts.first())
        .and_then(|(at, (text, _))| code_line(app, at, text));
    let ask = LinkOpenMsg::Ask {
        texts: texts.to_vec(),
        doc: at.map(|(path, _)| path.to_path_buf()),
        checkout: session_root(app),
        notes,
        or,
        code,
    };
    link_open_msg(app, cmds, ask)
}

/// The line `line`, `text`, of the code file `path` for the search of a link, as the highlight
/// keeps it, while the document of the note pane is that file with that text at that line
/// (LINK-5).
fn code_line(app: &App, (path, line): (&Path, usize), text: &str) -> Option<CodeLine> {
    let d = app
        .docs
        .writer()
        .document()
        .filter(|d| d.path() == path && d.kept().is_code())?;
    let (run, line, hashes) = d
        .kept()
        .line_run(line)
        .filter(|_| d.kept().source().get(line).is_some_and(|(l, _)| l == text))?;
    Some(CodeLine {
        lang: run.lang,
        every: run.every,
        line,
        hashes,
    })
}

/// A message of the search of a link, while the user is where the root says. An answer of a
/// search that is not the latest, or that comes when the user went elsewhere, to another document,
/// tab or agent session, opens nothing (LINK-8, TICKET-1). True when a search of a link went.
pub(crate) fn link_open_msg(app: &mut App, cmds: &mut Commands, msg: LinkOpenMsg) -> bool {
    let mut asked = false;
    for out in app.link_open.update(msg, here(app)) {
        match out {
            LinkOpenOut::Cancel(replaced) => {
                cmds.push(Cmd::Cancel(crate::core::app::Task::Link, replaced))
            }
            // The link is the latest wish of the user: a step file that waits opens no more (A5R-11).
            LinkOpenOut::Asked => {
                asked = true;
                crate::core::app::steps::drop_step_read(app, cmds);
            }
            LinkOpenOut::Do(ask) => cmds.push(Cmd::LinkOpen(ask)),
            LinkOpenOut::File(path, line) => open_file(app, cmds, path, line),
            LinkOpenOut::Flash(text) => crate::core::app::info::flash(app, text),
            LinkOpenOut::NoLink(or) => no_link(app, cmds, or),
        }
    }
    asked
}

/// The file of a link opens at its line (LINK-2).
fn open_file(app: &mut App, cmds: &mut Commands, path: PathBuf, line: Option<u32>) {
    match line {
        Some(line) if crate::core::app::jumps::shows(app, &path) => {
            crate::core::app::note_tabs::leave_and_change(app, cmds, TabChange::Jump(line))
        }
        // The open document itself: it shows already; the keys go to it.
        None if crate::core::app::jumps::shows(app, &path) => app.focus = Focus::Note,
        line => crate::core::app::jumps::open_link(app, cmds, path, line),
    }
}

fn no_link(app: &mut App, cmds: &mut Commands, or: NoLink) {
    match or {
        NoLink::Nothing => {}
        NoLink::Write => crate::core::app::files::start_write(app, cmds, false),
        NoLink::Input => crate::core::app::transcript_keys::key_transcript(
            app,
            cmds,
            Some(crate::keys::TranscriptAct::Input),
        ),
        NoLink::Code { line, column } => drop(crate::core::app::code_nav::ask(
            app,
            cmds,
            crate::lsp::client::Kind::Definition,
            line,
            column,
        )),
    }
}

/// `enter` in read mode, or a ctrl-click there: the link under the read cursor (LINK-8). False
/// when no link is there.
pub(crate) fn open_link_at_reader(app: &mut App, cmds: &mut Commands, or: NoLink) -> bool {
    let Some((path, text, line, col)) = reader_at(app) else {
        return false;
    };
    // A link to a name in a rendered comment opens the definition of the name (FILES-122).
    // The link names no file: no search for a target goes (`[text](crate::Note)`).
    if let Some(column) = crate::core::app::code_nav::comments::name_link(app, line, &text, col) {
        return crate::core::app::code_nav::ask(
            app,
            cmds,
            crate::lsp::client::Kind::Definition,
            line,
            column,
        );
    }
    ask_link(app, cmds, &[(text, col)], Some((&path, line)), or)
}

/// The place of the read cursor in the source: the document, the text of the line, the line and
/// the char, from 0. None while the rows of the model are of another text.
pub(super) fn reader_at(app: &App) -> Option<(PathBuf, String, usize, usize)> {
    let note = crate::core::app::info::note(app)?;
    let src = crate::core::ui::doc_lines(app, Pass::Front, note);
    let shown = crate::core::app::fit::shown(app, Pass::Front);
    // The rows of the model must be of this document.
    if src.is_empty() || shown.rows.len() != src.len() {
        return None;
    }
    let (line, col) = cursor_map::shown_to_source_in(
        &shown.text,
        &shown.rows,
        (&shown.code, &shown.note),
        &src[..],
        app.docs.writer().view().cursor(),
    );
    Some((
        note.path.clone(),
        src.get(line).cloned().unwrap_or_default(),
        line,
        col,
    ))
}

/// A press with ctrl that did not move clicked the char at `x`, `y` of its region of `height`
/// rows; `rows`: in the transcript. The click opens the link under the cursor that it placed, and
/// it is no selection: nothing goes to the clipboard (LINK-1, LINK-9).
pub(crate) fn clicked(
    app: &mut App,
    cmds: &mut Commands,
    (x, y, height): (u16, u16, u16),
    rows: bool,
) {
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::View(ViewMsg::Unselect),
    );
    crate::core::app::files_apply::docs_msg(
        app,
        cmds,
        crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Unselect),
    );
    if rows {
        crate::core::app::events::agent_msg(
            app,
            cmds,
            crate::core::agent::Msg::View(ViewMsg::Click {
                y: usize::from(y),
                h: usize::from(height),
                x: usize::from(x),
            }),
        );
    }
    match crate::core::app::input::key_pane(app) {
        crate::keys::Pane::Read => crate::core::app::code_nav::click_read(app, cmds, x, y),
        crate::keys::Pane::Write => crate::core::app::code_nav::click_write(app, cmds, x, y),
        crate::keys::Pane::Transcript => open_link_at_transcript(app, cmds, NoLink::Nothing),
        _ => false,
    };
}

/// `ctrl-enter` in write mode: the link under the editor cursor (LINK-8).
pub(crate) fn open_link_at_editor(app: &mut App, cmds: &mut Commands) {
    // The float of a new note keeps its text: no link opens from it (LINK-13).
    if app.docs.writer().float().is_some() {
        return crate::core::app::info::flash(
            app,
            "links open from the note pane, not from the float",
        );
    }
    // A heading or a line of this document is in the text as it is now: the file has it before
    // the runtime looks for the target (JUMP-3).
    crate::core::app::files::save(app, cmds);
    let editor = app.docs.writer().editor();
    let text = editor.lines.get(editor.row).cloned().unwrap_or_default();
    let (row, col, doc) = (editor.row, editor.col, app.docs.writer().path().cloned());
    ask_link(
        app,
        cmds,
        &[(text, col)],
        doc.as_deref().map(|d| (d, row)),
        NoLink::Nothing,
    );
}

/// `enter` in the transcript, or a ctrl-click there: the link under its cursor. In a message of
/// the agent the source line comes first, as in read mode: it has the target of a markdown link
/// and the whole of a long address (LINK-1). A path that the wrap broke is found in the row
/// joined with the next or the previous row (ADR 0031). False when no link is there.
pub(crate) fn open_link_at_transcript(app: &mut App, cmds: &mut Commands, or: NoLink) -> bool {
    let transcript = app.agent.view().transcript();
    let ((row, col), rows) = (
        transcript.cursor(),
        app.agent.view().rows(app.agent.threads()),
    );
    let Some(here) = rows.text(row) else {
        return false;
    };
    let mut texts: Vec<(String, usize)> = rows.source_at((row, col)).into_iter().collect();
    texts.push((here.clone(), col));
    if let Some(next) = rows.text(row + 1) {
        texts.push((format!("{here}{}", next.trim_start()), col));
    }
    if let Some(prev) = row.checked_sub(1).and_then(|r| rows.text(r)) {
        let prev = prev.trim_end();
        texts.push((
            format!("{prev}{}", here.trim_start()),
            (col + prev.chars().count()).saturating_sub(lead(&here)),
        ));
    }
    ask_link(app, cmds, &texts, None, or)
}

/// The count of the spaces at the start of a row.
fn lead(s: &str) -> usize {
    s.chars().take_while(|c| c.is_whitespace()).count()
}
