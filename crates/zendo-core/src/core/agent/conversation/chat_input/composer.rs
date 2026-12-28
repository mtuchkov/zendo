//! What goes into the next question: the chat input, its chips and attachments, the suggestions
//! under it, and the context that the question brings (ADR 0008). The composer does not see the
//! app. The chips are in `chips.rs`, the suggestions in `slash.rs` and `at.rs`.
use crate::core::shared;
use crate::core::shared::Chip;
use crate::core::shared::DELTA_QUESTION;
use crate::core::shared::agent::Attachment;
use crate::core::shared::chip_text::shown_chip;
use crate::core::shared::history::Sent;
use crate::core::shared::question::Question;
use crate::text::editor::Editor;
#[cfg(test)]
use at::AtKey;
use at::AtPick;
use slash::Slash;
use std::collections::BTreeSet;
use std::mem;
use std::path::PathBuf;
use std::time::Instant;

pub struct Composer {
    input: Editor,
    /// Selections added to the chat: the label in the input, and the text that goes as context.
    chips: Vec<Chip>,
    /// Files and images for the next prompt.
    attach: Vec<Attachment>,
    slash: Slash,
    /// `@` in the input: the file suggestions under it.
    at: Option<AtPick>,
    /// The files of the repository while the suggestions are open.
    at_files: Option<Vec<PathBuf>>,
    /// The model asked the runtime for the files of the repository.
    at_asked: bool,
    /// `ctrl-t`: the next suggestions show only templates.
    at_templates: bool,
    /// Text attached to the next question, e.g. the delta.
    context: Option<String>,
    /// The question sent when the input is empty and there is a context.
    default: Option<String>,
    /// What the context is, for the input placeholder: "the changes", "the selection".
    about: &'static str,
    /// The last `alt-o`: the index of its terminal, and the input before it (TERM-28).
    pick: Option<(usize, Vec<String>, usize, usize)>,
    /// `up` in the history: the index of the message on show, and the input before the first `up`
    /// (HISTORY-5, HISTORY-6).
    recall: Option<(usize, Editor, Vec<Chip>)>,
    /// The chip window and the last click on a chip (CLAUDE-48).
    pub(in crate::core::agent::conversation::chat_input::composer) view: Option<ChipView>,
    /// The file of a chip that the runtime opens: the answer for the last one counts.
    opening: shared::Latest<()>,
    last_click: Option<(String, Instant)>,
    /// The chat tools under the input (TOOLS-1 to TOOLS-12).
    pub(in crate::core::agent::conversation::chat_input::composer) tools: tools::Tools,
}

impl Default for Composer {
    fn default() -> Self {
        Self {
            input: Editor::new(""),
            chips: Vec::new(),
            attach: Vec::new(),
            slash: Slash {
                commands: slash::with_own(Vec::new()),
                ..Slash::default()
            },
            at: None,
            at_files: None,
            at_asked: false,
            at_templates: false,
            context: None,
            default: None,
            about: "",
            pick: None,
            recall: None,
            view: None,
            opening: shared::Latest::new(()),
            last_click: None,
            tools: Default::default(),
        }
    }
}

impl Composer {
    pub fn input(&self) -> &Editor {
        &self.input
    }

    /// The editor of the input, for the keys that edit it.
    pub(in crate::core::agent::conversation::chat_input::composer) fn input_mut(
        &mut self,
    ) -> &mut Editor {
        &mut self.input
    }

    /// The char before the cursor is `\\`: `enter` after it is a new line.
    pub fn ends_with_backslash(&self) -> bool {
        let e = &self.input;
        e.col > 0 && e.lines[e.row].chars().nth(e.col - 1) == Some('\\')
    }

    /// The cursor is in a code block of the input, or at the end of the fence that opens one:
    /// `enter` there is a new line (TEXT-10).
    pub fn in_code(&self) -> bool {
        self.input.in_fence() || self.input.opens_fence()
    }

    /// The chat tools: the cursor on them and the choice of the open document.
    pub fn tools(&self) -> &tools::Tools {
        &self.tools
    }

    pub fn chips(&self) -> &[Chip] {
        &self.chips
    }

    pub(in crate::core::agent::conversation::chat_input::composer) fn clear_chips(&mut self) {
        self.chips.clear();
    }

