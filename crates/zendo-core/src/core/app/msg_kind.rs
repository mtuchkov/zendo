//! The type of each message by its name, for the records of the time budget (BUDGET-3).
use super::Msg;
use crate::core::docs;

impl Msg {
    /// The type of the message, for the records of the time budget (BUDGET-3).
    pub fn kind(&self) -> &'static str {
        match self {
            Msg::Key(_) => "Key",
            Msg::Paste(_) => "Paste",
            Msg::Pointer(_) => "Pointer",
            Msg::Focus(_) => "Focus",
            Msg::Resize { .. } => "Resize",
            Msg::Keyboard { .. } => "Keyboard",
            Msg::Tick => "Tick",
            Msg::Highlighted => "Highlighted",
            Msg::Drawn { .. } => "Drawn",
            Msg::Frame => "Frame",
            answer => answer.answer_kind(),
        }
    }

    /// The type of an answer of the runtime to a command.
    fn answer_kind(&self) -> &'static str {
        match self {
            Msg::Wrote { .. } => "Wrote",
            Msg::Status(_) => "Status",
            Msg::WatchLimit(_) => "WatchLimit",
            Msg::WasRead { .. } => "WasRead",
            Msg::StateLoaded(_) => "StateLoaded",
            Msg::Agent(_) => "Agent",
            Msg::Look(_) => "Look",
            Msg::Sound(_) => "Sound",
            Msg::Version(_) => "Version",
            Msg::Tips(_) => "Tips",
            Msg::Leaving(_) => "Leaving",
            Msg::Copies(_) => "Copies",
            Msg::Syntax(_) => "Syntax",
            Msg::Codex(_) => "Codex",
            Msg::Clipboard { .. } => "Clipboard",
            Msg::Mouse(_) => "Mouse",
            Msg::FileDone { .. } => "FileDone",
            Msg::ConfigSet { .. } => "ConfigSet",
            Msg::RunSettings(_) => "RunSettings",
            Msg::Rekey(_) => "Rekey",
            // The answers of the base window and of the search of a link keep the names that they
            // had before the docs group held them (D-S6-1).
            Msg::Docs(docs::News::Link(_)) => "LinkOpen",
            Msg::Docs(docs::News::Base(_)) => "Base",
            Msg::Docs(_) => "Docs",
            Msg::Code(_) => "Code",
            // The messages that `kind` names itself.
            Msg::Key(_)
            | Msg::Paste(_)
            | Msg::Pointer(_)
            | Msg::Focus(_)
            | Msg::Resize { .. }
            | Msg::Keyboard { .. }
            | Msg::Tick => self.kind(),
            Msg::Highlighted | Msg::Drawn { .. } | Msg::Frame => self.kind(),
        }
    }
}
