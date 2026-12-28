//! The messages of the large that the root and the runtime send, built here so that they
//! name no message of a child of the group (COMP-5, step S6). Each one is written by hand: the
//! search of the code sees a function as an item, not one that a macro writes.
use crate::core::docs::{Msg, editing};
use crate::core::shared::large_doc::{Move, Step};
use std::path::PathBuf;

impl Msg {
    /// The watch of the disk tells that the file of the document that the view shows changed
    /// (A6W-31).
    pub fn large_touched() -> Msg {
        Msg::Editing(editing::Msg::large_touched())
    }

    /// The file at `path` opens again: when the view shows it, its document is scanned again, and
    /// the place of the open waits for that scan (A6W-120).
    pub(in crate::core::docs) fn large_reopen(path: PathBuf) -> Msg {
        Msg::Editing(editing::Msg::large_reopen(path))
    }

    /// The exit asks: the edits of the document of the view go to the save, or, when they are in
    /// no file, the out `Stays` says that zendo stays open once (WRITE-7, WRITE-34).
    pub fn large_quit() -> Msg {
        Msg::Editing(editing::Msg::large_quit())
    }

    /// The writes of the exit ended, or its time limit did: a save of edits in no file that still
    /// runs keeps zendo open once, with the out `Stays` (DOC-36).
    pub fn large_settle() -> Msg {
        Msg::Editing(editing::Msg::large_settle())
    }

    /// The note pane shows the large document at `path`, longer than `budget`, `height` lines
    /// high: its owner opens with the view at the top, unless the view shows that document
    /// already.
    pub fn large_view(path: PathBuf, budget: u64, height: usize) -> Msg {
        Msg::Editing(editing::Msg::large_view(path, budget, height))
    }

    /// The view moves; the screen has `height` lines.
    pub fn large_move(by: Move, height: usize) -> Msg {
        Msg::Editing(editing::Msg::large_move(by, height))
    }

    /// The screen has `height` lines: the view keeps its cursor in it and in the document.
    pub fn large_fit(height: usize) -> Msg {
        Msg::Editing(editing::Msg::large_fit(height))
    }

    /// A step of write mode on the document of the view; the screen has `height` lines.
    pub fn large_write(step: Step, height: usize) -> Msg {
        Msg::Editing(editing::Msg::large_write(step, height))
    }
}
