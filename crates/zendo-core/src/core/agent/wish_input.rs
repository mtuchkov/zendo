//! The acts on a chat input that the root asks of the agent group, which the group decides with
//! its own facts (ADR 0048, rule 2; plan R1 part K): the root names the act, the slot of the input
//! and the words of its status bar, and the group reads its inputs, its threads and its chat.
use super::{Agent, Msg, Out, Told};
use crate::core::shared::At;
use crate::core::shared::chip_text::{CLOSE, OPEN};
use crate::core::shared::input_out::InputOut;
use crate::core::shared::{Item, agent::Attachment};
use std::path::PathBuf;

/// An act on a chat input that the root asks of the agent group.
#[derive(Debug)]
pub enum InputWish {
    /// The image `path` was pasted into the input of slot `slot`: it goes in as the chip
    /// `Image #n`, with the lowest number that no chip of the input has, the group tells the label
    /// of the chip, and the name model names the image (CLAUDE-17, CLAUDE-37, NAMES-15).
    PasteImage { slot: usize, path: PathBuf },
    /// The question of slot `slot` left: while an image waits in it for an agent that takes no
    /// images, the group tells the words `words`, as the images go as file links (CLAUDE-37,
    /// CLAUDE-39).
    ImagesAsLinks { slot: usize, words: String },
    /// The key `act` in the input of slot `slot` while the thread `key` may ask a question: the
    /// group moves, toggles or answers the question, and tells `Told::QuestionTook`, or leaves the
    /// key to the input (ACT-5, ACT-11).
    QuestionKey {
        key: String,
        slot: usize,
        act: AnswerKey,
    },
    /// The task of a note to spec for the chat that shows, with no free agent session (SPEC-9,
    /// SPEC-10).
    SpecTask(Box<SpecTask>),
    /// The key of the next result into the input of slot `slot`: the result of the last command
    /// of the next terminal that has one goes into it, under the name of its slot in `names`, as
    /// the screen names the slots; with no result the input picks nothing and the group tells
    /// `none` (TERM-24, TERM-33, FORK-20).
    TerminalResult {
        slot: usize,
        names: Vec<String>,
        none: String,
    },
}

/// A key of the chat input that a question can take, as the keymap of the root names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerKey {
    Up,
    Down,
    Toggle,
    Send,
}

/// The task of a note to spec: the note `path`, the question `question` and the task `task` go
/// first into the input of slot `slot` with `/new`, in a chip of the label `chip`, and the group
/// tells the words `put`; a task that is in the input already stays once, and the group tells
/// `there`. `blocks`: the slot, the thread and the words of a Claude Code session that would take
/// the question instead (SESSIONS-4, SPEC-7, SPEC-10).
#[derive(Debug)]
pub struct SpecTask {
    pub slot: usize,
    pub path: PathBuf,
    pub question: String,
    pub chip: String,
    pub task: String,
    pub blocks: Option<(usize, String, String)>,
    pub there: String,
    pub put: String,
}

impl Agent {
    /// The act on a chat input that the root asks: the group decides it with its facts.
    pub(super) fn input_wish(&mut self, wish: InputWish, at: At, out: &mut Vec<Out>) {
        match wish {
            InputWish::PasteImage { slot, path } => self.paste_image(slot, path, at, out),
            InputWish::ImagesAsLinks { slot, words } => {
                if self.sends_image_as_link(slot) {
                    out.push(Out::Flash(words));
                }
            }
            InputWish::QuestionKey { key, slot, act } => self.question_key(key, slot, act, at, out),
            InputWish::SpecTask(task) => self.spec_task(*task, at, out),
            InputWish::TerminalResult { slot, names, none } => {
                self.terminal_result(slot, &names, none, at, out)
            }
        }
    }

    fn paste_image(&mut self, slot: usize, path: PathBuf, at: At, out: &mut Vec<Out>) {
        let labels = self.chip_labels(slot);
        let free = |n: &usize| !labels.contains(&format!("{OPEN}Image #{n}{CLOSE}"));
        let n = (1..).find(free).expect("a free number");
        let attach = Some(Attachment::Image(path.clone()));
        let chip = Msg::input_chip(slot, format!("Image #{n}"), None, attach, false);
        let label = self.answer(chip, at, out, |o| match o {
            Out::Chat(InputOut::Label(l)) => Some(l),
            _ => None,
        });
        out.push(Out::Chat(InputOut::Label(label.unwrap_or_default())));
        self.route(Msg::image_pasted(path), at, out);
    }