    /// An empty input without chips.
    pub(in crate::core::agent::conversation::chat_input::composer) fn clear(&mut self) {
        self.input.take();
        self.chips.clear();
        self.recall = None;
    }

    /// `up` on the first row: the message before in `history`, the oldest first, with its text
    /// chips and the cursor on the first row. False when there is none (HISTORY-5, HISTORY-7).
    pub(in crate::core::agent::conversation::chat_input::composer) fn recall_back(
        &mut self,
        history: &[Sent],
    ) -> bool {
        let at = self.recall.as_ref().map_or(history.len(), |(i, ..)| *i);
        let Some(i) = at.checked_sub(1).filter(|i| *i < history.len()) else {
            return false;
        };
        let (_, input, chips) = self
            .recall
            .take()
            .unwrap_or_else(|| (0, self.input.clone(), self.chips.clone()));
        self.recall = Some((i, input, chips));
        self.show_sent(&history[i]);
        true
    }

    /// The text of the message of the history that shows after `up`, for the waiting messages of
    /// the thread (INTER-14).
    pub(in crate::core::agent::conversation::chat_input::composer) fn recall_shown(
        &self,
        history: &[Sent],
    ) -> Option<String> {
        let (i, ..) = self.recall.as_ref()?;
        history.get(*i).map(|s| s.text.trim().to_string())
    }

    /// `down` on the last row: the next message, with the cursor at its end; after the newest, the
    /// input and the chips from before the first `up` (HISTORY-6). False when no recall is on.
    pub(in crate::core::agent::conversation::chat_input::composer) fn recall_forward(
        &mut self,
        history: &[Sent],
    ) -> bool {
        let Some((i, input, chips)) = self.recall.take() else {
            return false;
        };
        let Some(next) = history.get(i + 1) else {
            (self.input, self.chips) = (input, chips);
            return true;
        };
        self.show_sent(next);
        let row = self.input.lines.len() - 1;
        (self.input.row, self.input.col) = (row, self.input.lines[row].chars().count());
        self.recall = Some((i + 1, input, chips));
        true
    }

    /// A message of the history in the input: its text, and its text chips as chips again.
    fn show_sent(&mut self, m: &Sent) {
        self.input = Editor::new(&m.text);
        self.chips = m
            .chips
            .iter()
            .map(|c| Chip {
                label: c.label.clone(),
                context: Some(c.text.clone()),
                attach: None,
            })
            .collect();
    }

    pub fn slash(&self) -> &Slash {
        &self.slash
    }

    pub fn at(&self) -> Option<&AtPick> {
        self.at.as_ref()
    }

    /// Close the suggestions under the input.
    pub(in crate::core::agent::conversation::chat_input::composer) fn close_picks(&mut self) {
        self.at = None;
        self.slash.open = false;
    }

    /// Another key came: the next `alt-o` starts with the first terminal again.
    pub(in crate::core::agent::conversation::chat_input::composer) fn drop_pick(&mut self) {
        self.pick = None;
    }

    /// `alt-o` with `n` terminals that have a result: the index of the terminal to take. A second
    /// `alt-o` puts the input back as it was before the first, and takes the next terminal.
    pub(in crate::core::agent::conversation::chat_input::composer) fn next_pick(
        &mut self,
        n: usize,
    ) -> usize {
        let next = match self.pick.take() {
            Some((i, lines, row, col)) => {
                (self.input.lines, self.input.row, self.input.col) = (lines, row, col);
                (i + 1) % n
            }
            None => 0,
        };
        self.pick = Some((
            next,
            self.input.lines.clone(),
            self.input.row,
            self.input.col,
        ));
        next
    }

    pub fn has_context(&self) -> bool {
        self.context.is_some()
    }

