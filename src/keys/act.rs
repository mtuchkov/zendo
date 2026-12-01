//! The actions of the keymap as types (KEYMAP-1, KEYMAP-5): one enum for each pane, with the name
//! of each action in the keymap files. `ACTIONS` (actions.rs) has the help and the groups; a test
//! checks that the two agree. A component works with these actions and knows no key.
use super::Pane;

#[path = "resolve.rs"]
mod resolve;
pub use resolve::*;

/// One enum of actions of a pane: its variants, the name of each in the keymap files, and the
/// list of all.
macro_rules! acts {
    ($(#[$doc:meta])* $name:ident { $($variant:ident = $text:literal),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant),*
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),*];

            /// The name of the action in the keymap files.
            pub fn name(self) -> &'static str {
                match self {
                    $($name::$variant => $text),*
                }
            }

            /// The action of the name `name`.
            pub fn of(name: &str) -> Option<Self> {
                match name {
                    $($text => Some($name::$variant),)*
                    _ => None,
                }
            }
        }
    };
}

acts!(
    /// The actions of the pane `global`.
    GlobalAct {
        NextPane = "next_pane", Find = "find", NewNote = "new_note", Session0 = "session_0",
        Session1 = "session_1", Session2 = "session_2", Session3 = "session_3",
        Session4 = "session_4", NextSession = "next_session", PrevSession = "prev_session",
        Terminal = "terminal", TerminalRun = "terminal_run", ToggleTree = "toggle_tree",
        Wider = "wider", Narrower = "narrower", EdgeLeft = "edge_left", EdgeRight = "edge_right",
        Music = "music", Help = "help", Quit = "quit",
    }
);

acts!(
    /// The actions of the pane `read`.
    ReadAct {
        Down = "down", Up = "up", Left = "left", Right = "right", PageDown = "page_down",
        PageUp = "page_up", Top = "top", Bottom = "bottom", NextNote = "next_note",
        PrevNote = "prev_note", Select = "select", SelectDown = "select_down",
        SelectUp = "select_up", SelectLeft = "select_left", SelectRight = "select_right",
        SelectWordLeft = "select_word_left", SelectWordRight = "select_word_right", Copy = "copy",
        Write = "write", New = "new", Ask = "ask", AddToChat = "add_to_chat", Say = "say",
        Split = "split", ToSpec = "to_spec", Recap = "recap", RecapToggle = "recap_toggle",
        Review = "review", PeekMain = "peek_main", PeekDisk = "peek_disk", Chat = "chat",
        Delta = "delta", Tree = "tree", Notes = "notes", Layout = "layout", Theme = "theme",
        Back = "back", Help = "help", Upgrade = "upgrade", Quit = "quit",
    }
);

acts!(
    /// The actions of the pane `write`.
    WriteAct {
        Left = "left", Right = "right", Up = "up", Down = "down", PageUp = "page_up",
        PageDown = "page_down", WordLeft = "word_left", WordRight = "word_right", Home = "home",
        End = "end", SelectLeft = "select_left", SelectRight = "select_right",
        SelectUp = "select_up", SelectDown = "select_down", SelectWordLeft = "select_word_left",
        SelectWordRight = "select_word_right", SelectHome = "select_home", SelectEnd = "select_end",
        Copy = "copy", Done = "done", Newline = "newline", Backspace = "backspace",
        Delete = "delete", Cut = "cut", Paste = "paste", Undo = "undo", Redo = "redo",
        Bold = "bold", Italic = "italic", Underline = "underline", DeleteWord = "delete_word",
        Indent = "indent", Say = "say", AddToChat = "add_to_chat", Review = "review", Chat = "chat",
        Delta = "delta", ToggleTree = "toggle_tree",
    }
);

acts!(
    /// The actions of the pane `chat`.
    ChatAct {
        Left = "left", Right = "right", Up = "up", Down = "down", ScrollUp = "scroll_up",
        ScrollDown = "scroll_down", WordLeft = "word_left", WordRight = "word_right", Home = "home",
        End = "end", SelectLeft = "select_left", SelectRight = "select_right",
        SelectWordLeft = "select_word_left", SelectWordRight = "select_word_right",
        SelectUp = "select_up", SelectDown = "select_down", SelectHome = "select_home",
        SelectEnd = "select_end", Copy = "copy", Send = "send", SendNow = "send_now",
        Newline = "newline", Backspace = "backspace", Delete = "delete",
        DeleteWord = "delete_word", Clear = "clear", Paste = "paste", Cut = "cut", Undo = "undo",
        Redo = "redo", Bold = "bold", Italic = "italic", NewThread = "new_thread",
        Handoff = "handoff", InsertOutput = "insert_output", Templates = "templates", Back = "back",
    }
);

