//! The type of each message by its name, for the records of the time budget (BUDGET-3).
use super::Msg;

impl Msg {
    /// The kind of `Msg::Lsp`, which `lsp_news` names without a copy of the news.
    pub(crate) const LSP_KIND: &'static str = "Lsp";

    /// The type of the message, for the records of the time budget (BUDGET-3).
    pub fn kind(&self) -> &'static str {
        match self {
            Msg::Key(_) => "Key",
            Msg::Paste(_) => "Paste",
            Msg::Pointer(_) => "Pointer",
            Msg::Focus(_) => "Focus",
            Msg::Resize { .. } => "Resize",
            Msg::Keyboard { .. } => "Keyboard",
            Msg::Agent(_) => "Agent",
            Msg::Tick => "Tick",
            Msg::Found(_) => "Found",
            Msg::FindMeta(_) => "FindMeta",
            Msg::FindPreview { .. } => "FindPreview",
            Msg::Highlighted => "Highlighted",
            Msg::Diffed(..) => "Diffed",
            Msg::DiffFailed(_) => "DiffFailed",
            Msg::DeltaTold { .. } => "DeltaTold",
            Msg::Drawn { .. } => "Drawn",
            Msg::Frame => "Frame",
            answer => answer.answer_kind(),
        }
    }

    /// The type of an answer of the runtime to a command.
    fn answer_kind(&self) -> &'static str {
        match self {
            Msg::Wrote { .. } => "Wrote",
            Msg::NoteWritten { .. } => "NoteWritten",
            Msg::NoteHashed { .. } => "NoteHashed",
            Msg::SpareMade(_) => "SpareMade",
            Msg::WritesEnded { .. } => "WritesEnded",
            Msg::NoteOutside { .. } => "NoteOutside",
            Msg::Backup { .. } => "Backup",
            Msg::Status(_) => "Status",
            Msg::WatchLimit(_) => "WatchLimit",
            Msg::QuestionNotSent { .. } => "QuestionNotSent",
            Msg::NotePlaced { .. } => "NotePlaced",
            Msg::NotesLoaded { .. } => "NotesLoaded",
            Msg::NotesFailed { .. } => "NotesFailed",
            Msg::WasRead { .. } => "WasRead",
            Msg::BaseRead { .. } => "BaseRead",
            Msg::LinkOpen(_) => "LinkOpen",
            Msg::DocumentOpened { .. } => "DocumentOpened",
            Msg::LargeOpened { .. } => "LargeOpened",
            Msg::Annotated(_) => "Annotated",
            Msg::StateLoaded(_) => "StateLoaded",
            Msg::ApiFound { .. } => "ApiFound",
            Msg::AgentGroup(_) => "AgentGroup",
            Msg::Fonts(_) => "Fonts",
            Msg::SyncLabel(_) => "SyncLabel",
            Msg::Music(_) => "Music",
            Msg::Version(_) => "Version",
            Msg::Tips(_) => "Tips",
            Msg::Attention(_) => "Attention",
            Msg::Background(_) => "Background",
            Msg::Terms(_) => "Terms",
            Msg::Screens(_) => "Screens",
            Msg::TermFailed { .. } => "TermFailed",
            Msg::ApiChecked(_) => "ApiChecked",
            Msg::ApiAnswer { .. } => "ApiAnswer",
            Msg::WorktreeDiff { .. } => "WorktreeDiff",
            Msg::FilesListed { .. } => "FilesListed",
            Msg::Syntax(_) => "Syntax",
            Msg::Codex(_) => "Codex",
            Msg::FoldersListed { .. } => "FoldersListed",
            Msg::Base(_) => "Base",
            Msg::Clipboard { .. } => "Clipboard",
            Msg::Dropped { .. } => "Dropped",
            Msg::Mouse(_) => "Mouse",
            Msg::ChipOpened { .. } => "ChipOpened",
            Msg::RecapInput { .. } => "RecapInput",
            Msg::DiskSeen(_) => "DiskSeen",
            Msg::StructureLoaded(_) => "StructureLoaded",
            Msg::FilesMarked { .. } => "FilesMarked",
            Msg::TreeScanned(_) => "TreeScanned",
            Msg::FileDone { .. } => "FileDone",
            Msg::ConfigSet { .. } => "ConfigSet",
            Msg::Rekey(_) => "Rekey",
            Msg::Large(_) => "Large",
            Msg::Lsp(_) => Self::LSP_KIND,
            Msg::TabsWhose { .. } => "TabsWhose",
            // The messages that `kind` names itself.
            Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_) | Msg::Focus(_) | Msg::Resize { .. } | Msg::Keyboard { .. } | Msg::Agent(_) | Msg::Tick => self.kind(),
            Msg::Found(_) | Msg::FindMeta(_) | Msg::FindPreview { .. } | Msg::Highlighted | Msg::Diffed(..) | Msg::DiffFailed(_) | Msg::DeltaTold { .. } | Msg::Drawn { .. } | Msg::Frame => self.kind(),
        }
    }
}
