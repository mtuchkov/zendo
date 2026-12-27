//! What the code group tells the root, and what it asks of the runtime (COMP-3, COMP-6).
use crate::core::codenav::lsp::{self, LspCmd};
use crate::core::shared::lsp::client::{Answer, Kind};
use std::ops::Range;
use std::path::PathBuf;

/// A command of the group for the runtime (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// A command of the language servers: a look at the disk, a command for a server, a measure
    /// of the memory (ADR 0037).
    Lsp(LspCmd),
}

/// A subscription of the group: a language server of a checkout, while the group wants it to run
/// (SUB-1, LSP-16). Its events come as messages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub {
    Server(lsp::Wanted),
}

/// What the code group tells its parent: what its children tell, but the messages between them,
/// which the group decides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Give the command to the runtime (COMP-6).
    Ask(Cmd),
    /// Say it in the flash line (LSP-4).
    Flash(String),
    /// A request that the root sent went to its server; `indexing` names the server while it is
    /// in its first indexing, which holds the answer back (NAV-24).
    Asked { indexing: Option<String> },
    /// A request of navigation waited, and is cancelled (NAV-7).
    Cancelled,
    /// The answer of the request of navigation, of the kind, about the name, where the user asked
    /// it: a place opens, more show in the Symbols tab, or the flash line says why none (NAV-6,
    /// NAV-8).
    Places {
        kind: Kind,
        name: String,
        answer: Answer,
    },
    /// The symbols of the project for the latest query of the Symbols tab (NAV-29).
    Symbols(Answer),
    /// The markdown of the answer for the hover, none for nothing to show: the root lays it at the
    /// width of the hover and gives it back with `Msg::hovered` (NAV-15, NAV-17).
    Hovered(Option<String>),
    /// The lines of the comments of the text that the server was asked for, none for an error: the
    /// root gives them back with the text that it holds, with `Msg::tokens` (FILES-119).
    Tokens(Option<Vec<Range<usize>>>),
    /// The lines of the comments of documentation of this text go to the document; with no version,
    /// its comments show as they are (FILES-119, FILES-120).
    Comments {
        path: PathBuf,
        version: Option<u64>,
        lines: Vec<Range<usize>>,
    },
    /// The hover needs where the user is: the root answers with `Msg::hover_at` or
    /// `Msg::close_hover` at a step, with `Msg::moved` or `Msg::off` at a move (BUDGET-1).
    Locate,
    /// The occurrences need the name under the cursor: the root answers with `Msg::looked`.
    Look,
    /// The hover went: a selection in it ends (NAV-13, NAV-14).
    HoverClosed,
    /// The hover took the wheel: a selection in it holds other cells (NAV-13).
    Scrolled,
    /// The name is not the name of the call where a call opened: the root asks about the name
    /// under the cursor (NAV-33).
    NoLevel,
}