    fn question_key(
        &mut self,
        key: String,
        slot: usize,
        act: AnswerKey,
        at: At,
        out: &mut Vec<Out>,
    ) {
        let Some(many) = self.asking(&key).map(|a| a.current().map(|q| q.many)) else {
            return;
        };
        let empty = self.input_empty(slot);
        let msg = match act {
            AnswerKey::Up if empty => Msg::question_move(key, false),
            AnswerKey::Down if empty => Msg::question_move(key, true),
            AnswerKey::Toggle if empty && many == Some(true) => Msg::question_toggle(key),
            AnswerKey::Send if many.is_some() => {
                let text = self.answer(Msg::input_take_text(slot), at, out, |o| match o {
                    Out::Chat(InputOut::Text(v)) => Some(v),
                    _ => None,
                });
                Msg::question_answer(key, text.unwrap_or_default().trim().to_string())
            }
            _ => return,
        };
        self.route(msg, at, out);
        out.push(Out::Told(Told::QuestionTook));
    }

    fn spec_task(&mut self, task: SpecTask, at: At, out: &mut Vec<Out>) {
        if !self.chat_shown() {
            return;
        }
        if let Some(blocks) = task.blocks
            && self.cli_blocks(blocks, at, out)
        {
            return;
        }
        // The task names this file: a title that comes later does not rename it (SPEC-7).
        self.route(Msg::title_keeps_name(task.path), at, out);
        let text = self.input_text(task.slot);
        let rules = self
            .chip_labels(task.slot)
            .iter()
            .any(|label| label.contains(&task.chip) && text.contains(label.as_str()));
        if rules && text.contains(&task.question) {
            return out.push(Out::Flash(task.there));
        }
        let first = format!("/new {}", task.question);
        let put = Msg::input_put_first(task.slot, first, task.chip, task.task);
        self.route(put, at, out);
        out.push(Out::Flash(task.put));
    }

    fn terminal_result(
        &mut self,
        slot: usize,
        names: &[String],
        none: String,
        at: At,
        out: &mut Vec<Out>,
    ) {
        let order = self.terminal_results();
        if order.is_empty() {
            self.route(Msg::input_drop_pick(slot), at, out);
            return out.push(Out::Flash(none));
        }
        let pick = Msg::input_next_pick(slot, order.len());
        let next = self.answer(pick, at, out, |o| match o {
            Out::Chat(InputOut::Pick(v)) => Some(v),
            _ => None,
        });
        let n = order[next.unwrap_or(0)];
        let name = names.get(n).cloned().unwrap_or_default();
        let Some(text) = self.result_text(n, &name) else {
            return;
        };
        self.answer(Msg::input_type(slot, text), at, out, drop_all);
    }

    /// Claude Code runs in the slot of `blocks`: the question does not go, its thread says so with
    /// the words of `blocks`, and the group tells `Told::CliBlocks` (SESSIONS-4).
    pub(super) fn cli_blocks(
        &mut self,
        (slot, key, words): (usize, String, String),
        at: At,
        out: &mut Vec<Out>,
    ) -> bool {
        if !self.slot_runs(slot) {
            return false;
        }
        self.route(Msg::thread_item(key, Item::Info(words)), at, out);
        out.push(Out::Told(Told::CliBlocks));
        true
    }

    /// The answer of a child to the message `msg`, which `pick` finds in its outs: the commands
    /// of the outs go on to the root, and the other outs stay in the group, as the root left them
    /// when it took the answer itself (COMP-6).
    pub(super) fn answer<T>(
        &mut self,
        msg: Msg,
        at: At,
        out: &mut Vec<Out>,
        pick: impl Fn(Out) -> Option<T>,
    ) -> Option<T> {
        let mut outs = Vec::new();
        self.route(msg, at, &mut outs);
        let mut found = None;
        for o in outs {
            match o {
                o if o.is_command() => out.push(o),
                o if found.is_none() => found = pick(o),
                _ => {}
            }
        }
        found
    }
}

/// No answer of the outs is taken: only their commands go on.
pub(super) fn drop_all(_: Out) -> Option<()> {
    None
}

#[cfg(test)]
#[path = "wish_input_tests.rs"]
mod tests;
