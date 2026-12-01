//! What the board tells the chats: the messages that it delivers, the fuse, the watched messages
//! and the question of the session of a task without a target; the board decides them
//! (BOARD-1 to BOARD-3, BOARD-6, BOARD-10, BOARD-11, BOARD-37).
use super::*;
use crate::agent::{Pick, Question};
use crate::board::{FUSE, Msg, label, tagged};

impl App {
    /// Send `msgs` to session `r` as one question: to Claude Code while it runs, else to the
    /// current thread of the chat, which opens if no agent runs (BOARD-2, BOARD-8, BOARD-9).
    pub(crate) fn board_send(&mut self, r: usize, msgs: &[Msg]) {
        let shown = msgs.iter().map(|m| label(m, &self.session_name(m.from).unwrap_or_default())).collect::<Vec<_>>().join("\n");
        let tags = msgs.iter().map(tagged).collect::<Vec<_>>().join("\n\n");
        let key = session_key(r);
        if self.agent.cli.running(r) {
            return board_send_cli(self, r, &shown, &tags);
        }
        self.ensure_agent();
        let mut text = String::new();
        if !self.agent.threads.get(&key).is_some_and(|t| t.primed) {
            text.push_str(self.files.prompt_text());
            text.push_str("\n\n");
        }
        text.push_str(&self.board_posts_context(r));
        text.push_str(&tags);
        let n = self.agent.threads.number();
        self.dispatch(key, Outgoing { question: shown, text, attach: Vec::new(), sent: None, command: false, n, fresh: false });
        if !super::attention::sees(self, r) {
            self.attention_msg(crate::core::attention::Msg::Blink { slot: r, at: self.now.instant });
        }
    }

    /// The fuse holds the messages of session `r`: its chat tells the user once (BOARD-37).
    pub(super) fn board_held(&mut self, r: usize) {
        self.transcript_msg(crate::core::transcript::Msg::Item { key: session_key(r), item: Item::Info(format!("the board started {FUSE} turns in a row: messages from other sessions wait until you ask a question")), now: self.now.instant });
        self.turn_ended(r);
    }

    /// A message that a watch printed shows in the chat of its session (BOARD-21).
    pub(super) fn board_show_watched(&mut self, r: usize, m: &Msg) {
        let shown = format!("{} · watched", label(m, &self.session_name(m.from).unwrap_or_default()));
        self.transcript_msg(crate::core::transcript::Msg::Item { key: session_key(r), item: Item::User(shown), now: self.now.instant });
    }

    /// A task without a target: its chat asks the user which session takes it (BOARD-10).
    pub(super) fn board_ask(&mut self, request: u64, m: &Msg) {
        let choices = (0..SESSIONS).filter(|n| *n != m.from).map(|n| (n.to_string(), board_choice_title(self, n))).collect();
        let q = Question { field: "session".into(), text: format!("Session {} hands off a task. Which session takes it?\n\n{}", m.from, m.text), choices, many: false, other: None };
        self.transcript_msg(crate::core::transcript::Msg::Item { key: session_key(m.from), item: Item::Question(Box::new(Ask::new(request, vec![q]))), now: self.now.instant });
        self.turn_ended(m.from);
    }

    /// The answer to a question of the board: the chosen session, or `esc`. True when `request`
    /// was a question of the board (BOARD-10, BOARD-12).
    pub(crate) fn board_reply(&mut self, request: u64, picks: Option<&[Pick]>) -> bool {
        let to = picks.and_then(|p| p.first()).and_then(|p| p.values.first()).and_then(|v| v.parse().ok());
        let outs = self.agent.board.update(crate::core::board_link::Msg::Reply { request, to });
        outs.iter().any(|out| matches!(out, crate::core::board_link::Out::Replied))
    }
}

/// The messages go to Claude Code, which queues them while it works (BOARD-8).
fn board_send_cli(app: &mut App, r: usize, shown: &str, text: &str) {
    app.agent.cli.paste(r, text, true, true);
    let (sent, shown) = (crate::session::plain(text), shown.to_string());
    app.transcript_msg(crate::core::transcript::Msg::ToCli { key: session_key(r), sent, shown, info: false, now: app.now.instant });
}

fn board_choice_title(app: &App, n: usize) -> String {
    let name = app.session_name(n).map(|s| format!(" · {s}")).unwrap_or_default();
    format!("session {n}{name} · {}", app.board_state_name(n))
}
