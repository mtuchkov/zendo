//! The messages of the servers of the core: what the parent sees and asks, what the runtime tells,
//! and what the servers ask of the parent (COMP-1).
use super::{Answer, Instant, Kind, Language, PathBuf, Run, Want};
use crate::core::shared::lsp;
use crate::core::shared::lsp::client;

/// What the core asks of the runtime for the servers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LspCmd {
    /// Look at the disk for what the choice of the languages `langs` in `checkout` needs (LSP-2,
    /// LSP-3, LSP-8); the answer is `News::Found`.
    Look {
        checkout: PathBuf,
        langs: Vec<Language>,
    },
    /// A command for the server of a start, while it runs.
    Send(Run, client::Cmd),
    /// Measure the free memory of the machine (LSP-15); the answer is `News::Memory`.
    Memory,
}

/// What the runtime tells about the servers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    /// What the look found in the checkout: the core keeps the languages that are on.
    Found { checkout: PathBuf, looked: Looked },
    /// An event of the server of a start.
    Event(Run, client::Event),
    /// The free memory of the machine in bytes; none where the runtime cannot tell.
    Memory(Option<u64>),
}

/// What the look at the disk found for the choice of the languages of a checkout (LSP-2, LSP-8).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Looked {
    /// The real folder of the main checkout of the repository; none outside a repository.
    pub main: Option<PathBuf>,
    /// Each language of the look, with its lists `on` and `off` as real folders.
    pub listed: Vec<(String, lsp::Listed)>,
    /// The languages that the checkout has (LSP-2).
    pub has: Vec<String>,
}

impl Looked {
    /// The languages whose choice is on for the main checkout and that the checkout has, in the
    /// order of the look (LSP-3, LSP-8).
    pub fn on(&self) -> Vec<String> {
        let Some(main) = &self.main else {
            return Vec::new();
        };
        let on = |(name, listed): &&(String, lsp::Listed)| {
            listed.choice(main) == lsp::Choice::On && self.has.contains(name)
        };
        self.listed
            .iter()
            .filter(on)
            .map(|(name, _)| name.clone())
            .collect()
    }
}

/// What the parent sees at the end of a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    pub now: Instant,
    /// The user trusts the location of the run and `[lsp]` has no error (LSP-19, PROFILE-14).
    pub allowed: bool,
    /// The repository of the run: the trust of the location covers the checkouts in it (TRUST-7).
    pub root: PathBuf,
    /// The checkout of the active agent session; none until the start knows it.
    pub active: Option<PathBuf>,
    /// The document whose text zendo holds: in write mode the text of the note pane (LSP-17). A
    /// server has only this document open: the client owns the text of an open document, so a
    /// document that zendo holds no more reads its file on disk again.
    pub held: Option<Held>,
}

/// The document of the note pane with the version of its text; the text only when the servers
/// want it (`Lsp::wants_text`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub path: PathBuf,
    pub version: u64,
    pub text: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    Follow(Seen),
    News(News, Instant),
    /// A request at the char `column` of the line `line` of `path`, at `at`.
    Ask {
        kind: Kind,
        path: PathBuf,
        line: usize,
        column: usize,
        at: Instant,
    },
    /// A request of the server of `path` at no place: the calls of an item (NAV-33) or the symbols
    /// of the project (NAV-29), at `at`.
    Other {
        path: PathBuf,
        other: Other,
        at: Instant,
    },
    /// The request of the kind that waits is not wanted any more (NAV-7).
    Cancel(Want),
}

/// A request at no place of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Other {
    /// The calls of the function of `item`: those out of it where `outgoing` (NAV-33).
    Calls {
        item: client::CallItem,
        outgoing: bool,
    },
    /// The symbols of the project whose name matches `query`, with the dependencies where `deps`
    /// (NAV-29, NAV-37).
    Symbols { query: String, deps: bool },
    /// The semantic tokens of the file, for the places of its comments of documentation
    /// (FILES-120).
    Tokens,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    Do(LspCmd),
    /// Say it in the flash line (LSP-4).
    Say(String),
    /// A request went to its server; `indexing` names the server while it is in its first
    /// indexing, which holds the answer back (NAV-24).
    Asked {
        indexing: Option<String>,
    },
    /// The answer of the latest request of the kind (TICKET-1, TICKET-2).
    Answered(Want, Answer),
}
