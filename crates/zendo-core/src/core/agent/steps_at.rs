//! The steps of a turn under the cursor of the transcript (INTER-2, INTER-9, INTER-10): the group
//! finds the step in the rows of its view and in its thread, opens it, and gives its file and its
//! chip; the root asks with the key of the thread of the chat.
use super::transcript::Msg as TranscriptMsg;
use super::{Agent, Msg, Out};
use crate::core::shared::{At, Item, StepOutput};

/// The lines at the end of the output of a step that `a` puts into the question: a step keeps up
/// to 1 MB (ACT-16), more than a question takes (INTER-10, W2R-4).
const CHIP_LINES: usize = 200;

impl Msg {
    /// `o` or a click on a step of the thread `key`: the step under the cursor opens or closes; on
    /// the line of a run, all of its steps (INTER-2).
    pub fn toggle_step(key: String) -> Msg {
        Msg::ToggleStep(key)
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
        if self.view.selecting() {
            return None;
        }
        let (item, Some(j)) = self.step_at_cursor()? else {
            return None;
        };
        let u = match self.threads.get(key)?.items.get(item)? {
            Item::Tools { uses, .. } => uses.get(j)?,
            _ => return None,
        };
        let mut ctx = format!("A step of the agent in this chat: {}\n", u.title);
        ctx.extend(u.info.input.iter().map(|i| format!("Input: {i}\n")));
        ctx.extend(u.info.exit.iter().map(|c| format!("Exit code: {c}\n")));
        let skip = u.info.output.len().saturating_sub(CHIP_LINES);
        ctx.extend(u.info.output[skip..].iter().map(|l| format!("> {l}\n")));
        Some((u.title.clone(), ctx))
    }

    /// The step under the cursor in the thread `key` opens or closes, and the rows below it, which
    /// move, freeze again (INTER-2, PANES-56).
    pub(super) fn toggle_step(&mut self, key: String, at: At, out: &mut Vec<Out>) {
        let Some((item, step)) = self.step_at_cursor() else {
            return;
        };
        let tools = self.threads.get(&key).and_then(|t| t.items.get(item));
        if !matches!(tools, Some(Item::Tools { .. })) {
            return;
        }
        let msg = TranscriptMsg::Step { key, item, step };
        self.route(Msg::Transcript(msg), at, out);
        self.route(Msg::view_step_moved(), at, out);
    }
}

#[cfg(test)]
#[path = "steps_at_tests.rs"]
mod tests;
