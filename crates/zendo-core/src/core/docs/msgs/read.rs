//! The messages of the read that the root and the runtime send, built here so that they
//! name no message of a child of the group (COMP-5, step S6). Each one is written by hand: the
//! search of the code sees a function as an item, not one that a macro writes.
use crate::core::docs::{Msg, editing};
use crate::core::shared::read_place::{Pass, Pos, TextPlace};

impl Msg {
    /// The message for the editor of the pass `pass`: a message of the editor or of its read view
    /// for the screen goes to the note pane, also while a float is open (FLOAT-8); the one in
    /// front and any other message stay as they are.
    pub fn in_pass(self, pass: Pass) -> Msg {
        match self {
            Msg::Editing(msg) => Msg::Editing(msg.in_pass(pass)),
            msg => msg,
        }
    }

    /// The cursor to row `row`, char `col`; to the start of row `row`; with the scroll too.
    pub fn read_place(row: usize, col: usize) -> Msg {
        Msg::Editing(editing::Msg::read_place(row, col))
    }

    /// The message `Jump` of the read.
    pub fn read_jump(n: usize) -> Msg {
        Msg::Editing(editing::Msg::read_jump(n))
    }

    /// The message `SetPlace` of the read.
    pub fn read_set_place(scroll: usize, row: usize, col: usize) -> Msg {
        Msg::Editing(editing::Msg::read_set_place(scroll, row, col))
    }

    /// The view at the top; the cursor and the view at the start of the note.
    pub fn read_to_top() -> Msg {
        Msg::Editing(editing::Msg::read_to_top())
    }

    /// The message `ToStart` of the read.
    pub fn read_to_start() -> Msg {
        Msg::Editing(editing::Msg::read_to_start())
    }

    /// The selection starts at the cursor, goes, or starts and goes by turns.
    pub fn read_select() -> Msg {
        Msg::Editing(editing::Msg::read_select())
    }

    /// The selection of a drag of the mouse starts at the cursor; `lines`: of whole lines. A key
    /// takes its text as the release of the drag did (PANES-43, NOTE-18).
    pub fn read_select_drag(lines: bool) -> Msg {
        Msg::Editing(editing::Msg::read_select_drag(lines))
    }

    /// The message `Unselect` of the read.
    pub fn read_unselect() -> Msg {
        Msg::Editing(editing::Msg::read_unselect())
    }

    /// The message `ToggleSelect` of the read.
    pub fn read_toggle_select() -> Msg {
        Msg::Editing(editing::Msg::read_toggle_select())
    }

    /// The cursor `by` rows, a char, or a word, in the rows of the document in the model (DOC-2).
    pub fn read_move_rows(by: isize) -> Msg {
        Msg::Editing(editing::Msg::read_move_rows(by))
    }

    /// The message `MoveCol` of the read.
    pub fn read_move_col(right: bool) -> Msg {
        Msg::Editing(editing::Msg::read_move_col(right))
    }

    /// The message `MoveWord` of the read.
    pub fn read_move_word(right: bool) -> Msg {
        Msg::Editing(editing::Msg::read_move_word(right))
    }

    /// A turn of the wheel: `n` rows.
    pub fn read_wheel(up: bool, n: usize) -> Msg {
        Msg::Editing(editing::Msg::read_wheel(up, n))
    }

    /// After the action `act` from the place `before`, at the time of the update: a long move stops
    /// softly at a heading.
    pub(in crate::core::docs) fn read_soft_stop(act: &'static str, before: Pos) -> Msg {
        Msg::Editing(editing::Msg::read_soft_stop(act, before))
    }

    /// The text changes under the view: the cursor keeps its row on the screen.
    pub fn read_keep_screen_row() -> Msg {
        Msg::Editing(editing::Msg::read_keep_screen_row())
    }

    /// The place of the cursor in the text, as the rows show it now (DOC-4).
    pub fn read_remember(text_place: TextPlace) -> Msg {
        Msg::Editing(editing::Msg::read_remember(text_place))
    }

    /// The screen shows `height` rows of the rows of the document: the cursor stays in the text,
    /// and the view follows it (LAYOUT-3).
    pub fn read_fit(height: usize) -> Msg {
        Msg::Editing(editing::Msg::read_fit(height))
    }

    /// Write mode: the view of `height` rows follows the row `vrow` of the cursor of the editor,
    /// in `total` rows.
    pub fn read_follow(vrow: usize, height: usize, total: usize) -> Msg {
        Msg::Editing(editing::Msg::read_follow(vrow, height, total))
    }

    /// A render of other blocks moved the rows: the scroll, the row of the cursor and of the
    /// other end of the selection are these now (DOC-4).
    pub fn read_rows_moved(scroll: usize, row: usize, anchor: Option<usize>) -> Msg {
        Msg::Editing(editing::Msg::read_rows_moved(scroll, row, anchor))
    }

    /// A click on the row `row` of the document of the note pane, past its head: on an annotation,
    /// its source takes the message of the annotation, and the cursor does not go into it (DOC-22,
    /// DOC-23).
    pub(in crate::core::docs) fn read_click(n: usize) -> Msg {
        Msg::Editing(editing::Msg::read_click(n))
    }
}
