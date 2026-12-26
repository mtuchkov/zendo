//! The panes of the keymap, the groups of their actions in the help, and an action as the help
//! shows it (PANES-30).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Pane {
    Global,
    #[default]
    Read,
    Write,
    Chat,
    /// Keys while text is selected where the user writes: the note in write mode, the chat input.
    /// They come before the keys of the pane (PANES-37).
    Selected,
    /// Keys of every one-line text field: find, search, the tree filter, a file name (TEXT-11).
    Field,
    Transcript,
    Tree,
    Delta,
    /// The session view: a Claude Code session on the whole screen.
    Session,
    /// The search box, the find panel and the file name filter of the tree (PANES-48).
    List,
    /// The theme list (PANES-48).
    Theme,
    /// The question of a file: a name, a folder, or yes for a delete (PANES-48).
    Question,
    /// The date selector of the text (TEXT-16).
    Date,
    /// The chip window of the chat (CLAUDE-50).
    Chip,
    /// The tip menu at the start (TIPS-3).
    Tip,
    /// The chat tools under the chat input, while the cursor is on them (TOOLS-7).
    Tools,
    /// Code navigation: a layer over `read` and `write` while the note pane shows a code file whose
    /// language server runs (NAV-2, NAV-18).
    Code,
}

impl Pane {
    pub const ALL: [Pane; 18] = [
        Pane::Global,
        Pane::Read,
        Pane::Write,
        Pane::Chat,
        Pane::Selected,
        Pane::Field,
        Pane::Transcript,
        Pane::Tree,
        Pane::Delta,
        Pane::Session,
        Pane::List,
        Pane::Theme,
        Pane::Question,
        Pane::Date,
        Pane::Chip,
        Pane::Tip,
        Pane::Tools,
        Pane::Code,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Pane::Global => "global",
            Pane::Read => "read",
            Pane::Write => "write",
            Pane::Chat => "chat",
            Pane::Selected => "selection",
            Pane::Field => "textbox",
            Pane::Transcript => "transcript",
            Pane::Tree => "tree",
            Pane::Delta => "delta",
            Pane::Session => "session",
            Pane::List => "list",
            Pane::Theme => "theme",
            Pane::Question => "question",
            Pane::Date => "date",
            Pane::Chip => "chip",
            Pane::Tip => "tip",
            Pane::Tools => "tools",
            Pane::Code => "code",
        }
    }

    pub fn from_name(s: &str) -> Option<Pane> {
        Pane::ALL.into_iter().find(|p| p.name() == s)
    }
}

/// A group of actions in the help and in the keymap file (PANES-30).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Navigation,
    Selection,
    Editing,
    Features,
    Sessions,
    View,
    App,
}

impl Group {
    pub const ALL: [Group; 7] = [
        Group::Navigation,
        Group::Selection,
        Group::Editing,
        Group::Features,
        Group::Sessions,
        Group::View,
        Group::App,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Group::Navigation => "navigation",
            Group::Selection => "text selection",
            Group::Editing => "editing",
            Group::Features => "features",
            Group::Sessions => "sessions and terminals",
            Group::View => "panes and view",
            Group::App => "zendo",
        }
    }
}

/// An action of a pane, its group, and its help, with the agent names as marks (CODEXCLI-4).
#[derive(Clone, Copy)]
pub struct Action {
    pub pane: Pane,
    pub group: Group,
    pub name: &'static str,
    pub help: &'static str,
}
