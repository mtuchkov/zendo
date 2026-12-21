//! The view of the editor (COMP-1, VIEW-1): what the screen draws of the editor of one pass, as
//! plain data: the read cursor, the selection of read mode and the scroll, the mode, and the state
//! of the save. It reads the writer and changes nothing; the screen takes these values from it, not
//! from the reader or the draft of the model. One module of the screen still waits: `ui::code_hover`
//! takes the scroll of the editor in front from its reader, since the view would make it name the
//! pass (#290).
use super::{Mode, Pass, Pos, Writer};
use chrono::{DateTime, Local};

/// One editor as the screen draws it: a few values, no row of the text (BUDGET-1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Screen {
    /// The first row on the screen.
    pub scroll: usize,
    /// The read cursor: a row and a char of the shown text. Write mode has its cursor in the source
    /// lines of the text, not here.
    pub row: usize,
    pub col: usize,
    /// The other end of the selection of read mode.
    pub anchor: Option<Pos>,
    /// The selection of read mode, start before end, both ends in it.
    pub selection: Option<(Pos, Pos)>,
    /// Read mode or write mode (ACTIVE-2).
    pub mode: Mode,
    /// Write mode: a part of the text is selected (the selection of write mode).
    pub text_selected: bool,
    /// The text has a change that no save wrote.
    pub dirty: bool,
    /// The time of the last save of this run.
    pub saved_at: Option<DateTime<Local>>,
    /// The text has a file: a new note has none before its first save.
    pub file: bool,
}

impl Writer {
    /// The view of the editor that the pass `pass` looks at (FLOAT-8).
    pub fn view(&self, pass: Pass) -> Screen {
        let seen = self.seen(pass);
        let reader = seen.reader();
        Screen {
            scroll: reader.scroll,
            row: reader.row,
            col: reader.col,
            anchor: reader.anchor,
            selection: reader.selection(),
            mode: seen.mode(),
            text_selected: seen.editor().selection().is_some(),
            dirty: seen.editor().dirty,
            saved_at: seen.saved_at(),
            file: seen.path().is_some(),
        }
    }
}

#[cfg(test)]
#[path = "screen_tests.rs"]
mod tests;
