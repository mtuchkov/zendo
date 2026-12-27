//! The mark of "say it here" and the question that answers at it (NOTE-25, NOTE-27): the first
//! question that the user sends from the chat input of the thread of the mark. Only the end of the
//! turn of that question ends the mark: not the end of a turn that ran before it, nor of a turn
//! of a question that the user did not send, such as a message of the board.
use super::{Say, Writer};

/// Where the question of the mark is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Asked {
    /// The user did not send it yet.
    Not,
    /// The user sends it now: the next number of its thread is its number.
    Sending,
    /// It has the number `n` (`Outgoing::n`, RESP-1).
    Number(usize),
}

impl Writer {
    pub fn say(&self) -> Option<&Say> {
        self.say.as_ref()
    }

    pub(in crate::core::docs::editing::editor) fn start_say(&mut self, say: Say) {
        (self.say, self.say_asked) = (Some(say), Asked::Not);
    }

    pub(in crate::core::docs::editing::editor) fn end_say(&mut self) {
        (self.say, self.say_asked) = (None, Asked::Not);
    }

    /// The user sends a question from the chat input of the thread `key`.
    pub(in crate::core::docs::editing::editor) fn say_sent(&mut self, key: &str) {
        if self.say_in(key) && self.say_asked == Asked::Not {
            self.say_asked = Asked::Sending;
        }
    }

    /// The question that came to the thread `key` has the number `n`.
    pub(in crate::core::docs::editing::editor) fn say_numbered(&mut self, key: &str, n: usize) {
        if self.say_in(key) && self.say_asked == Asked::Sending {
            self.say_asked = Asked::Number(n);
        }
    }

    /// The turn of the question `n` of the thread `key` ended; none: a turn without a number.
    pub(in crate::core::docs::editing::editor) fn say_turn_ended(
        &mut self,
        key: &str,
        n: Option<usize>,
    ) {
        if self.say_in(key) && n.is_some_and(|n| self.say_asked == Asked::Number(n)) {
            self.end_say();
        }
    }

    /// The questions `ns` of the thread `key` went back into the chat input: when the question of
    /// the mark is one of them, the next question that the user sends there is its question.
    pub(in crate::core::docs::editing::editor) fn say_withdrawn(
        &mut self,
        key: &str,
        ns: &[usize],
    ) {
        if self.say_in(key) && matches!(self.say_asked, Asked::Number(n) if ns.contains(&n)) {
            self.say_asked = Asked::Not;
        }
    }

    /// The mark is on, for the thread `key`.
    fn say_in(&self, key: &str) -> bool {
        self.say.as_ref().is_some_and(|say| say.key == key)
    }
}
