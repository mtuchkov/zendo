//! Keys of the chat input.
use super::*;
use crate::keys::ChatAct;

impl App {
    pub(crate) fn key_panel(&mut self, k: KeyEvent, act: Option<ChatAct>) {
        if act != Some(ChatAct::Back) && self.question_key(&k, act) {
            return;
        }
        let key = self.key();
        let busy = self.threads.get(&key).is_some_and(|t| t.busy.is_some());
        match act {
            Some(ChatAct::Back) if busy => self.stop_answer(key),
            Some(ChatAct::Back) if self.writer.say().is_some() => {
                self.writer.end_say();
                self.composer_mut().input_mut().take();
                self.composer_mut().drop_context();
                self.focus = Focus::Note;
            }
            Some(ChatAct::Back) => {
                if self.composer_mut().input_mut().is_empty() {
                    self.threads.hide();
                    self.threads.unpin();
                    self.composer_mut().clear_chips();
                }
                self.focus = Focus::Note;
            }
            Some(ChatAct::NewThread) => self.new_thread(key),
            Some(ChatAct::Handoff) => self.open_cli(),
            Some(ChatAct::InsertOutput) => self.insert_output(),
            Some(ChatAct::ScrollUp) => self.threads.scroll_by(true, self.view_height() / 2),
            Some(ChatAct::ScrollDown) => self.threads.scroll_by(false, self.view_height() / 2),
            // `\` and Enter is a new line in every terminal, as in Claude Code: a terminal without the
            // kitty keyboard protocol sends Shift-Enter as a plain Enter.
            Some(ChatAct::Send) if self.composer().ends_with_backslash() => {
                self.composer_mut().input_mut().backspace();
                self.composer_mut().input_mut().enter(true);
            }
            // In a code block, and after the fence that opens it, Enter is a new line (TEXT-10).
            Some(ChatAct::Send) if self.composer().in_code() => self.composer_mut().input_mut().enter(true),
            Some(ChatAct::Send | ChatAct::SendNow) if self.cli.running(self.state.session.min(SESSIONS - 1)) => self.send_to_claude_code(),
            Some(ChatAct::Send | ChatAct::SendNow) => {
                self.remember_input();
                self.send_input();
            }
            // A key with a modifier and no action edits as its plain key: `shift-backspace` (TEXT-1).
            // Up and down only move the cursor then: the history is for the plain keys (HISTORY-5).
            None => match self.keys.get::<ChatAct>(&crate::keys::plain(&k)).filter(|_| crate::keys::typed(&k).is_none()) {
                Some(a @ (ChatAct::Up | ChatAct::Down)) => {
                    let w = self.input_width().max(10);
                    self.composer_mut().input_mut().vertical(if a == ChatAct::Up { -1 } else { 1 }, w);
                }
                Some(a @ (ChatAct::Left | ChatAct::Right | ChatAct::Backspace | ChatAct::Delete)) => self.chat_input_msg(self.input_act(a)),
                _ => {
                    if let Some(c) = crate::keys::typed(&k) {
                        self.chat_input_msg(crate::core::chat_input::Msg::Type { c, today: self.now.today(), dates: self.machine.dates });
                    }
                }
            },
            Some(a) => self.chat_input_msg(self.input_act(a)),
        }
        self.update_at();
        self.composer_mut().update_slash();
    }

    /// `enter` while Claude Code runs in the session: the input goes to Claude Code (SESSIONS-4).
    /// A command of zendo does not go: zendo cannot start a new thread there, keeps the command
    /// in the input and says why (CLAUDE-28, HISTORY-11).
    fn send_to_claude_code(&mut self) {
        if fresh::strip_new(self.composer().input().text().trim_start()).is_some() {
            self.cli_blocks();
            return;
        }
        self.remember_input();
        self.send_to_cli();
    }

    /// `esc` while the agent answers: stop it, and put the queued questions back into the input
    /// (CLAUDE-34).
    fn stop_answer(&mut self, key: String) {
        self.cancel_question(&key);
        self.link.send(agent::Cmd::Cancel { key: key.clone() });
        self.queue_to_input(&key);
    }

    /// The queued questions of a thread go back into the chat input, before what it holds.
    pub(crate) fn queue_to_input(&mut self, key: &str) {
        let Some(t) = self.threads.get_mut(key).filter(|t| !t.queue.is_empty()) else { return };
        let parts: Vec<String> = t.queue.drain(..).map(|o| o.question).collect();
        // The input of the session of the thread, also while another one is active (CLAUDE-47).
        let n = (0..SESSIONS).find(|n| session_key(*n) == key).unwrap_or(self.state.session);
        self.chat.composer_mut(n).put_back(&parts.join("\n"));
    }

    fn new_thread(&mut self, key: String) {
        // The messages of the old thread go into the common history (HISTORY-2).
        self.state.history.merge(self.state.session.min(SESSIONS - 1), self.now.local);
        self.fresh_thread(&key);
        self.flash("new thread");
    }

    /// A message of the chat input: the parent gives it the width and the history, and does
    /// the clipboard, the templates and the shared edits (COMP-3, COMP-7).
    fn chat_input_msg(&mut self, msg: crate::core::chat_input::Msg) {
        use crate::core::chat_input::Out;
        for out in self.composer_mut().edit(msg) {
            match out {
                Out::Paste => {
                    self.held.hold(self.now.instant);
                    self.out.push(Cmd::ReadClipboard { into: PasteInto::Chat });
                }
                Out::Templates => self.pick_template(),
                Out::Shared(a) => drop(text_edit::rich_action(self.chat.composer_mut(self.state.session).input_mut(), a.name(), &mut self.pointer)),
            }
        }
    }

    /// An action of `[chat]` on the input, with its width and the history of the session.
    fn input_act(&self, act: ChatAct) -> crate::core::chat_input::Msg {
        let history = self.state.history.list(self.state.session.min(SESSIONS - 1));
        crate::core::chat_input::Msg::Act { act, width: self.input_width().max(10), history }
    }

    /// The message that goes now goes into the history of the active session, with its text
    /// chips (HISTORY-1, HISTORY-7). `/clear` starts a new conversation, as `ctrl-n` does: the
    /// history of the session goes into the common history (HISTORY-2); `/new` goes first into the
    /// history of the new thread (HISTORY-8).
    fn remember_input(&mut self) {
        let (text, chips) = self.composer_mut().history_entry();
        let session = self.state.session.min(SESSIONS - 1);
        if fresh::strip_new(text.trim_start()).is_some() {
            self.state.history.merge(session, self.now.local);
        }
        self.state.history.push(session, &text, chips, self.now.local);
        if text.split_whitespace().next() == Some("/clear") {
            self.state.history.merge(session, self.now.local);
        }
        self.save_state();
    }
}
