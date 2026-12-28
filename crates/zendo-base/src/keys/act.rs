//! The actions of the keymap as types (KEYMAP-1, KEYMAP-5): one enum for each pane, with the name
//! of each action in the keymap files. `ACTIONS` (actions.rs) has the help and the groups; a test
//! checks that the two agree. A component works with these actions and knows no key.
use super::Pane;

#[path = "resolve.rs"]
mod resolve;
pub use resolve::{Input, may_type, plain, typed, types_text};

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
        NextTab = "next_tab", PrevTab = "prev_tab", CloseTab = "close_tab", Music = "music",
        Help = "help", Quit = "quit",
    }
);

acts!(
    /// The actions of the pane `read`.
    ReadAct {
        Down = "down", Up = "up", Left = "left", Right = "right", PageDown = "page_down",
        PageUp = "page_up", Top = "top", Bottom = "bottom", NextNote = "next_note",
        PrevNote = "prev_note", JumpBack = "jump_back", JumpForward = "jump_forward",
        FollowLink = "follow_link", Select = "select", SelectDown = "select_down",
        SelectUp = "select_up", SelectLeft = "select_left", SelectRight = "select_right",
        SelectWordLeft = "select_word_left", SelectWordRight = "select_word_right", Copy = "copy",
        Write = "write", OpenLink = "open_link", New = "new", Ask = "ask", AddToChat = "add_to_chat", Say = "say",
        Split = "split", ToSpec = "to_spec", Recap = "recap", RecapToggle = "recap_toggle",
        Review = "review", PeekMain = "peek_main", PeekDisk = "peek_disk", Chat = "chat",
        Delta = "delta", Tree = "tree", Notes = "notes", Theme = "theme",
        Back = "back", Help = "help", Upgrade = "upgrade", Quit = "quit",
    }
);

acts!(
    /// The actions of the pane `write`.
    WriteAct {
        OpenLink = "open_link", Left = "left", Right = "right", Up = "up", Down = "down",
        PageUp = "page_up", PageDown = "page_down", WordLeft = "word_left",
        WordRight = "word_right", Home = "home", End = "end", SelectLeft = "select_left",
        SelectRight = "select_right", SelectUp = "select_up", SelectDown = "select_down", SelectWordLeft = "select_word_left",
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
        Handoff = "handoff", InsertOutput = "insert_output", Templates = "templates",
        SideOpen = "side_open", SideClose = "side_close", SideNext = "side_next", SidePrev = "side_prev",
        Fork = "fork", Back = "back",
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
        OpenStep = "open_step", Input = "input", OpenLink = "open_link", Back = "back",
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
        Notes = "notes", Delta = "delta", Chat = "chat", Close = "close",
    }
);

acts!(
    /// The actions of the pane `delta`.
    DeltaAct {
        Down = "down", Up = "up", PageDown = "page_down", PageUp = "page_up", Top = "top",
        Bottom = "bottom", Base = "base", Ask = "ask", Recap = "recap",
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
        Down = "down", Up = "up",
        NextMode = "next_mode", PrevMode = "prev_mode", Rename = "rename",
        Delete = "delete", CloseFilter = "close_filter", Open = "open", Regex = "regex", Deps = "deps",
        Sort = "sort",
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
        Complete = "complete", Ok = "ok", Yes = "yes", No = "no", Permanent = "permanent", Other = "other", Toggle = "toggle", Profile = "profile", Up = "up", Down = "down",
    }
);

acts!(
    /// The actions of the date selector (TEXT-16, TEXT-17).
    DateAct {
        PrevPart = "prev_part", NextPart = "next_part", Greater = "greater", Smaller = "smaller", Done = "done",
    }
);

acts!(
    /// The actions of the chip window (CLAUDE-50).
    ChipAct {
        Up = "up", Down = "down", PageUp = "page_up", PageDown = "page_down", Top = "top", Bottom = "bottom",
    }
);

acts!(
    /// The actions of the chat tools under the chat input (TOOLS-7 to TOOLS-12).
    ToolsAct {
        Up = "up", Down = "down", Left = "left", Right = "right", Toggle = "toggle", Confirm = "confirm", Back = "back",
    }
);

acts!(
    /// The actions of the tip menu (TIPS-3, TIPS-5).
    TipAct {
        Ok = "ok", Toggle = "toggle",
    }
);

acts!(
    /// The actions of code navigation (NAV-2), the hover (NAV-12) and the searches of code (NAV-32).
    CodeAct {
        Definition = "definition", TypeDefinition = "type_definition",
        Implementations = "implementations", References = "references",
        Hover = "hover", Callers = "callers", Callees = "callees", Symbols = "symbols",
    }
);

/// An enum of the actions of one pane: the keymap gives one of them for a key (`Keymap::get`).
pub trait PaneAct: Copy + Sized {
    const PANE: Pane;
    fn of(name: &str) -> Option<Self>;
}

/// `Act`, an action of a pane, with one variant for each pane, and the link of each enum of
/// actions to its pane.
macro_rules! act_of_panes {
    ($($pane:ident: $name:ident),* $(,)?) => {
        /// An action of a pane.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Act {
            $($pane($name)),*
        }

        impl Act {
            /// The pane of the action.
            pub fn pane(self) -> Pane {
                match self {
                    $(Act::$pane(_) => Pane::$pane),*
                }
            }

            /// The name of the action in the keymap files.
            pub fn name(self) -> &'static str {
                match self {
                    $(Act::$pane(act) => act.name()),*
                }
            }

            /// The action of `pane` with the name `name`.
            pub fn of(pane: Pane, name: &str) -> Option<Act> {
                match pane {
                    $(Pane::$pane => $name::of(name).map(Act::$pane)),*
                }
            }

            /// Each action of each pane.
            pub fn all() -> impl Iterator<Item = Act> {
                std::iter::empty()$(.chain($name::ALL.iter().map(|act| Act::$pane(*act))))*
            }
        }

        $(impl PaneAct for $name {
            const PANE: Pane = Pane::$pane;
            fn of(name: &str) -> Option<Self> {
                $name::of(name)
            }
        })*
    };
}

act_of_panes!(
    Global: GlobalAct, Read: ReadAct, Write: WriteAct, Chat: ChatAct, Selected: SelectedAct,
    Field: FieldAct, Transcript: TranscriptAct, Tree: TreeAct, Delta: DeltaAct,
    Session: SessionAct, List: ListAct, Theme: ThemeAct, Question: QuestionAct, Date: DateAct,
    Chip: ChipAct, Tip: TipAct, Tools: ToolsAct, Code: CodeAct,
);

#[cfg(test)]
#[path = "act_tests.rs"]
mod tests;
