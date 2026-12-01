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
                Some(a @ (ChatAct::Left | ChatAct::Right | ChatAct::Backspace | ChatAct::Delete)) => self.input_action(a),
                _ => self.input_key(k),
            },
            Some(a) => self.input_action(a),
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

    /// The edit actions of the chat input; the shared ones are in `text_edit.rs` (TEXT-4, TEXT-5).
    fn input_action(&mut self, a: ChatAct) {
        let w = self.input_width().max(10);
        match a {
            ChatAct::Newline => self.composer_mut().input_mut().enter(true),
            // The clear can be undone; the chips stay for their labels (UNDO-1).
            ChatAct::Clear => self.composer_mut().input_mut().clear_text(),
            ChatAct::Paste => {
                self.held.hold(self.now.instant);
                self.out.push(Cmd::ReadClipboard { into: PasteInto::Chat });
            }
            ChatAct::Templates => self.pick_template(),
            ChatAct::SelectUp => self.composer_mut().input_mut().select_with(|e| e.vertical(-1, w)),
            ChatAct::SelectDown => self.composer_mut().input_mut().select_with(|e| e.vertical(1, w)),
            // A chip is one unit for the moves and the deletes.
            ChatAct::Left | ChatAct::Right | ChatAct::Backspace | ChatAct::Delete if self.composer().input().selection().is_none() && self.composer_mut().chip_key(a) => {}
            // On the edge of the input, up and down take the messages before (HISTORY-1).
            ChatAct::Up | ChatAct::Down if self.recall(a == ChatAct::Up, w) => {}
            ChatAct::Backspace => self.composer_mut().input_mut().delete_selection_or(Editor::backspace),
            ChatAct::Delete => self.composer_mut().input_mut().delete(),
            ChatAct::Left => self.composer_mut().input_mut().left(),
            ChatAct::Right => self.composer_mut().input_mut().right(),
            ChatAct::Up => self.composer_mut().input_mut().vertical(-1, w),
            ChatAct::Down => self.composer_mut().input_mut().vertical(1, w),
            _ => drop(text_edit::rich_action(self.chat.composer_mut(self.state.session).input_mut(), a.name(), &mut self.pointer)),
        }
    }

    /// A key with no action: the char that it types in the chat input.
    fn input_key(&mut self, k: KeyEvent) {
        let Some(c) = crate::keys::typed(&k) else { return };
        let (today, dates) = (self.now.today(), self.machine.dates);
        let e = self.composer_mut().input_mut();
        e.type_over(c);
        if c == '/' {
            Self::slashes_to_date(e, today, dates);
        }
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

    /// `up` on the first row or `down` on the last row: the history of the session (HISTORY-5).
    /// False when the cursor can move, or the history has nothing there.
    fn recall(&mut self, back: bool, w: usize) -> bool {
        if !self.composer().input().on_edge(if back { -1 } else { 1 }, w) {
            return false;
        }
        let list = self.state.history.list(self.state.session.min(SESSIONS - 1));
        if back { self.composer_mut().recall_back(&list) } else { self.composer_mut().recall_forward(&list) }
    }
}
