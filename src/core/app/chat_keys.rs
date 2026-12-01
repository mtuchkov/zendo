//! Keys of the chat input.
use super::*;
use crate::keys::ChatAct;

pub(crate) fn key_panel(app: &mut App, cmds: &mut Commands, k: KeyEvent, act: Option<ChatAct>) {
    if act != Some(ChatAct::Back) && crate::app::questions::question_key(app, cmds, &k, act) {
        return;
    }
    let key = crate::app::info::key(app);
    let busy = app.agent.threads.get(&key).is_some_and(|t| t.busy.is_some());
    match act {
        Some(ChatAct::Back) if busy => stop_answer(app, cmds, key),
        Some(ChatAct::Back) if app.docs.writer.say().is_some() => {
            crate::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::EndSay));
            super::chat::input(app, cmds, crate::app::ComposerMsg::TakeText);
            crate::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Input { session: app.state.session, msg: crate::app::ComposerMsg::DropContext });
            app.focus = Focus::Note;
        }
        Some(ChatAct::Back) => {
            if crate::app::info::composer(app).input().is_empty() {
                crate::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::app::ViewMsg::Hide));
                crate::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::app::ViewMsg::Unpin));
                crate::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Input { session: app.state.session, msg: crate::app::ComposerMsg::ClearChips });
            }
            app.focus = Focus::Note;
        }
        Some(ChatAct::NewThread) => new_thread(app, cmds, key),
        Some(ChatAct::Handoff) => crate::app::cli::open_cli(app, cmds),
        Some(ChatAct::InsertOutput) => crate::app::terminal::insert_output(app, cmds),
        Some(ChatAct::ScrollUp) => crate::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::app::ViewMsg::Scroll { up: true, n: crate::app::fit::view_height(app) / 2 })),
        Some(ChatAct::ScrollDown) => crate::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::app::ViewMsg::Scroll { up: false, n: crate::app::fit::view_height(app) / 2 })),

        // A key with a modifier and no action edits as its plain key: `shift-backspace` (TEXT-1).
        // Up and down only move the cursor then: the history is for the plain keys (HISTORY-5).
        None => match app.keys.get::<ChatAct>(&crate::keys::plain(&k)).filter(|_| crate::keys::typed(&k).is_none()) {
            Some(a @ (ChatAct::Up | ChatAct::Down)) => chat_input_msg(app, cmds, crate::core::chat_input::Msg::Move { up: a == ChatAct::Up, width: crate::app::fit::input_width(app).max(10) }),
            Some(a @ (ChatAct::Left | ChatAct::Right | ChatAct::Backspace | ChatAct::Delete)) => chat_input_msg(app, cmds, input_act(app, a)),
            _ => {
                if let Some(c) = crate::keys::typed(&k) {
                    chat_input_msg(app, cmds, crate::core::chat_input::Msg::Type { c, today: app.now.today(), dates: app.machine.dates });
                }
            }
        },
        Some(a) => chat_input_msg(app, cmds, input_act(app, a)),
    }
    crate::app::at_keys::update_at(app, cmds);
    crate::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Input { session: app.state.session, msg: crate::app::ComposerMsg::UpdateSlash });
}

/// The queued questions of a thread go back into the chat input, before what it holds.
pub(crate) fn queue_to_input(app: &mut App, cmds: &mut Commands, key: &str) {
    crate::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::TakeQueue(key.to_string())));
}

/// `enter` while Claude Code runs in the session: the input goes to Claude Code (SESSIONS-4).
/// A command of zendo does not go: zendo cannot start a new thread there, keeps the command
/// in the input and says why (CLAUDE-28, HISTORY-11).
fn send_to_claude_code(app: &mut App, cmds: &mut Commands) {
    if fresh::strip_new(crate::app::info::composer(app).input().text().trim_start()).is_some() {
        crate::app::cli::cli_blocks(app, cmds);
        return;
    }
    remember_input(app, cmds);
    crate::app::cli::send_to_cli(app, cmds);
}

/// `esc` while the agent answers: stop it, and put the queued questions back into the input
/// (CLAUDE-34).
fn stop_answer(app: &mut App, cmds: &mut Commands, key: String) {
    crate::app::questions::cancel_question(app, cmds, &key);
    crate::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Link(crate::app::LinkMsg::Send(agent::Cmd::Cancel { key: key.clone() })));
    queue_to_input(app, cmds, &key);
}

fn new_thread(app: &mut App, cmds: &mut Commands, key: String) {
    // The messages of the old thread go into the common history (HISTORY-2).
    app.state.history.merge(app.state.session.min(SESSIONS - 1), app.now.local);
    crate::app::fresh::fresh_thread(app, cmds, &key);
    crate::app::info::flash(app, "new thread");
}

/// A message of the chat input: the parent gives it the width and the history, and does
/// the clipboard, the copy, the templates and the send (COMP-3, COMP-7).
fn chat_input_msg(app: &mut App, cmds: &mut Commands, msg: crate::core::chat_input::Msg) {
    use crate::core::chat_input::Out;
    let session = app.state.session;
    let outs = crate::app::events::agent_update(app, cmds, crate::core::agent::Msg::Edit { session, msg });
    let outs = outs.into_iter().filter_map(|o| if let crate::core::agent::Out::Edit { out, .. } = o { Some(out) } else { None });
    for out in outs.collect::<Vec<_>>() {
        match out {
            Out::Paste => {
                app.held.hold(app.now.instant);
                cmds.push(Cmd::ReadClipboard { into: PasteInto::Chat });
            }
            Out::Templates => crate::app::at_keys::pick_template(app, cmds),
            Out::Copy(text) => app.pointer.copy(text),
            // Claude Code takes the input while it runs in the session (SESSIONS-4).
            Out::Send if app.agent.cli.running(app.state.session.min(SESSIONS - 1)) => send_to_claude_code(app, cmds),
            Out::Send => {
                remember_input(app, cmds);
                crate::app::chat::send_input(app, cmds);
            }
        }
    }
}

/// An action of `[chat]` on the input, with its width and the history of the session.
fn input_act(app: &App, act: ChatAct) -> crate::core::chat_input::Msg {
    // Only up and down on the edge read the history (HISTORY-5).
    let history = if matches!(act, ChatAct::Up | ChatAct::Down) { app.state.history.list(app.state.session.min(SESSIONS - 1)) } else { Vec::new() };
    crate::core::chat_input::Msg::Act { act, width: crate::app::fit::input_width(app).max(10), history }
}

/// The message that goes now goes into the history of the active session, with its text
/// chips (HISTORY-1, HISTORY-7). `/clear` starts a new conversation, as `ctrl-n` does: the
/// history of the session goes into the common history (HISTORY-2); `/new` goes first into the
/// history of the new thread (HISTORY-8).
fn remember_input(app: &mut App, cmds: &mut Commands) {
    let (text, chips) = crate::app::info::composer(app).history_entry();
    let session = app.state.session.min(SESSIONS - 1);
    if fresh::strip_new(text.trim_start()).is_some() {
        app.state.history.merge(session, app.now.local);
    }
    app.state.history.push(session, &text, chips, app.now.local);
    if text.split_whitespace().next() == Some("/clear") {
        app.state.history.merge(session, app.now.local);
    }
    crate::app::cmd::save_state(app, cmds);
}
