//! The messages, the command and the out-messages of the pointer (ADR 0008, COMP-3, COMP-6).
use super::{Focus, Grab, Instant, KeyModifiers, Selection};

/// What the parent knows of a release that the pointer does not see.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Context {
    /// The transcript selects more than one char (PANES-50).
    pub transcript: bool,
    /// A click on the note places a cursor whose link opens: read mode, or a code file whose
    /// server runs (LINK-1, NAV-1).
    pub note: bool,
    /// A drag straight past the edge of the region, whose head stays on the cell of the press,
    /// holds the text of that cell: a cell of a table (PANES-41).
    pub cell: bool,
}

/// A message of the pointer.
#[derive(Clone, Debug)]
pub enum Msg {
    /// A press starts a selection, or with none ends the one before.
    Press(Option<Selection>),
    /// The selection of the press is one of the rows of the chat transcript (PANES-50).
    InRows,
    /// The selection goes.
    Clear,
    /// The modifier keys of a mouse event count for the selection that it makes (PANES-43,
    /// PANES-44).
    Hold(KeyModifiers),
    /// A drag: the pointer is `moved` cells from the press. It moves a pane edge in the grab, else
    /// the end of the selection.
    Drag {
        moved: (i32, i32),
        mods: KeyModifiers,
    },
    /// The transcript scrolled under a drag: the selection grows to the char under the pointer
    /// (PANES-52).
    ViewScrolled,
    /// The view scrolled under a drag: the text under the pointer moved, so the press is no
    /// click (LINK-9).
    Shifted,
    /// The button is up: a pane edge in the grab stays where it is, a click opens its link, and a
    /// selection is final; one that holds no text goes away (PANES-10, LINK-1, PANES-50).
    Release { mods: KeyModifiers, ctx: Context },
    /// A pane edge is in a drag (PANES-10).
    Grab(Grab),
    /// A scroll event came at this time.
    Scrolled(Instant),
    /// The wheel turned: a drag in the transcript goes on, or ends when it selects nothing
    /// (PANES-50, PANES-52).
    Wheel(Context),
    /// The hover of a name went or scrolled: a selection in its cells goes (NAV-14).
    HoverChanged,
    /// The short timer of a drag at the edge of the transcript (PANES-52).
    Pulse,
    /// The final selection holds the text that the last frame shows in its cells: read it
    /// (MOUSE-2).
    ReadScreen,
    /// The text of a mouse selection, as the last frame showed it; `chat`: it goes to the chat
    /// input as a chip (PANES-44), else to the clipboard.
    ScreenText { text: String, chat: bool },
    /// The text went to the system clipboard.
    Copied(String),
    /// The system clipboard was read for a paste: its text, none where it cannot be read
    /// (TEXT-2).
    PasteText(Option<String>),
    /// The focus goes to the pane, as a click moves it: a step of a test with no click
    /// (decision D3 of #188).
    Focus(Focus),
}

/// A command of the pointer for the runtime (COMP-6).
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    /// Read the text of a mouse selection from the cells of the last frame: the user selected
    /// what the screen showed (MOUSE-2).
    ReadScreen(Selection),
}

/// What the pointer tells its parent.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// Give the command to the runtime (COMP-6).
    Do(Cmd),
    /// The pane edge in the grab moved: the pane has this width now (PANES-10).
    Resize { pane: Focus, width: i32 },
    /// The pane edge left the grab: its width is final (PANES-10).
    LetGo,
    /// A press with ctrl that did not move clicked the char at `x`, `y` of its region of
    /// `height` rows; `rows`: in the transcript (LINK-1, LINK-9).
    Click {
        x: u16,
        y: u16,
        height: u16,
        rows: bool,
    },
    /// The selection is final; `rows`: of the rows of the transcript (PANES-43, PANES-50).
    Released { sel: Selection, rows: bool },
    /// A press in the transcript selects nothing: no char of it stays selected (PANES-50).
    Unselect,
    /// The drag in the transcript is at the row `y` and the char `x` of its view of `h` rows
    /// (PANES-50).
    RowsDrag {
        y: usize,
        h: usize,
        x: usize,
        free: bool,
    },
    /// The wheel goes on with the drag in the transcript (PANES-52).
    Dragging,
    /// The drag at the edge of the chat transcript scrolls it by a row, up for -1 and down for 1,
    /// and its selection grows (PANES-52).
    EdgeScroll(isize),
    /// A drag at the edge of the transcript started, turned or ended: the timer of the edge
    /// scroll follows it (PANES-52, VIEW-11).
    Edge(Option<isize>),
    /// The lines of a scroll event: 3 for a wheel notch, 1 inside a fast run of events (a
    /// trackpad).
    Lines(usize),
    /// The text of a mouse selection came: to the chat input with the selection that it is of
    /// (PANES-44), else to the clipboard.
    Text {
        text: String,
        chat: Option<Selection>,
    },
    /// The text of a paste: the text of the clipboard, else the last text that zendo copied
    /// (TEXT-2).
    Paste(Option<String>),
    /// The focus goes to the pane (PANES-46).
    Focus(Focus),
}
