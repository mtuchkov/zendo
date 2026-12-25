//! The steps of a turn under the cursor of the transcript (INTER-2, INTER-9, INTER-10): the view
//! finds the step in its rows and in the thread, and decides its toggle and its click; the group
//! gives its file and its chip, and the root asks with the key of the thread of the chat.
use super::transcript::ViewMsg;
use super::{Agent, Msg};
use crate::core::shared::StepOutput;

impl Msg {
    /// `o` or a click on a step of the thread `key`: the step under the cursor opens or closes; on
    /// the line of a run, all of its steps (INTER-2).
    pub fn toggle_step(key: String) -> Msg {
        Msg::View(ViewMsg::ToggleStep(key))
    }

    /// A click on a step of the thread `key`: on the file of the step, the file opens at its line
    /// (INTER-9); on another part of the step, the step opens or closes (INTER-2).
    pub fn click_step(key: String) -> Msg {
        Msg::View(ViewMsg::ClickStep(key))
    }
}

impl Agent {
    /// The item and the step at the row of the cursor of the transcript; no step for the line of
    /// a run (INTER-2).
    pub fn step_at_cursor(&self) -> Option<(usize, Option<usize>)> {
        self.view.step_at_cursor(&self.threads)
    }

    /// The file of the step of the thread `key` under the cursor, its line and the output that it
    /// kept, when the cursor is on the file in its row (INTER-9, INTER-15).
    pub fn step_file_under_cursor(
        &self,
        key: &str,
    ) -> Option<(String, Option<u32>, Option<StepOutput>)> {
        self.view.step_file_at(&self.threads, key)
    }

    /// The title of the step of the thread `key` under the cursor, and what `a` puts into the
    /// question for it: its title, its input, its exit code and the end of its output; none
    /// without a step or while the transcript selects (INTER-10).
    pub fn step_chip(&self, key: &str) -> Option<(String, String)> {
        self.view.step_chip(&self.threads, key)
    }
}

#[cfg(test)]
#[path = "steps_at_tests.rs"]
mod tests;
