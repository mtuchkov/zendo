//! The constructors of the messages of the conversation, which the agent group calls, so that it
//! names no message of a child of the group (COMP-2, COMP-5).
use super::chat_input::Msg as ChatMsg;
use super::transcript::lay::Known;
use super::transcript::{Msg as TranscriptMsg, ViewMsg};
use super::{Msg, hold, images};
use crate::core::shared::ToolUse;
use crate::core::shared::agent::{AfterFacts, Command, NameMsg};
use std::path::PathBuf;
use std::time::Instant;

impl Msg {
    /// `ctrl-o` while the chat of agent session `n` answers (HANDOFF-1, HANDOFF-2).
    pub(in crate::core::agent) fn hold_start(n: usize, at: Instant) -> Msg {
        Msg::Hold(hold::Msg::Start { n, at })
    }

    /// `ctrl-o` in the waiting view: a second one within 5 s stops the turn (HANDOFF-4).
    pub(in crate::core::agent) fn hold_again(at: Instant) -> Msg {
        Msg::Hold(hold::Msg::Again(at))
    }

    /// The leave key, or a key of another session (HANDOFF-9, HANDOFF-10).
    pub(in crate::core::agent) fn hold_leave() -> Msg {
        Msg::Hold(hold::Msg::Leave)
    }

    /// The turn of agent session `n` ended (HANDOFF-3).
    pub(in crate::core::agent) fn hold_turn_ended(n: usize) -> Msg {
        Msg::Hold(hold::Msg::TurnEnded(n))
    }

    /// The time is `at`: a stopped turn that did not end within 5 s (HANDOFF-6).
    pub(in crate::core::agent) fn hold_tick(at: Instant) -> Msg {
        Msg::Hold(hold::Msg::Tick(at))
    }
}

impl Msg {
    /// A cycle of the thread `key` at `width`: its rows follow the width, and a part of its
    /// guessed items is counted (MODEL-7, VIEW-4).
    pub(in crate::core::agent) fn transcript_fit(key: String, width: usize) -> Msg {
        Msg::Transcript(TranscriptMsg::Fit { key, width })
    }

    /// The thread `key` is laid again `width` wide when its rows are of another width, or while
    /// the transcript holds its rows (`hold`) (MODEL-7, PANES-51).
    pub(in crate::core::agent) fn transcript_refit(key: String, width: usize, hold: bool) -> Msg {
        Msg::Transcript(TranscriptMsg::Refit { key, width, hold })
    }

    /// Lay the items of the window of the thread `key`, `w` wide, in a view of `h` rows, and of a
    /// screen around it, until no row moves (LAYOUT-3, PANES-58, PANES-60).
    pub(in crate::core::agent) fn settle_window(key: String, (w, h): (usize, usize)) -> Msg {
        Msg::Transcript(TranscriptMsg::SettleWindow { key, w, h })
    }

    /// Lay the items of the last `h` rows of the thread `key`, until no row moves (HANDOFF-1).
    pub(in crate::core::agent) fn settle_tail(key: String, h: usize) -> Msg {
        Msg::Transcript(TranscriptMsg::SettleTail { key, h })
    }
}

impl Msg {
    /// `o` or a click on a step of the thread `key`: the step under the cursor opens or closes; on
    /// the line of a run, all of its steps (INTER-2).
    pub(in crate::core::agent) fn toggle_step(key: String) -> Msg {
        Msg::View(ViewMsg::ToggleStep(key))
    }

    /// A click on a step of the thread `key`: on the file of the step, the file opens at its line
    /// (INTER-9); on another part of the step, the step opens or closes (INTER-2).
    pub(in crate::core::agent) fn click_step(key: String) -> Msg {
        Msg::View(ViewMsg::ClickStep(key))
    }
}

/// The events of the agent for the threads and the images, and what the agent group routes back.
impl Msg {
    /// The news of the thread `key`: an event of the agent came for it (ACT-2).
    pub(in crate::core::agent) fn thread_news(key: String) -> Msg {
        Msg::Transcript(TranscriptMsg::News { key })
    }

    /// The user wrote `text` in the thread `key`, as the agent tells it.
    pub(in crate::core::agent) fn thread_user(key: String, text: String) -> Msg {
        Msg::Transcript(TranscriptMsg::User { key, text })
    }

