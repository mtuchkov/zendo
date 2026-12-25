//! The plain data of the commands of the search of a link and of the answers of the runtime
//! (LINK-3 to LINK-7, COMP-6): the candidates at a cursor, the search of a target, the comments of
//! a line, the open of a web address. The runtime looks; the search decides. No model lives here.
use crate::core::shared::Ticket;
use crate::core::shared::link_ask::{CodeLine, NoLink};
use crate::text::link_ref::Found;
use std::ops::Range;
use std::path::PathBuf;

/// The candidates of the links at a cursor, and where their targets are (LINK-7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkAsk {
    /// The candidates of each text of the cursor, in the order of the texts.
    pub found: Vec<Vec<Found>>,
    /// The folders of a relative path, in order.
    pub dirs: Vec<PathBuf>,
    pub notes: PathBuf,
    /// The document of the text.
    pub doc: Option<PathBuf>,
}

/// What a link opens, as the runtime found it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opening {
    /// A file, with the line of the link.
    File(PathBuf, Option<u32>),
    Url(String),
    /// The target of a markdown or a note link that does not exist (LINK-11).
    Missing(String),
}

/// An answer of the runtime to a command of the search of a link (COMP-6).
#[derive(Clone, Debug)]
pub enum News {
    /// What the link opens; none where no target of it is there. `ticket` and `or` come back
    /// from the command (LINK-3, TICKET-1).
    Found {
        ticket: Ticket,
        or: NoLink,
        opening: Option<Opening>,
    },
    /// The chars of the comments of the line of a search, from 0, end exclusive: none while the
    /// highlight has no kinds of the line (LINK-5).
    Comments {
        ticket: Ticket,
        spans: Vec<Range<usize>>,
    },
    /// The program of the system took `target`, or failed (LINK-4, LINK-12).
    Opened {
        target: String,
        failure: Option<String>,
    },
}

/// A command of the search of a link for the runtime.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Find the first candidate of a link whose target is there: a file, a note, a heading, a
    /// web address (LINK-3, LINK-7). `ticket` and `or` go back with the answer.
    Find {
        ticket: Ticket,
        or: NoLink,
        ask: Box<LinkAsk>,
    },
    /// Tell the comments of the line of a code file, from the highlight that the runtime has
    /// (LINK-5). `ticket` goes back with the answer.
    Comments { ticket: Ticket, code: CodeLine },
    /// Give a web address to the program of the system that opens it (LINK-4).
    Open(String),
}
