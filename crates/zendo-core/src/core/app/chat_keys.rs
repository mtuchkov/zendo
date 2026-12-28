//! Keys of the chat input.
use super::{
    App, Cmd, Commands, Focus, KeyEvent, Pass, PasteInto, Question, SESSIONS, agent, fresh, held,
};
use crate::core::agent::EditMsg;
use crate::core::app::chip_keys::tools;
use crate::core::app::forks::io;
use crate::core::app::{
    at_keys, chat, cli, cmd, events, files_apply, fit, forks, info, questions, side_chat,
    side_info, steps, terminal,
};
use crate::core::shared::agent::{Way, fork_id, is_side, strip_fork, strip_side};
use crate::core::{agent as core_agent, docs};
use crate::keys;
use crate::keys::ChatAct;

pub(in crate::core) fn key_panel(
    app: &mut App,
    cmds: &mut Commands,
    k: KeyEvent,
    act: Option<ChatAct>,
) {
    if act != Some(ChatAct::Back) && questions::question_key(app, cmds, &k, act) {
        return;
    }
    let key = info::key(app);
    match act {
        Some(ChatAct::Back) => back(app, cmds, key),
        Some(a @ (ChatAct::NewThread | ChatAct::Handoff))
            if side_chat::side_refuses(app, a.name()) => {}
        Some(ChatAct::NewThread) => new_thread(app, cmds, key),
        Some(ChatAct::Handoff) => cli::open_cli(app, cmds),
        Some(
            a @ (ChatAct::SideOpen | ChatAct::SideClose | ChatAct::SideNext | ChatAct::SidePrev),
        ) => drop(tab_key(app, cmds, Some(a))),
        Some(ChatAct::Fork) => forks::open_fork(
            app,
            cmds,
            Question::default(),
            info::scope(app, Pass::Front),
        ),
        Some(ChatAct::InsertOutput) => terminal::insert_output(app, cmds),
        Some(ChatAct::ScrollUp) => events::agent_msg(
            app,
            cmds,
            core_agent::Msg::view_scroll(true, fit::view_height(app) / 2),
        ),
        Some(ChatAct::ScrollDown) => events::agent_msg(
            app,
            cmds,
            core_agent::Msg::view_scroll(false, fit::view_height(app) / 2),
        ),

        // A key with a modifier and no action edits as its plain key: `shift-backspace` (TEXT-1).
        None => plain_key(app, cmds, &k),
        Some(a) => chat_input_msg(app, cmds, input_act(app, a)),
    }
    at_keys::update_at(app, cmds);
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::input_update_slash(side_info::input_slot(app)),
    );
}

/// The actions of `[chat]` for the tabs of the second row, from the chat input or the transcript
/// (ASIDE-4, ASIDE-11, ASIDE-19). False for another action.
pub(in crate::core) fn tab_key(app: &mut App, cmds: &mut Commands, act: Option<ChatAct>) -> bool {
    match act {
        Some(ChatAct::SideOpen) => {
            let scope = info::scope(app, Pass::Front);
            side_chat::open_side(app, cmds, Question::default(), scope)
        }
        Some(ChatAct::SideClose) => side_chat::close_side(app, cmds),
        Some(a @ (ChatAct::SideNext | ChatAct::SidePrev)) => {
            side_chat::step_tab(app, cmds, a == ChatAct::SidePrev)
        }
        _ => return false,
    }
    true
}

/// `esc` in the chat: the answer of the thread `key` stops; else what the agent says into the
/// editor ends; else the focus goes to the note, and an empty input closes the chat.
fn back(app: &mut App, cmds: &mut Commands, key: String) {
    if app
        .agent
        .threads()
        .get(&key)
        .is_some_and(|t| t.busy().is_some())
    {
        return stop_answer(app, cmds, key);
    }
    if app.docs.say_key().is_some() {
        files_apply::docs_msg(app, cmds, docs::Msg::editor_end_say());
        super::chat::input(app, cmds, core_agent::Msg::input_take_text);
        events::agent_msg(
            app,
            cmds,
            core_agent::Msg::input_drop_context(side_info::input_slot(app)),
        );
    } else if app.agent.input_empty(side_info::input_slot(app)) {
        steps::drop_step_read(app, cmds);
        events::agent_msg(app, cmds, core_agent::Msg::view_hide());
        events::agent_msg(app, cmds, core_agent::Msg::view_unpin());
        events::agent_msg(
            app,
            cmds,
            core_agent::Msg::input_clear_chips(side_info::input_slot(app)),
        );
    }
    app.focus = Focus::Note;
}