acts!(
    /// The actions of the pane `selected`.
    SelectedAct {
        Copy = "copy", Cut = "cut",
    }
);

acts!(
    /// The actions of the pane `field`.
    FieldAct {
        WordLeft = "word_left", WordRight = "word_right", Home = "home", End = "end",
        SelectLeft = "select_left", SelectRight = "select_right",
        SelectWordLeft = "select_word_left", SelectWordRight = "select_word_right",
        SelectHome = "select_home", SelectEnd = "select_end", Copy = "copy", Cut = "cut",
        Paste = "paste", Undo = "undo", Redo = "redo", DeleteWord = "delete_word", Clear = "clear",
    }
);

acts!(
    /// The actions of the pane `transcript`.
    TranscriptAct {
        Down = "down", Up = "up", Left = "left", Right = "right", PageDown = "page_down",
        PageUp = "page_up", Top = "top", Bottom = "bottom", Select = "select",
        SelectDown = "select_down", SelectUp = "select_up", SelectLeft = "select_left",
        SelectRight = "select_right", SelectWordLeft = "select_word_left",
        SelectWordRight = "select_word_right", Copy = "copy", AddToChat = "add_to_chat",
        OpenStep = "open_step", Input = "input", Back = "back",
    }
);

acts!(
    /// The actions of the pane `tree`.
    TreeAct {
        Down = "down", Up = "up", Top = "top", Bottom = "bottom", Unfold = "unfold", Fold = "fold",
        ExpandAll = "expand_all", CollapseAll = "collapse_all", CloseFolder = "close_folder",
        Search = "search", Rename = "rename", Move = "move", NewFile = "new_file",
        NewFolder = "new_folder", NewNote = "new_note", Delete = "delete",
        AddToChat = "add_to_chat", Open = "open", Preview = "preview", View = "view",
        Notes = "notes", Layout = "layout", Delta = "delta", Chat = "chat", Close = "close",
    }
);

acts!(
    /// The actions of the pane `delta`.
    DeltaAct {
        Down = "down", Up = "up", PageDown = "page_down", PageUp = "page_up", Top = "top",
        Bottom = "bottom", Base = "base", Ask = "ask", Recap = "recap", Layout = "layout",
        Write = "write", Close = "close",
    }
);

acts!(
    /// The actions of the pane `session`.
    SessionAct {
        Leave = "leave",
    }
);

acts!(
    /// The actions of the pane `list`.
    ListAct {
        Down = "down", Up = "up", PageDown = "page_down", PageUp = "page_up", Top = "top",
        Bottom = "bottom", NextMode = "next_mode", PrevMode = "prev_mode", Rename = "rename",
        Delete = "delete", CloseFilter = "close_filter", Open = "open", Regex = "regex",
    }
);

acts!(
    /// The actions of the pane `theme`.
    ThemeAct {
        Down = "down", Up = "up", Keep = "keep", Font = "font", Cancel = "cancel",
    }
);

acts!(
    /// The actions of the pane `question`.
    QuestionAct {
        Complete = "complete", Ok = "ok", Yes = "yes", No = "no", Toggle = "toggle",
    }
);

/// An action of a pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
    Global(GlobalAct),
    Read(ReadAct),
    Write(WriteAct),
    Chat(ChatAct),
    Selected(SelectedAct),
    Field(FieldAct),
    Transcript(TranscriptAct),
    Tree(TreeAct),
    Delta(DeltaAct),
    Session(SessionAct),
    List(ListAct),
    Theme(ThemeAct),
    Question(QuestionAct),
}