    pub fn about(&self) -> &'static str {
        self.about
    }

    /// Text that goes with the next question.
    pub(in crate::core::agent::conversation::chat_input::composer) fn set_context(
        &mut self,
        context: String,
    ) {
        self.context = Some(context);
    }

    pub(in crate::core::agent::conversation::chat_input::composer) fn drop_context(&mut self) {
        self.context = None;
    }

    /// The question that goes when the user writes none, and what the context is about.
    pub(in crate::core::agent::conversation::chat_input::composer) fn set_default(
        &mut self,
        question: String,
        about: &'static str,
    ) {
        (self.default, self.about) = (Some(question), about);
    }

    /// The context for the question that goes now; the default question goes away with it.
    pub(in crate::core::agent::conversation::chat_input::composer) fn take_context(
        &mut self,
    ) -> Option<String> {
        self.default = None;
        self.context.take()
    }

    /// The files and images for the question that goes now.
    pub(in crate::core::agent::conversation::chat_input::composer) fn take_attach(
        &mut self,
    ) -> Vec<Attachment> {
        mem::take(&mut self.attach)
    }

    /// Files and images that the question that goes now takes along, from another input.
    pub(in crate::core::agent::conversation::chat_input::composer) fn give_attach(
        &mut self,
        attach: Vec<Attachment>,
    ) {
        self.attach.extend(attach);
    }

    /// An image waits for the next question.
    pub fn sends_image(&self) -> bool {
        self.attach
            .iter()
            .any(|a| matches!(a, Attachment::Image(_)))
    }

    /// The text of the input and the chips that are still in it; the input is empty after it.
    pub(in crate::core::agent::conversation::chat_input::composer) fn take_message(
        &mut self,
    ) -> (String, Vec<Chip>) {
        self.recall = None;
        let q = self.input.take();
        let chips = mem::take(&mut self.chips)
            .into_iter()
            .filter(|c| q.contains(c.label.as_str()))
            .collect();
        (q, chips)
    }

    /// The question to send: the text of the input, with each chip at its place (CLAUDE-59,
    /// CLAUDE-60), as the transcript shows it and as it goes to the agent. The files of the chips go
    /// to the attachments. Only chips, or nothing, with a context: the default question goes after
    /// the chips. A chip alone with no default question and no context goes alone (CLAUDE-68).
    pub(in crate::core::agent::conversation::chat_input::composer) fn take_question(
        &mut self,
        absent: &BTreeSet<PathBuf>,
    ) -> Question {
        let (q, chips) = self.take_message();
        // The file of a red chip is gone: the label goes without it (CLAUDE-57).
        self.attach = chips
            .iter()
            .filter_map(|c| c.attach.clone())
            .filter(|a| !absent.contains(a.path()))
            .collect();
        let (mut shown, mut text) = (
            chips::inline(&q, &chips, shown_chip),
            chips::inline(&q, &chips, sent_chip),
        );
        let bare = chips::chip_ranges(&q)
            .into_iter()
            .rev()
            .fold(q.clone(), |t, (a, b)| {
                t.chars().take(a).chain(t.chars().skip(b)).collect()
            });
        let brings = self.context.is_some() || chips.iter().any(|c| c.context.is_some());
        let alone = bare.trim().is_empty() && brings;
        if let Some(default) = alone.then(|| self.take_default()).flatten() {
            shown = format!("{} {default}", shown.trim()).trim().to_string();
            text = format!("{} {default}", text.trim()).trim().to_string();
        }
        Question {
            shown,
            text,
            ..Question::default()
        }
    }

    /// The question that goes after chips alone: the default of the action that set the input,
    /// which goes once, else the question of the changes while a context waits, else none
    /// (CLAUDE-68).
    fn take_default(&mut self) -> Option<String> {
        let delta = self.context.is_some().then(|| DELTA_QUESTION.to_string());
        self.default.take().or(delta)
    }
}

/// A chip as it goes to the agent: its text, or its label with the file attached (CLAUDE-59,
/// CLAUDE-60).
fn sent_chip(c: &Chip) -> String {
    match &c.context {
        Some(ctx) => format!("{}{ctx}{}", chips::OPEN, chips::CLOSE),
        None => c.label.clone(),
    }
}

#[path = "at.rs"]
pub(in crate::core::agent) mod at;
#[path = "chip_view.rs"]
pub(in crate::core::agent) mod chip_view;
#[path = "chips.rs"]
pub(in crate::core::agent) mod chips;
#[path = "composer_edit.rs"]
pub(in crate::core::agent) mod composer_edit;
#[path = "composer_msg.rs"]
pub(in crate::core::agent) mod composer_msg;
#[path = "draft.rs"]
mod draft;
pub use chip_view::ChipView;
#[path = "slash.rs"]
pub(in crate::core::agent) mod slash;
#[path = "tools.rs"]
pub(in crate::core::agent) mod tools;
#[path = "view.rs"]
mod view;
#[path = "window.rs"]
pub(in crate::core::agent) mod window;

#[cfg(test)]
#[path = "composer_tests.rs"]
mod tests;
