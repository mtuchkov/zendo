//! What the agent group does itself with the questions and the side chats of its threads (ADR
//! 0048, rule 2; plan R1 part K): the error of a question that did not go and its way back into
//! the input (COMMAND-7, S72-10), the tab of a fork that the agent refuses (ASIDE-6), and the side
//! chats when the agent stops (ASIDE-24). The group reads its own threads, tabs and inputs.
use super::wish_input::drop_all;
use super::{Agent, Heard, Msg, NotSent, Out, sessions};
use crate::core::shared::agent::{Cmd, Event, SideOut, session_key};
use crate::core::shared::chip_text::{inline, shown_chip};
use crate::core::shared::input_out::InputOut;
use crate::core::shared::{At, Item, SESSIONS};

/// Why a copy that the agent made for a tab did not open (FORK-25).
const OF_OTHER: &str = "the copy that the agent made is not of the thread of this tab, so zendo did not open it: send the question again";

impl Agent {
    /// The question of the thread `key` did not go: the thread says why, and that the questions
    /// of its queue went back too; the root then takes the queue and ends the turn (COMMAND-7,
    /// S72-10).
    pub(super) fn not_sent(&mut self, not_sent: NotSent, at: At, out: &mut Vec<Out>) {
        let (key, why) = not_sent.into_parts();
        let after = if self.queued(&key) {
            "; the questions after it went back into the input too"
        } else {
            ""
        };
        let text = format!(
            "the question did not go, as the note was not saved ({why}): save the note, then send the question again{after}"
        );
        let error = Event::Error {
            key: Some(key.clone()),
            text,
        };
        self.route(Msg::Event(error), at, out);
        out.push(Out::Heard(Heard::NotSent { key }));
    }

    /// The last question of the thread `key` goes back into the input of the thread, else into
    /// the input of slot `fallback` (S72-10, CLAUDE-47).
    pub(super) fn question_back(&mut self, key: &str, fallback: usize, at: At, out: &mut Vec<Out>) {
        let Some(question) = self.last_question(key) else {
            return;
        };
        let slot = self.slot_of(key).unwrap_or(fallback);
        self.route(Msg::input_put_back(slot, question), at, out);
    }

    /// The agent cannot fork at all: the tab `key` closes, its questions and its draft go back
    /// into the input of its thread, and the thread says why (ASIDE-6).
    pub(super) fn side_refused(&mut self, key: String, text: String, at: At, out: &mut Vec<Out>) {
        let (Some(thread), Some(input)) =
            (self.side_session(&key).map(session_key), self.slot_of(&key))
        else {
            return;
        };
        let sent = self.unsend_side(&key, at, out);
        let queue = Msg::thread_take_queue(key.clone());
        let waiting = self.answer(queue, at, out, |o| match o {
            Out::Queued { parts, .. } => Some(parts),
            _ => None,
        });
        // The draft keeps its chips: their contexts and files go with their labels.
        let draft = self.answer(Msg::input_take_message(input), at, out, |o| match o {
            Out::Chat(InputOut::Message(q, chips)) => Some(inline(&q, &chips, shown_chip)),
            _ => None,
        });
        let back: Vec<String> = sent
            .into_iter()
            .chain(waiting.unwrap_or_default())
            .chain(draft)
            .filter(|t| !t.trim().is_empty())
            .collect();
        self.close_side_key(&key, at, out);
        if let (false, Some(slot)) = (back.is_empty(), self.slot_of(&thread)) {
            let put = Msg::input_put_back(slot, back.join("\n"));
            self.answer(put, at, out, drop_all);
        }
        self.route(Msg::thread_item(thread, Item::Error(text)), at, out);
    }

    /// The agent copied the session `from` into `id` for the tab `key`, as the answer `ticket`
    /// (`Event::Forked`).
    /// The copy of the last ask of the tab opens: the thread gets its session, and the root sends
    /// the first question that waited. A copy of another session goes, and the fork of the tab
    /// fails (ASIDE-18, FORK-25). An answer that the tab waits for no more goes unseen: the tab
    /// closed, or it asked again, and the runtime keeps only the last copy (TICKET-1).
    pub(super) fn forked(&mut self, e: Event, at: At, out: &mut Vec<Out>) {
        let Event::Forked {
            key,
            id,
            ticket,
            from,
            told,
        } = e
        else {
            return;
        };
        let msg = sessions::Msg::side_forked(key.clone(), ticket, from, told);
        let verdict = self.sessions_update(msg, at);
        match verdict.first() {
            Some(sessions::Out::Sides(SideOut::ForkCame(_))) => {
                self.route(Msg::thread_session(key.clone(), id, false), at, out);
                out.push(Out::Heard(Heard::Session { key }));
            }
            Some(sessions::Out::Sides(SideOut::ForkOfOther(_))) => {
                self.route(Msg::send(Cmd::Forget { key: key.clone() }), at, out);
                let error = Event::Error {
                    key: Some(key),
                    text: OF_OTHER.into(),
                };
                self.route(Msg::Event(error), at, out);
            }
            _ => {}
        }
    }

    /// The agent stopped, and the forks with it. Each side chat stays (ASIDE-24); its next
    /// question goes to a new read-only fork of its own session, so that it keeps its history and
    /// can never edit (ASIDE-2). A first question that waited for its fork goes back into its
    /// input.
    pub(super) fn reopen_sides(&mut self, at: At, out: &mut Vec<Out>) {
        let tabs: Vec<(String, bool)> = (0..SESSIONS)
            .flat_map(|s| self.side_tabs(s))
            .map(|tab| (tab.key, tab.fork.is_some()))
            .collect();
        for (key, fork) in tabs {
            if let (Some(text), Some(slot)) = (self.unsend_side(&key, at, out), self.slot_of(&key))
            {
                self.answer(Msg::input_put_back(slot, text), at, out, drop_all);
            }
            if fork {
                continue;
            }
            if let Some(old) = self.thread_session(&key) {
                self.route(Msg::thread_unsession(key.clone()), at, out);
                self.answer(Msg::side_refork(key, old), at, out, drop_all);
            }
        }
    }

    /// The first question of the tab `key` leaves its thread, which waits no more: its text, then
    /// the questions that waited behind it, in the order of the user; none when the fork was not
    /// being made.
    fn unsend_side(&mut self, key: &str, at: At, out: &mut Vec<Out>) -> Option<String> {
        let pending = Msg::side_take_pending(key.to_string());
        let first = self.answer(pending, at, out, |o| match o {
            Out::SidePending(first) => Some(*first),
            _ => None,
        })?;
        let unsend = Msg::thread_unsend(key.to_string(), first.question);
        self.answer(unsend, at, out, |o| match o {
            Out::Unsent { parts, .. } => Some(parts.join("\n")),
            _ => None,
        })
    }

    /// The tab `key` closes: the agent forgets its session, and its thread goes.
    fn close_side_key(&mut self, key: &str, at: At, out: &mut Vec<Out>) {
        let forget = Cmd::Forget {
            key: key.to_string(),
        };
        self.route(Msg::send(forget), at, out);
        self.route(Msg::thread_remove(key.to_string()), at, out);
        self.answer(Msg::side_close(key.to_string()), at, out, drop_all);
    }

    /// The slot of the chat input of the thread `key`: of its tab, or of its agent session.
    fn slot_of(&self, key: &str) -> Option<usize> {
        self.side_tab(key)
            .map(|tab| tab.input)
            .or_else(|| (0..SESSIONS).find(|n| session_key(*n) == key))
    }
}

#[cfg(test)]
#[path = "sides_back_tests.rs"]
mod tests;
