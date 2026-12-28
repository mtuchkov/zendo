//! The messages of the large that the root and the runtime send, built here so that they
//! name no message of a child of the group (COMP-5, step S6). Each one is written by hand: the
//! search of the code sees a function as an item, not one that a macro writes.
use crate::core::docs::editing::Msg;
use crate::core::docs::editing::large;
use crate::core::docs::editing::large::Move;
use crate::core::docs::editing::large::Step;
use std::path::PathBuf;

impl Msg {
    /// The watch of the disk tells that the file of the document that the view shows changed
    /// (A6W-31).
    pub(in crate::core::docs) fn large_touched() -> Msg {
        Msg::Large(large::Msg::Touched)
    }

    /// The file at `path` opens again: when the view shows it, its document is scanned again, and
    /// the place of the open waits for that scan (A6W-120).
    pub(in crate::core::docs) fn large_reopen(path: PathBuf) -> Msg {
        Msg::Large(large::Msg::Reopen(path))
    }

    /// The choice of the backup of the file at `path` is on the disk: a save of a large document
    /// that met that backup goes again (WRITE-26).
    pub(in crate::core::docs) fn large_chosen(path: PathBuf) -> Msg {
        Msg::Large(large::Msg::Chosen(path))
    }

    /// The exit asks: the edits of the document of the view go to the save, or, when they are in
    /// no file, the out `Stays` says that zendo stays open once (WRITE-7, WRITE-34).
    pub(in crate::core::docs) fn large_quit() -> Msg {
        Msg::Large(large::Msg::Quit)
    }

    /// The note pane shows the large document at `path`, longer than `budget`, `height` lines
    /// high: its owner opens with the view at the top, unless the view shows that document
    /// already.
    pub(in crate::core::docs) fn large_view(path: PathBuf, budget: u64, height: usize) -> Msg {
        Msg::Large(large::Msg::View {
            path,
            budget,
            height,
        })
    }

    /// The view moves; the screen has `height` lines.
    pub(in crate::core::docs) fn large_move(by: Move, height: usize) -> Msg {
        Msg::Large(large::Msg::Move { by, height })
    }

    /// The screen has `height` lines: the view keeps its cursor in it and in the document.
    pub(in crate::core::docs) fn large_fit(height: usize) -> Msg {
        Msg::Large(large::Msg::Fit { height })
    }

    /// A step of write mode on the document of the view; the screen has `height` lines.
    pub(in crate::core::docs) fn large_write(step: Step, height: usize) -> Msg {
        Msg::Large(large::Msg::Write { step, height })
    }
}
