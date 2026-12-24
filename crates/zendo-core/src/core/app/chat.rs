//! The chat: the agent, threads, questions, answers to proposals, attachments.
use super::{
    ALL_KEY, App, Attachment, Commands, Focus, NEW_KEY, Pass, Path, PathBuf, Question, SESSIONS,
    TabMsg, Thread,
};
use crate::core::agent::terms_io;
use crate::core::app::chip_keys::tools;
use crate::core::app::{
    ViewMsg, cli, docs_calls, events, field_keys, files, files_apply, find, float, info, library,
    modes, side_info, steps, terminal,
};
use crate::core::docs::editor;
use crate::core::screen::look;
use crate::core::{agent, docs};
use crate::keys::Pane;
use crate::text::zendo_dir;
use std::collections::BTreeMap;

/// The agent starts when it does not run: each call goes through `update`, also while it runs, and
/// the link drops the start then (ZENDO-2).
pub fn ensure_agent(app: &mut App, cmds: &mut Commands) {
    start_with(app, cmds, agent::Msg::start_agent);
}

/// The agent starts where no light model answers (NAMES-16).
pub(in crate::core) fn ensure_agent_without_api(app: &mut App, cmds: &mut Commands) {
    start_with(app, cmds, agent::Msg::start_agent_without_api);
}

/// The agent starts for a title (FLOAT-18, FLOAT-19, NAMES-16).
pub(in crate::core) fn ensure_agent_for_titles(app: &mut App, cmds: &mut Commands) {
    start_with(app, cmds, agent::Msg::start_agent_for_titles);
}

type StartMsg = fn(String, BTreeMap<String, String>, PathBuf, PathBuf) -> agent::Msg;

fn start_with(app: &mut App, cmds: &mut Commands, start: StartMsg) {
    if app.cfg.offline {
        return;
    }
    let log = zendo_dir::dir(&app.cfg.root).join("agent.log");
    events::agent_msg(
        app,
        cmds,
        start(
            app.cfg.agent.clone(),
            app.cfg.agent_env.vars.clone(),
            app.cfg.root.clone(),
            log,
        ),
    );
}

pub fn open_panel(app: &mut App, cmds: &mut Commands) {
    if app.cfg.offline {
        return info::say_offline(app);
    }
    ensure_agent(app, cmds);
    // The docs group keeps read mode, and tells whether the float keeps the keys, and the screen
    // behind its focus (FLOAT-3, FLOAT-10).
    let outs = docs_calls::docs_update(app, cmds, docs::Msg::Editor(editor::Msg::Behind));
    let keeps = outs
        .iter()
        .any(|o| matches!(o, docs::Out::Editor(editor::Out::KeepsKeys)));
    outs.into_iter()
        .for_each(|o| files_apply::docs_said(app, cmds, o));
    if !keeps {
        modes::look_msg(app, cmds, look::Msg::close());
    } // the chat takes the screen (PANES-15)
    events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Show));
    if !keeps {
        app.focus = Focus::Claude;
        events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Focus(false)));
    }
    events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::ToEnd));
    open_session(app, cmds);
}

/// F6 to F10, alt-] and alt-[: the chat goes to agent session `n`, after the last one the first. The
/// chat opens on it.
pub fn switch_session(app: &mut App, cmds: &mut Commands, n: usize) {
    // The place in the document of the session that the user leaves (FILES-54).
    find::track_recent(app, cmds);
    events::agent_msg(app, cmds, agent::Msg::Terms(terms_io::Msg::Pane(None)));
    app.state.session = n % SESSIONS;
    steps::drop_step_read(app, cmds);
    // The checkout of the session and its last document can be new or gone: the look tells,
    // and the screen follows the session with its answer (`disk_seen`).
    library::follow_at_look(app, cmds);
    files::look_now(app, cmds);
    save_drafts(app, cmds);
    // The tree lists the checkout of the session at once, as the model knows it (FILES-32).
    if app.state.tree {
        info::scan_tree(app, cmds);
    }
    close_picks(app, cmds);
    open_panel(app, cmds);
    let f = app
        .keys
        .hint(Pane::Global, &format!("session_{}", app.state.session), "");
    info::flash(
        app,
        format!(
            "agent session {}{}",
            app.state.session + 1,
            if f.is_empty() { f } else { format!(" · {f}") }
        ),
    );
}

