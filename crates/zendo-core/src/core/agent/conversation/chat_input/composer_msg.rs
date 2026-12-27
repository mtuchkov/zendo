//! The chat input of an agent session as a component, besides its edits (`chat_input`) and its
//! chip window (`chip_window`) (COMP-1, COMP-4; docs/zendo/chat.md, docs/zendo/chat-chips.md): the
//! chips and the context that go with the next question, the file suggestions, the slash commands,
//! and what a question takes out of the input. The parent reads the files, the clipboard and the
//! history (COMP-7).
use super::Composer;
use super::at::AtKey;
use crate::core::shared::Chip;
use crate::core::shared::agent;
use crate::core::shared::agent::Attachment;
use crate::core::shared::question::Question;
use crate::core::shared::state::InputDraft;
use crate::keys::ChatAct;
use crate::keys::KeyEvent;
use crate::text::edit;
use crate::text::editor::DateKey;
use std::collections::BTreeSet;
use std::path::PathBuf;

/// A message of the chat input.
#[derive(Debug)]
pub enum Msg {
    /// A chip at the cursor, or at the end: its label, the context that it brings, its file.
    AddChip {
        base: String,
        context: Option<String>,
        attach: Option<Attachment>,
        at_end: bool,
    },
    /// A long paste as a chip (CLAUDE-42); text at the cursor; the input goes back as it was.
    PasteChip(String),
    TypeStr(String),
    PutBack(String),
    /// The text first, with a chip of `label` that brings `context`.
    PutFirst {
        text: String,
        label: String,
        context: String,
    },
    /// The context of the next question; it goes.
    Context(String),
    DropContext,
    /// The default question of an action, as selected text of the input, and what the context is
    /// about (CLAUDE-71).
    Default {
        question: String,
        about: &'static str,
    },
    /// The text goes; the chips go; all of it goes.
    TakeText,
    ClearChips,
    Clear,
    /// The pick of the suggestions or of the outputs goes; all picks close; the next pick of `n`.
    DropPick,
    ClosePicks,
    NextPick(usize),
    /// The file suggestions follow the text; the files came; a key in them; templates only.
    UpdateAt(Vec<PathBuf>),
    FilesListed {
        files: Vec<PathBuf>,
        named: Vec<PathBuf>,
    },
    KeyAt {
        key: KeyEvent,
        act: Option<ChatAct>,
        take: bool,
    },
    PickTemplate,
    /// The draft that the state kept comes back: the text, the chips and the context
    /// (CLAUDE-45).
    Load(InputDraft),
    /// The slash commands of the agent; the suggestions follow them at the next `UpdateSlash`.
    Commands(Vec<agent::Command>),
    /// The name `name` of the pasted image at `path` came: the chip of the image gets a free label
    /// made from it, while the chip is there (CLAUDE-38, CLAUDE-47).
    LabelImage {
        path: PathBuf,
        name: String,
    },
    /// The slash commands follow the text; a key in them.
    UpdateSlash,
    KeySlash {
        key: KeyEvent,
        act: Option<ChatAct>,
        take: bool,
    },
    /// The question, the message for Claude Code, the context or the files of the input go out.
    TakeQuestion(BTreeSet<PathBuf>),
    TakeMessage,
    TakeContext,
    TakeAttach,
    /// Files and images for the question that goes now, from another input (ASIDE-7).
    GiveAttach(Vec<Attachment>),
    /// The edits of the input become one step of its history.
    Commit,
    /// `c` or `x` on the selection: it is copied, and cut (PANES-37).
    Selected {
        cut: bool,
    },
    /// A key while the date selector is on (TEXT-16, TEXT-17).
    Date(DateKey),
}

/// What the chat input tells its parent.
#[derive(Debug)]
pub enum Out {
    /// The label that a chip got.
    Label(String),
    /// The text that left the input.
    Text(String),
    /// List the files of the repository for the suggestions.
    ListFiles,
    /// The next pick.
    Pick(usize),
    /// What a key did in the file suggestions; the key went to the slash commands.
    At(AtKey),
    Slash,
    /// What a question takes out.
    Question(Question),
    Message(String, Vec<Chip>),
    Context(Option<String>),
    Attach(Vec<Attachment>),
    /// The selected text, to copy.
    Copied(String),
    /// The date selector took the key.
    Took,
}

impl Composer {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let out = match msg {
            Msg::AddChip {
                base,
                context,
                attach,
                at_end,
            } => Some(Out::Label(self.add_chip(base, context, attach, at_end))),
            Msg::PasteChip(text) => Some(Out::Label(self.paste_chip(&text))),
            Msg::TakeText => Some(Out::Text(self.input_mut().take())),
            Msg::NextPick(n) => Some(Out::Pick(self.next_pick(n))),
            Msg::UpdateAt(named) => self.update_at(&named).then_some(Out::ListFiles),
            Msg::KeyAt { key, act, take } => Some(Out::At(self.key_at(&key, act, take))),
            Msg::KeySlash { key, act, take } => {
                self.key_slash(&key, act, take).then_some(Out::Slash)
            }
            Msg::TakeQuestion(absent) => Some(Out::Question(self.take_question(&absent))),
            Msg::TakeMessage => {
                let (text, chips) = self.take_message();
                Some(Out::Message(text, chips))
            }
            Msg::TakeContext => Some(Out::Context(self.take_context())),
            Msg::TakeAttach => Some(Out::Attach(self.take_attach())),
            Msg::Selected { cut } => edit::selected(self.input_mut(), cut).map(Out::Copied),
            Msg::Date(key) => edit::date(self.input_mut(), key).then_some(Out::Took),
            other => {
                self.change(other);
                None
            }
        };
        out.into_iter().collect()
    }

    /// The changes that tell the parent nothing.
    fn change(&mut self, msg: Msg) {
        match msg {
            Msg::TypeStr(text) => self.input_mut().type_str(&text),
            Msg::PutBack(text) => self.put_back(&text),
            Msg::GiveAttach(attach) => self.give_attach(attach),
            Msg::PutFirst {
                text,
                label,
                context,
            } => self.put_first(&text, &label, &context),
            Msg::Context(context) => self.set_context(context),
            Msg::DropContext => self.drop_context(),
            Msg::Default { question, about } => self.set_default(question, about),
            Msg::ClearChips => self.clear_chips(),
            Msg::Clear => self.clear(),
            Msg::DropPick => self.drop_pick(),
            Msg::ClosePicks => self.close_picks(),
            Msg::FilesListed { files, named } => self.files_listed(files, &named),
            Msg::PickTemplate => self.pick_template(),
            Msg::UpdateSlash => self.update_slash(),
            Msg::Commands(list) => self.set_commands(list),
            Msg::Load(draft) => *self = Composer::from_draft(&draft),
            Msg::LabelImage { path, name } => self.label_image(&path, &name),
            Msg::Commit => self.input_mut().commit(),
            _ => {}
        }
    }
}

#[cfg(test)]
#[path = "composer_msg_tests.rs"]
mod tests;
