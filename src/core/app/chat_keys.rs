//! Keys of the chat input.
use super::{App, Cmd, Commands, Focus, KeyEvent, Pass, PasteInto, Question, SESSIONS, agent, fresh, held};
use crate::keys::ChatAct;

pub(crate) fn key_panel(app: &mut App, cmds: &mut Commands, k: KeyEvent, act: Option<ChatAct>) {
    if act != Some(ChatAct::Back) && crate::core::app::questions::question_key(app, cmds, &k, act) {
        return;
    }
    let key = crate::core::app::info::key(app);
    let busy = app.agent.threads().get(&key).is_some_and(|t| t.busy.is_some());
    match act {
        Some(ChatAct::Back) if busy => stop_answer(app, cmds, key),
        Some(ChatAct::Back) if app.docs.writer().say().is_some() => {
            crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::EndSay));
            super::chat::input(app, cmds, crate::core::app::ComposerMsg::TakeText);
            crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Input { session: crate::core::app::side_info::input_slot(app), msg: crate::core::app::ComposerMsg::DropContext });
            app.focus = Focus::Note;
        }
        Some(ChatAct::Back) => {
            if crate::core::app::info::composer(app).input().is_empty() {
                crate::core::app::steps::drop_step_read(app, cmds);
                crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Hide));
                crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Unpin));
                crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Input { session: crate::core::app::side_info::input_slot(app), msg: crate::core::app::ComposerMsg::ClearChips });
            }
            app.focus = Focus::Note;
        }
        Some(a @ (ChatAct::NewThread | ChatAct::Handoff)) if crate::core::app::side_chat::side_refuses(app, a.name()) => {}
        Some(ChatAct::NewThread) => new_thread(app, cmds, key),
        Some(ChatAct::Handoff) => crate::core::app::cli::open_cli(app, cmds),
        Some(ChatAct::SideOpen) => crate::core::app::side_chat::open_side(app, cmds, Question::default(), crate::core::app::info::scope(app, Pass::Front)),
        Some(ChatAct::SideClose) => crate::core::app::side_chat::close_side(app, cmds),
        Some(ChatAct::Fork) => crate::core::app::forks::open_fork(app, cmds, Question::default(), crate::core::app::info::scope(app, Pass::Front)),
        Some(a @ (ChatAct::SideNext | ChatAct::SidePrev)) => crate::core::app::side_chat::step_tab(app, cmds, a == ChatAct::SidePrev),
        Some(ChatAct::InsertOutput) => crate::core::app::terminal::insert_output(app, cmds),
        Some(ChatAct::ScrollUp) => crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Scroll { up: true, n: crate::core::app::fit::view_height(app) / 2 })),
        Some(ChatAct::ScrollDown) => crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Scroll { up: false, n: crate::core::app::fit::view_height(app) / 2 })),

        // A key with a modifier and no action edits as its plain key: `shift-backspace` (TEXT-1).
        // Up and down only move the cursor then: the history is for the plain keys (HISTORY-5).
        None => match app.keys.get::<ChatAct>(&crate::keys::plain(&k)).filter(|_| crate::keys::typed(&k).is_none()) {
            Some(a @ (ChatAct::Up | ChatAct::Down)) => chat_input_msg(app, cmds, crate::core::chat_input::Msg::Move { up: a == ChatAct::Up, width: crate::core::app::fit::input_width(app).max(10) }),
            Some(a @ (ChatAct::Left | ChatAct::Right | ChatAct::Backspace | ChatAct::Delete)) => chat_input_msg(app, cmds, input_act(app, a)),
            _ => {
                if let Some(c) = crate::keys::typed(&k) {
                    chat_input_msg(app, cmds, crate::core::chat_input::Msg::Type { c, today: app.now.today(), dates: app.machine.dates });
                }
            }
        },
        Some(a) => chat_input_msg(app, cmds, input_act(app, a)),
    }
    crate::core::app::at_keys::update_at(app, cmds);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Input { session: crate::core::app::side_info::input_slot(app), msg: crate::core::app::ComposerMsg::UpdateSlash });
}

/// The queued questions of a thread go back into the chat input, before what it holds.
pub(crate) fn queue_to_input(app: &mut App, cmds: &mut Commands, key: &str) {
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::TakeQueue(key.to_string())));
}