impl Act {
    /// The pane of the action.
    pub fn pane(self) -> Pane {
        match self {
            Act::Global(_) => Pane::Global,
            Act::Read(_) => Pane::Read,
            Act::Write(_) => Pane::Write,
            Act::Chat(_) => Pane::Chat,
            Act::Selected(_) => Pane::Selected,
            Act::Field(_) => Pane::Field,
            Act::Transcript(_) => Pane::Transcript,
            Act::Tree(_) => Pane::Tree,
            Act::Delta(_) => Pane::Delta,
            Act::Session(_) => Pane::Session,
            Act::List(_) => Pane::List,
            Act::Theme(_) => Pane::Theme,
            Act::Question(_) => Pane::Question,
        }
    }

    /// The name of the action in the keymap files.
    pub fn name(self) -> &'static str {
        match self {
            Act::Global(act) => act.name(),
            Act::Read(act) => act.name(),
            Act::Write(act) => act.name(),
            Act::Chat(act) => act.name(),
            Act::Selected(act) => act.name(),
            Act::Field(act) => act.name(),
            Act::Transcript(act) => act.name(),
            Act::Tree(act) => act.name(),
            Act::Delta(act) => act.name(),
            Act::Session(act) => act.name(),
            Act::List(act) => act.name(),
            Act::Theme(act) => act.name(),
            Act::Question(act) => act.name(),
        }
    }

    /// The action of `pane` with the name `name`.
    pub fn of(pane: Pane, name: &str) -> Option<Act> {
        match pane {
            Pane::Global => GlobalAct::of(name).map(Act::Global),
            Pane::Read => ReadAct::of(name).map(Act::Read),
            Pane::Write => WriteAct::of(name).map(Act::Write),
            Pane::Chat => ChatAct::of(name).map(Act::Chat),
            Pane::Selected => SelectedAct::of(name).map(Act::Selected),
            Pane::Field => FieldAct::of(name).map(Act::Field),
            Pane::Transcript => TranscriptAct::of(name).map(Act::Transcript),
            Pane::Tree => TreeAct::of(name).map(Act::Tree),
            Pane::Delta => DeltaAct::of(name).map(Act::Delta),
            Pane::Session => SessionAct::of(name).map(Act::Session),
            Pane::List => ListAct::of(name).map(Act::List),
            Pane::Theme => ThemeAct::of(name).map(Act::Theme),
            Pane::Question => QuestionAct::of(name).map(Act::Question),
        }
    }

    /// Each action of each pane.
    pub fn all() -> impl Iterator<Item = Act> {
        GlobalAct::ALL.iter().map(|act| Act::Global(*act))
        .chain(ReadAct::ALL.iter().map(|act| Act::Read(*act)))
        .chain(WriteAct::ALL.iter().map(|act| Act::Write(*act)))
        .chain(ChatAct::ALL.iter().map(|act| Act::Chat(*act)))
        .chain(SelectedAct::ALL.iter().map(|act| Act::Selected(*act)))
        .chain(FieldAct::ALL.iter().map(|act| Act::Field(*act)))
        .chain(TranscriptAct::ALL.iter().map(|act| Act::Transcript(*act)))
        .chain(TreeAct::ALL.iter().map(|act| Act::Tree(*act)))
        .chain(DeltaAct::ALL.iter().map(|act| Act::Delta(*act)))
        .chain(SessionAct::ALL.iter().map(|act| Act::Session(*act)))
        .chain(ListAct::ALL.iter().map(|act| Act::List(*act)))
        .chain(ThemeAct::ALL.iter().map(|act| Act::Theme(*act)))
        .chain(QuestionAct::ALL.iter().map(|act| Act::Question(*act)))
    }
}

/// An enum of the actions of one pane: the keymap gives one of them for a key (`Keymap::get`).
pub trait PaneAct: Copy + Sized {
    const PANE: Pane;
    fn of(name: &str) -> Option<Self>;
}

macro_rules! pane_acts {
    ($($name:ident: $pane:ident),*) => {
        $(impl PaneAct for $name {
            const PANE: Pane = Pane::$pane;
            fn of(name: &str) -> Option<Self> {
                $name::of(name)
            }
        })*
    };
}

pane_acts!(GlobalAct: Global, ReadAct: Read, WriteAct: Write, ChatAct: Chat, SelectedAct: Selected, FieldAct: Field, TranscriptAct: Transcript, TreeAct: Tree, DeltaAct: Delta, SessionAct: Session, ListAct: List, ThemeAct: Theme, QuestionAct: Question);

#[cfg(test)]
#[path = "act_tests.rs"]
mod tests;