    /// The agent wrote `text` in the thread `key`.
    pub(in crate::core::agent) fn thread_text(key: String, text: String) -> Msg {
        Msg::Transcript(TranscriptMsg::Text { key, text })
    }

    /// The agent thinks in the thread `key`.
    pub(in crate::core::agent) fn thread_thought(key: String) -> Msg {
        Msg::Transcript(TranscriptMsg::Thought { key })
    }

    /// A message of the history of the thread `key`: of the user, or of the agent.
    pub(in crate::core::agent) fn thread_replay(key: String, user: bool, text: String) -> Msg {
        Msg::Transcript(TranscriptMsg::Replay { key, user, text })
    }

    /// A tool call of the agent in the thread `key`.
    pub(in crate::core::agent) fn thread_tool(key: String, tool: ToolUse) -> Msg {
        Msg::Transcript(TranscriptMsg::Tool { key, tool })
    }

    /// The turn of the thread `key` did not stop in time (HANDOFF-6).
    pub(in crate::core::agent) fn thread_late(key: String) -> Msg {
        Msg::Transcript(TranscriptMsg::Late { key })
    }

    /// The late turn of the thread `key` ended: it takes messages again (HANDOFF-6).
    pub(in crate::core::agent) fn thread_undrop(key: String) -> Msg {
        Msg::Transcript(TranscriptMsg::Undrop(key))
    }

    /// The slash commands of the agent for the chat inputs (CLAUDE-28).
    pub(in crate::core::agent) fn chat_commands(list: Vec<Command>) -> Msg {
        Msg::Chat(ChatMsg::Commands(list))
    }

    /// The tab whose chat input is the slot `input` went, and its input with it (ASIDE-12).
    pub(in crate::core::agent) fn chat_forget(input: usize) -> Msg {
        Msg::Chat(ChatMsg::Forget(input))
    }

    /// The question for the name of agent session `n`, whose Claude session is `id`, with the
    /// names that the other sessions took, `taken` (NAMES-2, NAMES-17).
    pub(in crate::core::agent) fn name_question(n: usize, id: String, taken: Vec<String>) -> Msg {
        Msg::Names(NameMsg::Question { n, id, taken })
    }

    /// The agent sessions with no name, each with its Claude session: those whose conversation
    /// has something to name are due (NAMES-1).
    pub(in crate::core::agent) fn names_due(unnamed: Vec<(usize, String)>) -> Msg {
        Msg::Names(NameMsg::Due(unnamed))
    }

    /// The text `text` of the throwaway session `key` that names an image (CLAUDE-38).
    pub(in crate::core::agent) fn image_text(key: String, text: String) -> Msg {
        Msg::Images(images::Msg::Text { key, text })
    }

    /// The throwaway session `key` that names an image ended; `ok`: with no error (CLAUDE-38).
    pub(in crate::core::agent) fn image_ended(key: String, ok: bool) -> Msg {
        Msg::Images(images::Msg::Ended { key, ok })
    }

    /// The light model answered `answer` for the name of the image at `path` (CLAUDE-37).
    pub(in crate::core::agent) fn image_answer(path: PathBuf, answer: String) -> Msg {
        Msg::Images(images::Msg::Answer { path, answer })
    }

    /// No light model answered for the name of the image at `path` (CLAUDE-38).
    pub(in crate::core::agent) fn image_unasked(path: PathBuf) -> Msg {
        Msg::Images(images::Msg::Unasked(path))
    }

    /// The rows after the items of the thread `key`, `w` wide, laid by the view from the facts of
    /// the root and from what the agent group knows (`known`) at `now`: those of the chat pane
    /// (`pane`), else those of the session view that waits (MODEL-7, HANDOFF-1).
    pub(in crate::core::agent) fn view_lay(
        (key, w, pane): (String, usize, bool),
        facts: Box<AfterFacts>,
        known: Known,
        now: Instant,
    ) -> Msg {
        Msg::View(match pane {
            true => ViewMsg::LayAfter {
                key,
                w,
                facts,
                known,
                now,
            },
            false => ViewMsg::LayTail {
                key,
                w,
                facts,
                known,
                now,
            },
        })
    }
}
