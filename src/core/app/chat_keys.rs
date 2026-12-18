//! Keys of the chat input.
use super::{App, Cmd, Commands, Focus, KeyEvent, Pass, PasteInto, Question, SESSIONS, agent, fresh, held};
use crate::keys::ChatAct;
use crate::keys;
use crate::core::{agent as core_agent, chat_input, docs, editor, side_chats, transcript};
use crate::core::app::{ComposerMsg, ViewMsg, at_keys, chat, cli, cmd, events, files_apply, fit, forks, info, questions, side_chat, side_info, steps, terminal};
use crate::core::app::chip_keys::tools;
use crate::core::app::forks::io;

pub(crate) fn key_panel(app: &mut App, cmds: &mut Commands, k: KeyEvent, act: Option<ChatAct>) {
    if act != Some(ChatAct::Back) && questions::question_key(app, cmds, &k, act) {
        return;
    }
    let key = info::key(app);
    let busy = app.agent.threads().get(&key).is_some_and(|t| t.busy.is_some());
    match act {
        Some(ChatAct::Back) if busy => stop_answer(app, cmds, key),
        Some(ChatAct::Back) if app.docs.writer().say().is_some() => {
            files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::EndSay));
            super::chat::input(app, cmds, ComposerMsg::TakeText);
            events::agent_msg(app, cmds, core_agent::Msg::input(side_info::input_slot(app), ComposerMsg::DropContext));
            app.focus = Focus::Note;
        }
        Some(ChatAct::Back) => {
            if info::composer(app).input().is_empty() {
                steps::drop_step_read(app, cmds);
                events::agent_msg(app, cmds, core_agent::Msg::View(ViewMsg::Hide));
                events::agent_msg(app, cmds, core_agent::Msg::View(ViewMsg::Unpin));
                events::agent_msg(app, cmds, core_agent::Msg::input(side_info::input_slot(app), ComposerMsg::ClearChips));
            }
            app.focus = Focus::Note;
        }
        Some(a @ (ChatAct::NewThread | ChatAct::Handoff)) if side_chat::side_refuses(app, a.name()) => {}
        Some(ChatAct::NewThread) => new_thread(app, cmds, key),
        Some(ChatAct::Handoff) => cli::open_cli(app, cmds),
        Some(ChatAct::SideOpen) => side_chat::open_side(app, cmds, Question::default(), info::scope(app, Pass::Front)),
        Some(ChatAct::SideClose) => side_chat::close_side(app, cmds),
        Some(ChatAct::Fork) => forks::open_fork(app, cmds, Question::default(), info::scope(app, Pass::Front)),
        Some(a @ (ChatAct::SideNext | ChatAct::SidePrev)) => side_chat::step_tab(app, cmds, a == ChatAct::SidePrev),
        Some(ChatAct::InsertOutput) => terminal::insert_output(app, cmds),
        Some(ChatAct::ScrollUp) => events::agent_msg(app, cmds, core_agent::Msg::View(ViewMsg::Scroll { up: true, n: fit::view_height(app) / 2 })),
        Some(ChatAct::ScrollDown) => events::agent_msg(app, cmds, core_agent::Msg::View(ViewMsg::Scroll { up: false, n: fit::view_height(app) / 2 })),

        // A key with a modifier and no action edits as its plain key: `shift-backspace` (TEXT-1).
        // Up and down only move the cursor then: the history is for the plain keys (HISTORY-5).
        None => match app.keys.get::<ChatAct>(&keys::plain(&k)).filter(|_| keys::typed(&k).is_none()) {
            Some(a @ (ChatAct::Up | ChatAct::Down)) => chat_input_msg(app, cmds, chat_input::EditMsg::Move { up: a == ChatAct::Up, width: fit::input_width(app).max(10) }),
            Some(a @ (ChatAct::Left | ChatAct::Right | ChatAct::Backspace | ChatAct::Delete)) => chat_input_msg(app, cmds, input_act(app, a)),
            _ => {
                if let Some(c) = keys::typed(&k) {
                    chat_input_msg(app, cmds, chat_input::EditMsg::Type { c, dates: app.machine.dates });
                }
            }
        },
        Some(a) => chat_input_msg(app, cmds, input_act(app, a)),
    }
    at_keys::update_at(app, cmds);
    events::agent_msg(app, cmds, core_agent::Msg::input(side_info::input_slot(app), ComposerMsg::UpdateSlash));
}

/// The queued questions of a thread go back into the chat input, before what it holds.
pub(crate) fn queue_to_input(app: &mut App, cmds: &mut Commands, key: &str) {
    events::agent_msg(app, cmds, core_agent::Msg::Transcript(transcript::Msg::TakeQueue(key.to_string())));
}

/// `enter` while Claude Code runs in the session: the input goes to Claude Code (SESSIONS-4).
/// A command of zendo does not go: zendo cannot start a new thread there, keeps the command
/// in the input and says why (CLAUDE-28, HISTORY-11).
fn send_to_claude_code(app: &mut App, cmds: &mut Commands) {
    // `/side`, `/btw` and `/fork` open a tab in zendo, also while Claude Code runs (ASIDE-16).
    let typed = info::composer(app).input().text().trim_start().to_string();
    if side_chats::strip_side(&typed).or(side_chats::strip_fork(&typed)).is_some() {
        remember_input(app, cmds);
        return chat::send_input(app, cmds);
    }
    if fresh::strip_new(info::composer(app).input().text().trim_start()).is_some() {
        cli::cli_blocks(app, cmds);
        return;
    }
    // A fork has no forks: its `/clear` goes to its terminal as any input (FORK-20).
    if is_clear(&typed) && side_chats::fork_id(&info::key(app)).is_none() {
        return clear_in_cli(app, cmds);
    }
    remember_input(app, cmds);
    cli::send_to_cli(app, cmds);
}