/// A key with no action of the chat edits as its plain key. Up and down only move the cursor then:
/// the history is for the plain keys (HISTORY-5).
fn plain_key(app: &mut App, cmds: &mut Commands, k: &KeyEvent) {
    match app
        .keys
        .get::<ChatAct>(&keys::plain(k))
        .filter(|_| keys::typed(k).is_none())
    {
        Some(a @ (ChatAct::Up | ChatAct::Down)) => {
            let width = fit::input_width(app).max(10);
            chat_input_msg(app, cmds, |n| {
                core_agent::Msg::edit_move(n, a == ChatAct::Up, width)
            })
        }
        Some(a @ (ChatAct::Left | ChatAct::Right | ChatAct::Backspace | ChatAct::Delete)) => {
            chat_input_msg(app, cmds, input_act(app, a))
        }
        _ => {
            if let Some(c) = keys::typed(k) {
                let dates = app.machine.dates;
                let typed = |n| core_agent::Msg::edit(n, EditMsg::Type { c, dates });
                chat_input_msg(app, cmds, typed);
            }
        }
    }
}

/// The queued questions of a thread go back into the chat input, before what it holds.
pub(in crate::core) fn queue_to_input(app: &mut App, cmds: &mut Commands, key: &str) {
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::thread_take_queue(key.to_string()),
    );
}