/// `enter` while Claude Code runs in the session: the input goes to Claude Code (SESSIONS-4).
/// A command of zendo does not go: zendo cannot start a new thread there, keeps the command
/// in the input and says why (CLAUDE-28, HISTORY-11).
fn send_to_claude_code(app: &mut App, cmds: &mut Commands) {
    // `/side`, `/btw` and `/fork` open a tab in zendo, also while Claude Code runs (ASIDE-16).
    let typed = crate::core::app::info::composer(app).input().text().trim_start().to_string();
    if crate::core::side_chats::strip_side(&typed).or(crate::core::side_chats::strip_fork(&typed)).is_some() {
        remember_input(app, cmds);
        return crate::core::app::chat::send_input(app, cmds);
    }
    if fresh::strip_new(crate::core::app::info::composer(app).input().text().trim_start()).is_some() {
        crate::core::app::cli::cli_blocks(app, cmds);
        return;
    }
    // A fork has no forks: its `/clear` goes to its terminal as any input (FORK-20).
    if is_clear(&typed) && crate::core::side_chats::fork_id(&crate::core::app::info::key(app)).is_none() {
        return clear_in_cli(app, cmds);
    }
    remember_input(app, cmds);
    crate::core::app::cli::send_to_cli(app, cmds);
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
    let typed = crate::core::app::info::composer(app).input().text().trim_start().to_string();
    if !is_clear(&typed) || !app.agent.cli().running(crate::core::app::cli::active(app)) {
        return;
    }
    let session = crate::core::app::side_info::side_session(app);
    let then = crate::core::app::forks::io::Then::CliClear { session, key: crate::core::app::info::key(app) };
    if !crate::core::app::forks::io::confirm_dirty(app, cmds, then) {
        return;
    }
    crate::core::app::side_chat::close_children_of(app, cmds, session);
    remember_input(app, cmds);
    crate::core::app::cli::send_to_cli(app, cmds);
}

/// `esc` while the agent answers: stop it, and put the queued questions back into the input
/// (CLAUDE-34).
fn stop_answer(app: &mut App, cmds: &mut Commands, key: String) {
    crate::core::app::questions::cancel_question(app, cmds, &key);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Send(agent::Cmd::Cancel { key: key.clone() })));
    queue_to_input(app, cmds, &key);
}

pub(crate) fn new_thread(app: &mut App, cmds: &mut Commands, key: String) {
    // Not while Claude Code runs in the session, as `/new` (HISTORY-11).
    if crate::core::app::cli::cli_blocks(app, cmds) {
        return;
    }
    let session = crate::core::app::side_info::side_session(app);
    let then = crate::core::app::forks::io::Then::NewThread { session, key: key.clone() };
    if !crate::core::app::forks::io::confirm_dirty(app, cmds, then) {
        return;
    }
    // The messages of the old thread go into the common history (HISTORY-2).
    app.state.history.merge(app.state.session.min(SESSIONS - 1), app.now.local);
    crate::core::app::fresh::fresh_thread(app, cmds, &key);
    crate::core::app::info::flash(app, "new thread");
}

/// A message of the chat input: the parent gives it the width and the history, and does
/// the clipboard, the copy, the templates and the send (COMP-3, COMP-7).
fn chat_input_msg(app: &mut App, cmds: &mut Commands, msg: crate::core::chat_input::Msg) {
    use crate::core::chat_input::Out;
    let session = crate::core::app::side_info::input_slot(app);
    let outs = crate::core::app::events::agent_update(app, cmds, crate::core::agent::Msg::Edit { session, msg });
    let outs = outs.into_iter().filter_map(|o| if let crate::core::agent::Out::Edit { out, .. } = o { Some(out) } else { None });
    for out in outs.collect::<Vec<_>>() {
        match out {
            Out::Paste => {
                app.held.update(held::Ask::Hold(app.now.instant));
                cmds.push(Cmd::ReadClipboard { into: PasteInto::Chat });
            }
            Out::Templates => crate::core::app::at_keys::pick_template(app, cmds),
            Out::Below => crate::core::app::chip_keys::tools::enter(app, cmds),
            Out::Copy(text) => cmds.copy(text),
            // Claude Code takes the input while it runs in the session (SESSIONS-4).
            // A side chat asks its fork in zendo, also then (ASIDE-16).
            Out::Send if app.agent.cli().running(crate::core::app::cli::active(app)) && !crate::core::side_chats::is_side(&crate::core::app::info::key(app)) => send_to_claude_code(app, cmds),
            Out::Send => {
                remember_input(app, cmds);
                crate::core::app::chat::send_input(app, cmds);
            }
        }
    }
}

/// An action of `[chat]` on the input, with its width and the history of the session.
fn input_act(app: &App, act: ChatAct) -> crate::core::chat_input::Msg {
    // Only up and down on the edge read the history (HISTORY-5).
    let history = if matches!(act, ChatAct::Up | ChatAct::Down) { app.state.history.list(app.state.session.min(SESSIONS - 1)) } else { Vec::new() };
    crate::core::chat_input::Msg::Act { act, width: crate::core::app::fit::input_width(app).max(10), history }
}

/// The message that goes now goes into the history of the active session, with its text
/// chips (HISTORY-1, HISTORY-7). `/clear` starts a new conversation, as `ctrl-n` does: the
/// history of the session goes into the common history (HISTORY-2); `/new` goes first into the
/// history of the new thread (HISTORY-8).
fn remember_input(app: &mut App, cmds: &mut Commands) {
    let (text, chips) = crate::core::app::info::composer(app).history_entry();
    let session = app.state.session.min(SESSIONS - 1);
    if fresh::strip_new(text.trim_start()).is_some() {
        app.state.history.merge(session, app.now.local);
    }
    app.state.history.push(session, &text, chips, app.now.local);
    if text.split_whitespace().next() == Some("/clear") {
        app.state.history.merge(session, app.now.local);
    }
    crate::core::app::cmd::save_state(app, cmds);
}