/// A paste, before the commit of the changes of the editors (`undo.rs`).
pub(super) fn paste_in(app: &mut App, cmds: &mut Commands, s: String) {
    if app.agent.hold().is_some() {
        return;
    }
    app.tab_run.update(TabMsg::End);
    // The active panel takes it (OVERLAY-2); the float before a session behind it (FLOAT-14).
    use super::overlays::{Overlay, Panel};
    let float = match super::overlays::active(app) {
        // PROFILE-16: the float with the notes off takes no text.
        Panel::Overlay(Overlay::Float) if float::notes_off(app) => return,
        Panel::Overlay(Overlay::Float) => true,
        Panel::Overlay(_) | Panel::Pane(_) if field_keys::paste_into_field(app, cmds, &s) => return,
        Panel::Overlay(_) => return,
        Panel::Pane(_) => false,
    };
    if let Some(n) = app
        .agent
        .full_screen()
        .or_else(|| terminal::pane_terminal(app, Pass::Front))
        .filter(|_| !float)
    {
        cli::paste_cli(app, cmds, n, &s);
    } else if !float && app.agent.view().shown() && app.focus == Focus::Claude {
        paste_into_chat(app, cmds, s);
    } else if app.docs.writing() {
        files_apply::docs_msg(
            app,
            cmds,
            docs::Msg::Editor(editor::Msg::TypeStr(s.to_string())),
        );
        files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::Touch));
    }
}

/// `c` and `[ chat ]`: open the chat, or close it when it is open.
pub fn toggle_chat(app: &mut App, cmds: &mut Commands) {
    if app.agent.view().shown() {
        steps::drop_step_read(app, cmds);
        events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Hide));
        events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Unpin));
        if app.focus == Focus::Claude {
            app.focus = Focus::Note;
        }
    } else {
        open_panel(app, cmds);
    }
}

/// Send the chat input: the chips in it bring their text as context.
pub(in crate::core) fn send_input(app: &mut App, cmds: &mut Commands) {
    let absent = app.docs.library_view().absent.clone();
    // The choice of the open document in this input goes with the question, also to a side chat or
    // a fork (TOOLS-3).
    let with_doc = tools::chosen(app);
    let Some(q) = take_question(app, cmds, absent).map(|v| Question { with_doc, ..v }) else {
        return;
    };
    if app.agent.sends_image_as_link(side_info::input_slot(app)) {
        info::flash(
            app,
            format!(
                "{} takes no images here: they go as file links",
                info::agent_label(app)
            ),
        );
    }
    let scope = info::scope(app, Pass::Front);
    ask_question(app, cmds, q, scope);
    save_drafts(app, cmds);
}

/// The open note in write mode with changes, saved: the note that a question saves first.
fn saved_for_question(app: &mut App, cmds: &mut Commands) -> Option<PathBuf> {
    let saved = (app.docs.writing() && app.docs.edit_dirty()).then(|| files::save(app, cmds));
    saved.and_then(|()| app.docs.edit_path().cloned())
}

/// Whether the thread `key` has no session of the agent yet.
fn without_session(app: &App, key: &str) -> bool {
    app.agent
        .threads()
        .get(key)
        .is_none_or(|t| t.session.is_none())
}

#[path = "chat_asks.rs"]
mod asks;
pub use asks::ask;
pub(in crate::core) use asks::{ask_about, ask_question, dispatch, open_session, send_now};

#[path = "chat_inputs.rs"]
mod inputs;
pub(in crate::core) use inputs::{
    add_text_chip, at_key, close_picks, date_key, dropped, input, input_of, label_of, next_pick,
    paste_into_chat, pasted_into_chat, save_drafts, selected, slash_key, take_attach, take_context,
    take_message, take_question, take_text,
};
pub use inputs::{attach, attach_pasted_image};

#[path = "chat_prompt.rs"]
mod prompt;

/// `a` in the tree: the file goes to the chat as an attachment; the focus stays in the tree.
pub(in crate::core) fn attach_tree_file(app: &mut App, cmds: &mut Commands, rel: Option<PathBuf>) {
    let Some(rel) = rel else {
        return info::flash(app, "select a file first");
    };
    attach(app, cmds, Attachment::of(app.cfg.root.join(rel)));
    let back = app.focus;
    open_panel(app, cmds);
    if app.agent.view().shown() {
        app.focus = back;
    }
}

#[cfg(test)]
#[path = "chat_tests.rs"]
mod tests;
