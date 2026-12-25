//! Open a link of the note or of the transcript under the root (docs/zendo/panes/links.md, ADR
//! 0031): the root gives the search of a link the texts at the cursor and where the user is, passes
//! its commands to the runtime, and opens what it tells: a file in a tab of the note pane, a key
//! that does what it did before (COMP-3, COMP-6).
use super::note_tabs::TabChange;
use super::{App, Cmd, Commands, Focus, Pass, Path, PathBuf, SafeCmd, ViewMsg};
use crate::core::app::code_nav::comments;
use crate::core::app::{
    Task, code_nav, events, files, files_apply, fit, info, input, jumps, note_tabs, steps,
    transcript_keys, version,
};
use crate::core::shared::link_ask::{CodeLine, NoLink};
use crate::core::shared::lsp::client;
use crate::core::{agent, docs, ui};
use crate::keys::{Pane, TranscriptAct};

/// The agent session and the document on the screen now.
pub(super) fn here(app: &App) -> (usize, Option<PathBuf>) {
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
    let notes = version::session_path(app, app.docs.library_view().notes_dir);
    let code = at
        .zip(texts.first())
        .and_then(|(at, (text, _))| code_line(app, at, text));
    let doc = at.map(|(path, _)| path.to_path_buf());
    let place = (session_root(app), notes);
    let ask = docs::Msg::link_ask(texts.to_vec(), doc, place, or, code, here(app));
    link_open_msg(app, cmds, ask)
}

/// The line `line`, `text`, of the code file `path` for the search of a link, as the highlight
/// keeps it, while the document of the note pane is that file with that text at that line
/// (LINK-5).
fn code_line(app: &App, (path, line): (&Path, usize), text: &str) -> Option<CodeLine> {
    let run = app.docs.code_line_run((path, line), text)?;
    Some(CodeLine {
        lang: run.lang,
        every: run.every,
        line: run.line,
        hashes: run.hashes,
    })
}

/// An answer of the runtime to the search of a link, while the user is in the active agent
/// session: the docs group holds the search and knows the document on the screen, so an answer of
/// a search that is not the latest, or that comes when the user went elsewhere, to another
/// document, tab or agent session, opens nothing (LINK-8, TICKET-1, D-S6-1).
pub(in crate::core) fn link_news(app: &mut App, cmds: &mut Commands, news: docs::News) {
    let msg = docs::Msg::news_here(news, here(app));
    link_open_msg(app, cmds, msg);
}

/// A message of the search of a link to the docs group. True when a search of a link went.
fn link_open_msg(app: &mut App, cmds: &mut Commands, msg: docs::Msg) -> bool {
    let outs = app.docs.update(msg, app.now);
    let asked = outs.iter().any(|out| matches!(out, docs::Out::LinkAsked));
    outs.into_iter()
        .for_each(|out| files_apply::docs_said(app, cmds, out));
    asked
}

/// What the search of a link tells the root (COMP-3).
pub(in crate::core) fn link_said(app: &mut App, cmds: &mut Commands, out: docs::Out) {
    match out {
        docs::Out::LinkCancel(replaced) => {
            cmds.push(Cmd::Safe(SafeCmd::Cancel(Task::Link, replaced)))
        }
        // The link is the latest wish of the user: a step file that waits opens no more (A5R-11).
        docs::Out::LinkAsked => steps::drop_step_read(app, cmds),
        docs::Out::LinkFile(path, line) => open_file(app, cmds, path, line),
        docs::Out::NoLink(or) => no_link(app, cmds, or),
        out => files_apply::docs_said(app, cmds, out),
    }
}

/// The file of a link opens at its line (LINK-2).
fn open_file(app: &mut App, cmds: &mut Commands, path: PathBuf, line: Option<u32>) {
    match line {
        Some(line) if jumps::shows(app, &path) => {
            note_tabs::leave_and_change(app, cmds, TabChange::Jump(line))
        }
        // The open document itself: it shows already; the keys go to it.
        None if jumps::shows(app, &path) => app.focus = Focus::Note,
        line => jumps::open_link(app, cmds, path, line),
    }
}

