//! What the find panel and the work tell the root through the docs group, in the form that the
//! root takes: the router of the outs of the group (`files_apply::docs_said`) maps each out to
//! one of these, so that the compiler checks that each out has its taker, and no taker gives an
//! out back to the router.
use crate::core::shared::Ticket;
use crate::core::shared::lsp::client::Symbol;
use crate::core::shared::work_io::Cmd as WorkCmd;
use std::path::PathBuf;

/// What the find panel tells the root (FIND-1, FIND-4, FIND-11, FIND-12, NAV-29).
pub(in crate::core) enum Find {
    /// Make the list of the mode of the panel again.
    List,
    /// The screen under the panel comes back (FIND-12).
    Back,
    /// The read of the preview with this ticket is old (TICKET-6, TICKET-7).
    Cancel(Ticket),
    /// `path` is the most recent file (FIND-4).
    Recent(PathBuf),
    /// Ask the server of `from` for the symbols of the project (NAV-29, NAV-37).
    Symbols {
        query: String,
        deps: bool,
        from: PathBuf,
    },
    /// Ask the agent the question about all notes (FIND-41).
    AskAll(String),
    /// Open the file that the panel found, at the line of its match (FIND-11).
    Open { path: PathBuf, line: Option<usize> },
    /// Open the place of the symbol (NAV-29, NAV-36).
    OpenSymbol(Symbol),
    /// The query line took the key (NAV-29).
    Took,
    /// Code opened the panel in another agent session than the active one (NAV-7).
    Left,
    /// Open the panel, as `alt-/` opens it (FIND-1).
    Show,
}

/// What the delta and the visit tell the root (WORK-1, WORK-4, WORK-8, ASYNC-4).
pub(in crate::core) enum Work {
    /// The delta pane is open, or closed.
    Open(bool),
    /// A command of the delta, in the order of the step.
    Do(WorkCmd),
    /// The read of the text at the base with this ticket is old (TICKET-6, TICKET-7).
    Cancel(Ticket),
    /// A visit of the path that counted as work ended, with its scrolls and clicks and whether it
    /// edited the document, and the text of the document now (WORK-1, WORK-4).
    Ended(PathBuf, u32, bool, Option<String>),
    /// The changes of the note against the label came (WORK-8).
    Changes(String, String),
    /// The note has no changes to ask about.
    NoChanges,
    /// Let the visit follow the note on screen (WORK-1).
    Sync,
    /// The diff of the input key of the path, at the width, needs an ask (ASYNC-4, VIEW-4).
    DiffWanted(PathBuf, u64, usize),
    /// The document of the visit that counts as work, if any (WORK-1).
    Counted(Option<PathBuf>),
}