/// The input is the command `/clear`.
fn is_clear(typed: &str) -> bool {
    typed.split_whitespace().next() == Some("/clear")
}

/// `/clear` for Claude Code: checked and asked for as a new thread; then the side chats and the
/// forks of the thread close, and `/clear` goes to Claude Code (FORK-23, FORK-21, HISTORY-12).
/// At the answer of the check, nothing goes when the input no longer holds `/clear` or Claude Code
/// no longer runs.
pub(crate) fn clear_in_cli(app: &mut App, cmds: &mut Commands) {
    let typed = info::composer(app).input().text().trim_start().to_string();
    if !is_clear(&typed) || !app.agent.cli().running(cli::active(app)) {
        return;
    }
    let session = side_info::side_session(app);
    let then = io::Then::CliClear { session, key: info::key(app) };
    if !io::confirm_dirty(app, cmds, then) {
        return;
    }
    side_chat::close_children_of(app, cmds, session);
    remember_input(app, cmds);
    cli::send_to_cli(app, cmds);
}

/// `esc` while the agent answers: stop it, and put the queued questions back into the input
/// (CLAUDE-34).
fn stop_answer(app: &mut App, cmds: &mut Commands, key: String) {
    questions::cancel_question(app, cmds, &key);
    events::to_agent(app, cmds, agent::Cmd::Cancel { key: key.clone() });
    queue_to_input(app, cmds, &key);
}

pub(crate) fn new_thread(app: &mut App, cmds: &mut Commands, key: String) {
    // Not while Claude Code runs in the session, as `/new` (HISTORY-11).
    if cli::cli_blocks(app, cmds) {
        return;
    }
    let session = side_info::side_session(app);
    let then = io::Then::NewThread { session, key: key.clone() };
    if !io::confirm_dirty(app, cmds, then) {
        return;
    }
    // The messages of the old thread go into the common history (HISTORY-2).
    app.state.history.merge(app.state.session.min(SESSIONS - 1), app.now.local);
    fresh::fresh_thread(app, cmds, &key);
    info::flash(app, "new thread");
}

/// A message of the chat input: the parent gives it the width and the history, and does
/// the clipboard, the copy, the templates and the send (COMP-3, COMP-7).
fn chat_input_msg(app: &mut App, cmds: &mut Commands, msg: chat_input::EditMsg) {
    use core_agent::Out;
    let session = side_info::input_slot(app);
    let outs = events::agent_update(app, cmds, core_agent::Msg::edit(session, msg));
    for out in outs {
        match out {
            Out::EditPaste => {
                app.held.update(held::Ask::Hold(app.now.instant));
                cmds.push(Cmd::ReadClipboard { into: PasteInto::Chat });
            }
            Out::EditTemplates => at_keys::pick_template(app, cmds),
            Out::EditBelow => tools::enter(app, cmds),
            Out::EditCopy(text) => cmds.copy(text),
            // Claude Code takes the input while it runs in the session (SESSIONS-4).
            // A side chat asks its fork in zendo, also then (ASIDE-16).
            Out::EditSend if app.agent.cli().running(cli::active(app)) && !side_chats::is_side(&info::key(app)) => send_to_claude_code(app, cmds),
            Out::EditSend => {
                remember_input(app, cmds);
                chat::send_input(app, cmds);
            }
            // An edit tells no answer of the input: the group names each out of the input, so that
            // a new one fails to compile in `is_chat_input` until it is placed.
            Out::InputLabel(_) | Out::InputText(_) | Out::InputPick(_) | Out::InputAt(_) | Out::InputSlash | Out::InputQuestion(_) | Out::InputMessage(..) | Out::InputContext(_) | Out::InputAttach(_) | Out::InputCopied(_) | Out::InputTook => {}
            other => debug_assert!(!other.is_chat_input(), "an out of the chat input is not handled: {other:?}"),
        }
    }
}

/// An action of `[chat]` on the input, with its width and the history of the session.
fn input_act(app: &App, act: ChatAct) -> chat_input::EditMsg {
    // Only up and down on the edge read the history (HISTORY-5).
    let history = if matches!(act, ChatAct::Up | ChatAct::Down) { app.state.history.list(app.state.session.min(SESSIONS - 1)) } else { Vec::new() };
    chat_input::EditMsg::Act { act, width: fit::input_width(app).max(10), history }
}

/// The message that goes now goes into the history of the active session, with its text
/// chips (HISTORY-1, HISTORY-7). `/clear` starts a new conversation, as `ctrl-n` does: the
/// history of the session goes into the common history (HISTORY-2); `/new` goes first into the
/// history of the new thread (HISTORY-8).
fn remember_input(app: &mut App, cmds: &mut Commands) {
    let (text, chips) = info::composer(app).history_entry();
    let session = app.state.session.min(SESSIONS - 1);
    if fresh::strip_new(text.trim_start()).is_some() {
        app.state.history.merge(session, app.now.local);
    }
    app.state.history.push(session, &text, chips, app.now.local);
    if text.split_whitespace().next() == Some("/clear") {
        app.state.history.merge(session, app.now.local);
    }
    cmd::save_state(app, cmds);
}