fn no_link(app: &mut App, cmds: &mut Commands, or: NoLink) {
    match or {
        NoLink::Nothing => {}
        NoLink::Write => files::start_write(app, cmds, false),
        NoLink::Input => {
            transcript_keys::key_transcript(app, cmds, Some(TranscriptAct::Input), None)
        }
        NoLink::Code { line, column } => drop(code_nav::ask(
            app,
            cmds,
            client::Kind::Definition,
            line,
            column,
        )),
    }
}

/// `enter` in read mode, or a ctrl-click there: the link under the read cursor (LINK-8). False
/// when no link is there.
pub(in crate::core) fn open_link_at_reader(app: &mut App, cmds: &mut Commands, or: NoLink) -> bool {
    let Some((path, text, line, col)) = reader_at(app) else {
        return false;
    };
    // A link to a name in a rendered comment opens the definition of the name (FILES-122).
    // The link names no file: no search for a target goes (`[text](crate::Note)`).
    if let Some(column) = comments::name_link(app, line, &text, col) {
        return code_nav::ask(app, cmds, client::Kind::Definition, line, column);
    }
    ask_link(app, cmds, &[(text, col)], Some((&path, line)), or)
}

/// The place of the read cursor in the source: the document, the text of the line, the line and
/// the char, from 0. None while the rows of the model are of another text.
pub(super) fn reader_at(app: &App) -> Option<(PathBuf, String, usize, usize)> {
    let note = info::note_facts(app)?;
    let src = ui::doc_lines(app, &note);
    let key = fit::shown_key(app, Pass::Front);
    // The rows of the model must be of this document.
    if src.is_empty() || app.docs.read_line_count(key) != src.len() {
        return None;
    }
    let (line, col) = app.docs.read_to_source(key, &src, app.docs.read_cursor());
    Some((
        note.path.to_path_buf(),
        src.get(line).cloned().unwrap_or_default(),
        line,
        col,
    ))
}

/// A press with ctrl that did not move clicked the char at `x`, `y` of its region of `height`
/// rows; `rows`: in the transcript. The click opens the link under the cursor that it placed, and
/// it is no selection: nothing goes to the clipboard (LINK-1, LINK-9).
pub(in crate::core) fn clicked(
    app: &mut App,
    cmds: &mut Commands,
    (x, y, height): (u16, u16, u16),
    rows: bool,
) {
    events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Unselect));
    files_apply::docs_msg(app, cmds, docs::Msg::read_unselect());
    if rows {
        events::agent_msg(
            app,
            cmds,
            agent::Msg::View(ViewMsg::Click {
                y: usize::from(y),
                h: usize::from(height),
                x: usize::from(x),
            }),
        );
    }
    match input::key_pane(app) {
        Pane::Read => code_nav::click_read(app, cmds, x, y),
        Pane::Write => code_nav::click_write(app, cmds, x, y),
        Pane::Transcript => open_link_at_transcript(app, cmds, NoLink::Nothing),
        _ => false,
    };
}

/// `ctrl-enter` in write mode: the link under the editor cursor (LINK-8).
pub(in crate::core) fn open_link_at_editor(app: &mut App, cmds: &mut Commands) {
    // The float of a new note keeps its text: no link opens from it (LINK-13).
    if app.docs.float_open() {
        return info::flash(app, "links open from the note pane, not from the float");
    }
    // A heading or a line of this document is in the text as it is now: the file has it before
    // the runtime looks for the target (JUMP-3).
    files::save(app, cmds);
    let (row, col) = app.docs.edit_cursor();
    let text = app.docs.edit_line(row).unwrap_or_default().to_string();
    let doc = app.docs.edit_path().cloned();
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
pub(in crate::core) fn open_link_at_transcript(
    app: &mut App,
    cmds: &mut Commands,
    or: NoLink,
) -> bool {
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
