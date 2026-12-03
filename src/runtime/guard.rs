//! A command that panics: its failure comes to the core as a message, as the failure of each
//! other command does (COMMAND-2, FAIL-1), and the thread that did it goes on: the lane of the
//! commands in order does the next write.
use std::any::Any;
use std::fmt::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;

use super::executor::Perform;
use super::perform::Context;
use crate::core::app::{Cmd, FileOp, Msg, Own, PasteInto, Refusal, Setting, Ticket, Why};

/// `perform` of `command`; a panic in it gives the failure of the command.
pub(super) fn guarded(perform: Perform, command: Cmd, context: &Context) -> Vec<Msg> {
    let (name, asked) = (name_of(&command), Asked::of(&command));
    match catch_unwind(AssertUnwindSafe(|| perform(command, context))) {
        Ok(messages) => messages,
        Err(panic) => asked.failed(name, reason(panic.as_ref())),
    }
}

/// What the core waits for after a command, with the part of the command that its answer names.
enum Asked {
    Write(Own),
    Note(PathBuf),
    Notes(Ticket),
    Read(Why),
    Open(u64, PathBuf),
    Preview(Ticket),
    Font(String, String),
    File(FileOp),
    Config(Setting),
    Keys(String),
    Api(crate::agent::api::Question),
    Clipboard(PasteInto),
    /// No answer, or an answer that the core does not wait for.
    Nothing,
}

impl Asked {
    fn of(command: &Cmd) -> Self {
        match command {
            Cmd::Write { file, .. } => Asked::Write(*file),
            Cmd::WriteNote { path, .. } => Asked::Note(path.clone()),
            Cmd::LoadNotes { ticket, .. } => Asked::Notes(*ticket),
            Cmd::Read { why, .. } => Asked::Read(why.clone()),
            Cmd::OpenDocument { ticket, path, .. } => Asked::Open(*ticket, path.clone()),
            Cmd::FindPreview { ticket, .. } => Asked::Preview(*ticket),
            Cmd::SetFont { family, name, .. } => Asked::Font(family.clone(), name.clone()),
            Cmd::File(op) => Asked::File(op.clone()),
            Cmd::SetConfig { setting, .. } => Asked::Config(setting.clone()),
            Cmd::WriteKeys { word, .. } => Asked::Keys(word.clone()),
            Cmd::AskApi { question, .. } => Asked::Api(question.clone()),
            Cmd::ReadClipboard { into } => Asked::Clipboard(*into),
            _ => Asked::Nothing,
        }
    }

    /// The messages of the command `name` that failed with `error`: its own answer, which ends
    /// the wait of the core, and for an answer that holds no failure, the failure beside it.
    fn failed(self, name: String, error: String) -> Vec<Msg> {
        let told = Msg::CommandFailed { command: name, error: error.clone() };
        let (answer, tells) = match self {
            Asked::Write(file) => (Msg::Wrote { file, failure: Some(error) }, true),
            Asked::Note(path) => (Msg::NoteWritten { path, result: Err(error) }, true),
            Asked::Notes(ticket) => (Msg::NotesFailed { ticket, error }, true),
            Asked::Font(family, name) => (Msg::FontSet { family, name, result: Err(error) }, true),
            Asked::File(op) => (Msg::FileDone { op, result: Err(Refusal::Failed(error)) }, true),
            Asked::Config(setting) => (Msg::ConfigSet { setting, failure: Some(error) }, true),
            Asked::Keys(word) => (Msg::KeysWritten { word, result: Err(error) }, true),
            Asked::Api(question) => (Msg::ApiAnswer { question, result: Err(error) }, true),
            Asked::Read(why) => (Msg::WasRead { why, text: None }, false),
            Asked::Open(ticket, path) => (Msg::DocumentOpened { ticket, path, read: None, kept: None }, false),
            Asked::Preview(ticket) => (Msg::FindPreview { ticket, note: None, kept: None }, false),
            Asked::Clipboard(into) => (Msg::Clipboard { into, image: None, text: None, files: None }, false),
            Asked::Nothing => return vec![told],
        };
        if tells { vec![answer] } else { vec![answer, told] }
    }
}

/// The name of the kind of `command`, with none of its data: a command can hold a whole text.
fn name_of(command: &Cmd) -> String {
    /// Takes the first word of a text and stops the writer of the rest.
    struct Word(String);
    impl Write for Word {
        fn write_str(&mut self, text: &str) -> std::fmt::Result {
            let word: String = text.chars().take_while(|c| c.is_alphanumeric()).collect();
            self.0.push_str(&word);
            if word.len() == text.len() { Ok(()) } else { Err(std::fmt::Error) }
        }
    }
    let mut name = Word(String::new());
    let _ = write!(name, "{command:?}");
    name.0
}

/// What a panic said.
fn reason(panic: &(dyn Any + Send)) -> String {
    let said = panic.downcast_ref::<&str>().map(|s| (*s).to_string()).or_else(|| panic.downcast_ref::<String>().cloned());
    format!("a defect in zendo: {}", said.as_deref().unwrap_or("a panic with no message"))
}

#[cfg(test)]
#[path = "guard_tests.rs"]
mod tests;
