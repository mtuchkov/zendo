//! Keys of the chat input.
use super::*;
use crate::keys::ChatAct;

impl App {
    pub(crate) fn key_panel(&mut self, k: KeyEvent, act: Option<ChatAct>) {
        if act != Some(ChatAct::Back) && self.question_key(&k, act) {
            return;
        }
        let key = self.key();
        let busy = self.agent.threads.get(&key).is_some_and(|t| t.busy.is_some());
        match act {
            Some(ChatAct::Back) if busy => stop_answer(self, key),
            Some(ChatAct::Back) if self.docs.writer.say().is_some() => {
                self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::EndSay));
                super::chat::input(self, crate::app::ComposerMsg::TakeText);
                self.agent_msg(crate::core::agent::Msg::Input { session: self.state.session, msg: crate::app::ComposerMsg::DropContext });
                self.focus = Focus::Note;
            }
            Some(ChatAct::Back) => {
                if self.composer().input().is_empty() {
                    self.agent_msg(crate::core::agent::Msg::View(crate::app::ViewMsg::Hide));
                    self.agent_msg(crate::core::agent::Msg::View(crate::app::ViewMsg::Unpin));
                    self.agent_msg(crate::core::agent::Msg::Input { session: self.state.session, msg: crate::app::ComposerMsg::ClearChips });
                }
                self.focus = Focus::Note;
            }
            Some(ChatAct::NewThread) => new_thread(self, key),
            Some(ChatAct::Handoff) => self.open_cli(),
            Some(ChatAct::InsertOutput) => self.insert_output(),
            Some(ChatAct::ScrollUp) => self.agent_msg(crate::core::agent::Msg::View(crate::app::ViewMsg::Scroll { up: true, n: self.view_height() / 2 })),
            Some(ChatAct::ScrollDown) => self.agent_msg(crate::core::agent::Msg::View(crate::app::ViewMsg::Scroll { up: false, n: self.view_height() / 2 })),

            // A key with a modifier and no action edits as its plain key: `shift-backspace` (TEXT-1).
            // Up and down only move the cursor then: the history is for the plain keys (HISTORY-5).
            None => match self.keys.get::<ChatAct>(&crate::keys::plain(&k)).filter(|_| crate::keys::typed(&k).is_none()) {
                Some(a @ (ChatAct::Up | ChatAct::Down)) => chat_input_msg(self, crate::core::chat_input::Msg::Move { up: a == ChatAct::Up, width: self.input_width().max(10) }),
                Some(a @ (ChatAct::Left | ChatAct::Right | ChatAct::Backspace | ChatAct::Delete)) => chat_input_msg(self, input_act(self, a)),
                _ => {
                    if let Some(c) = crate::keys::typed(&k) {
                        chat_input_msg(self, crate::core::chat_input::Msg::Type { c, today: self.now.today(), dates: self.machine.dates });
                    }
                }
            },
            Some(a) => chat_input_msg(self, input_act(self, a)),
        }
        self.update_at();
        self.agent_msg(crate::core::agent::Msg::Input { session: self.state.session, msg: crate::app::ComposerMsg::UpdateSlash });
    }

    /// The queued questions of a thread go back into the chat input, before what it holds.
    pub(crate) fn queue_to_input(&mut self, key: &str) {
        self.agent_msg(crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::TakeQueue(key.to_string())));
    }
}

/// `enter` while Claude Code runs in the session: the input goes to Claude Code (SESSIONS-4).
/// A command of zendo does not go: zendo cannot start a new thread there, keeps the command
/// in the input and says why (CLAUDE-28, HISTORY-11).
fn send_to_claude_code(app: &mut App) {
    if fresh::strip_new(app.composer().input().text().trim_start()).is_some() {
        app.cli_blocks();
        return;
    }
    remember_input(app);
    app.send_to_cli();
}

/// `esc` while the agent answers: stop it, and put the queued questions back into the input
/// (CLAUDE-34).
fn stop_answer(app: &mut App, key: String) {
    app.cancel_question(&key);
    app.agent_msg(crate::core::agent::Msg::Link(crate::app::LinkMsg::Send(agent::Cmd::Cancel { key: key.clone() })));
    app.queue_to_input(&key);
}

fn new_thread(app: &mut App, key: String) {
    // The messages of the old thread go into the common history (HISTORY-2).
    app.state.history.merge(app.state.session.min(SESSIONS - 1), app.now.local);
    app.fresh_thread(&key);
    app.flash("new thread");
}

/// A message of the chat input: the parent gives it the width and the history, and does
/// the clipboard, the copy, the templates and the send (COMP-3, COMP-7).
fn chat_input_msg(app: &mut App, msg: crate::core::chat_input::Msg) {
    use crate::core::chat_input::Out;
    let session = app.state.session;
    let outs = app.agent.update(crate::core::agent::Msg::Edit { session, msg }, app.now.instant);
    let outs = outs.into_iter().filter_map(|o| if let crate::core::agent::Out::Edit { out, .. } = o { Some(out) } else { None });
    for out in outs.collect::<Vec<_>>() {
        match out {
            Out::Paste => {
                app.held.hold(app.now.instant);
                app.out.push(Cmd::ReadClipboard { into: PasteInto::Chat });
            }
            Out::Templates => app.pick_template(),
            Out::Copy(text) => app.pointer.copy(text),
            // Claude Code takes the input while it runs in the session (SESSIONS-4).
            Out::Send if app.agent.cli.running(app.state.session.min(SESSIONS - 1)) => send_to_claude_code(app),
            Out::Send => {
                remember_input(app);
                app.send_input();
            }
        }
    }
}

/// An action of `[chat]` on the input, with its width and the history of the session.
fn input_act(app: &App, act: ChatAct) -> crate::core::chat_input::Msg {
    // Only up and down on the edge read the history (HISTORY-5).
    let history = if matches!(act, ChatAct::Up | ChatAct::Down) { app.state.history.list(app.state.session.min(SESSIONS - 1)) } else { Vec::new() };
    crate::core::chat_input::Msg::Act { act, width: app.input_width().max(10), history }
}

/// The message that goes now goes into the history of the active session, with its text
/// chips (HISTORY-1, HISTORY-7). `/clear` starts a new conversation, as `ctrl-n` does: the
/// history of the session goes into the common history (HISTORY-2); `/new` goes first into the
/// history of the new thread (HISTORY-8).
fn remember_input(app: &mut App) {
    let (text, chips) = app.composer().history_entry();
    let session = app.state.session.min(SESSIONS - 1);
    if fresh::strip_new(text.trim_start()).is_some() {
        app.state.history.merge(session, app.now.local);
    }
    app.state.history.push(session, &text, chips, app.now.local);
    if text.split_whitespace().next() == Some("/clear") {
        app.state.history.merge(session, app.now.local);
    }
    crate::app::cmd::save_state(app);
}