/// `enter` while Claude Code runs in the session: the input goes to Claude Code (SESSIONS-4).
/// A command of zendo does not go: zendo cannot start a new thread there, keeps the command
/// in the input and says why (CLAUDE-28, HISTORY-11).
fn send_to_claude_code(app: &mut App, cmds: &mut Commands) {
    // `/side`, `/btw` and `/fork` open a tab in zendo, also while Claude Code runs (ASIDE-16).
    let typed = app
        .agent
        .input_text(side_info::input_slot(app))
        .trim_start()
        .to_string();
    if strip_side(&typed).or(strip_fork(&typed)).is_some() {
        remember_input(app, cmds);
        return chat::send_input(app, cmds, Way::Send);
    }
    if fresh::strip_new(&typed).is_some() {
        cli::cli_blocks(app, cmds);
        return;
    }
    // A fork has no forks: its `/clear` goes to its terminal as any input (FORK-20).
    if is_clear(&typed) && fork_id(&info::key(app)).is_none() {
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
pub(in crate::core) fn clear_in_cli(app: &mut App, cmds: &mut Commands) {
    let typed = app
        .agent
        .input_text(side_info::input_slot(app))
        .trim_start()
        .to_string();
    if !is_clear(&typed) || !app.agent.slot_runs(cli::active(app)) {
        return;
    }
    let session = side_info::side_session(app);
    let then = io::Then::CliClear {
        session,
        key: info::key(app),
    };
    if !io::confirm_dirty(app, cmds, then) {
        return;
    }
    side_chat::close_children_of(app, cmds, session);
    remember_input(app, cmds);
    cli::send_to_cli(app, cmds);
}

/// `esc` while the agent answers: stop only the answer; the end of the stopped turn puts back
/// what the agent did not read, once and in order (CLAUDE-34, CLAUDE-73).
fn stop_answer(app: &mut App, cmds: &mut Commands, key: String) {
    questions::cancel_question(app, cmds, &key);
    events::agent_msg(app, cmds, core_agent::Msg::thread_stopping(key.clone()));
    events::to_agent(app, cmds, agent::Cmd::Cancel { key });
}

pub(in crate::core) fn new_thread(app: &mut App, cmds: &mut Commands, key: String) {
    // Not while Claude Code runs in the session, as `/new` (HISTORY-11).
    if cli::cli_blocks(app, cmds) {
        return;
    }
    let session = side_info::side_session(app);
    let then = io::Then::NewThread {
        session,
        key: key.clone(),
    };
    if !io::confirm_dirty(app, cmds, then) {
        return;
    }
    // The messages of the old thread go into the common history (HISTORY-2).
    app.state
        .history
        .merge(app.state.session.min(SESSIONS - 1), app.now.local);
    fresh::fresh_thread(app, cmds, &key);
    info::flash(app, "new thread");
}

/// A message of the chat input: the parent gives it the width and the history, and does
/// the clipboard, the copy, the templates and the send (COMP-3, COMP-7).
fn chat_input_msg(app: &mut App, cmds: &mut Commands, msg: impl FnOnce(usize) -> core_agent::Msg) {
    use crate::core::shared::input_out::InputOut;
    use core_agent::Out;
    let session = side_info::input_slot(app);
    let outs = events::agent_update(app, cmds, msg(session));
    let outs = outs.into_iter().filter_map(|o| {
        if let Out::Chat(out) = o {
            Some(out)
        } else {
            None
        }
    });
    for out in outs.collect::<Vec<_>>() {
        match out {
            InputOut::Paste => {
                app.held.update(held::Ask::Hold(app.now.instant));
                cmds.push(Cmd::ReadClipboard {
                    into: PasteInto::Chat,
                });
            }
            InputOut::Templates => at_keys::pick_template(app, cmds),
            InputOut::Below => tools::enter(app, cmds),
            InputOut::Copy(text) => cmds.copy(text),
            // Claude Code takes the input while it runs in the session (SESSIONS-4).
            // A side chat asks its fork in zendo, also then (ASIDE-16).
            // Claude Code has no urgent send: `chat.steer_now` is off there (CLIACT-9).
            InputOut::Send(Way::SteerNow)
                if app.agent.slot_runs(cli::active(app)) && !is_side(&info::key(app)) => {}
            InputOut::Send(_)
                if app.agent.slot_runs(cli::active(app)) && !is_side(&info::key(app)) =>
            {
                send_to_claude_code(app, cmds)
            }
            // `chat.steer_now` on an empty input gives the agent what waits (INTER-7); for an agent
            // that cannot steer it sends nothing, the text stays, and the thread says why
            // (CLAUDE-78, C-11 of #132).
            InputOut::Send(Way::SteerNow)
                if app.agent.input_empty(session) || cannot_steer_now(app) =>
            {
                let key = info::key(app);
                events::agent_msg(app, cmds, core_agent::Msg::thread_steer_now(key));
            }
            InputOut::Send(way) => {
                remember_input(app, cmds);
                chat::send_input(app, cmds, way);
            }
            // A waiting message that `up` brings back leaves the waiting messages (INTER-14).
            InputOut::Recalled(text) => {
                let key = info::key(app);
                events::agent_msg(app, cmds, core_agent::Msg::thread_take_back(key, text));
            }
            // A waiting message that the browse of the history leaves comes back (C-6 of #132).
            InputOut::Unrecalled(text) => {
                let key = info::key(app);
                events::agent_msg(app, cmds, core_agent::Msg::thread_give_back(key, text));
            }
            // An edit tells no answer of the input.
            InputOut::Label(_)
            | InputOut::Text(_)
            | InputOut::Pick(_)
            | InputOut::At(_)
            | InputOut::Slash
            | InputOut::Question(_)
            | InputOut::Message(..)
            | InputOut::Context(_)
            | InputOut::Attach(_)
            | InputOut::Copied(_)
            | InputOut::Took => {}
        }
    }
}

/// The agent answers in the thread that shows and cannot steer (CLAUDE-78, CLAUDE-14).
fn cannot_steer_now(app: &App) -> bool {
    let threads = app.agent.threads();
    threads.busy(&info::key(app)) && !threads.steering().steers()
}

/// An action of `[chat]` on the input, with its width and the history of the session, for the
/// slot that the message goes to.
fn input_act(app: &App, act: ChatAct) -> impl FnOnce(usize) -> core_agent::Msg + use<> {
    // Only up and down on the edge read the history (HISTORY-5).
    let history = if matches!(act, ChatAct::Up | ChatAct::Down) {
        app.state.history.list(app.state.session.min(SESSIONS - 1))
    } else {
        Vec::new()
    };
    let width = fit::input_width(app).max(10);
    move |n| core_agent::Msg::edit_act(n, act, width, history)
}

/// The message that goes now goes into the history of the active session, with its text
/// chips (HISTORY-1, HISTORY-7). `/clear` starts a new conversation, as `ctrl-n` does: the
/// history of the session goes into the common history (HISTORY-2); `/new` goes first into the
/// history of the new thread (HISTORY-8).
fn remember_input(app: &mut App, cmds: &mut Commands) {
    let (text, chips) = app.agent.history_entry(side_info::input_slot(app));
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
