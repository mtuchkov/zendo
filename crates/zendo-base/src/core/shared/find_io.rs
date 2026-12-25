//! The plain data of the commands of the find panel, of the news that the runtime answers (ADR
//! 0017, FIND-3, FIND-36, COMP-6): the commands of its worker, the titles of files, the file of its
//! preview; and of what the panel tells, which the docs group gives on to the root (COMP-3). The
//! runtime and the worker do the work; the panel decides. No model lives here.
use crate::core::shared::Ticket;
use crate::core::shared::agent_env::Sources;
use crate::core::shared::find_grep;
use crate::core::shared::find_grep::DirAsk;
use crate::core::shared::lsp::client::Symbol;
use crate::core::shared::note::Note;
use crate::text::field::Typed;
use crate::text::markdown;
use std::path::PathBuf;

/// What code found, for the Symbols tab: the title and the places, or with no title the symbols of
/// the project for the query, from the document and the agent session where code opened the panel
/// (NAV-29).
pub type FromCode = (Option<String>, Vec<Symbol>, PathBuf, usize);

/// A command of the find panel.
#[derive(Clone, Debug)]
pub enum Cmd {
    /// A command for the worker, which walks and searches away from the UI loop (ADR 0017): a
    /// service of the runtime takes it.
    Worker(WorkerCmd),
    /// Read the title of each file of `paths`, and whether it is text, for the rows of the panel.
    Titles { paths: Vec<PathBuf> },
    /// Read the file of the selected row, for its preview: parse and wrap, at `width`, the rows of
    /// a screen of `height` rows around the source line `line` (BUDGET-1).
    Preview {
        ticket: Ticket,
        path: PathBuf,
        line: usize,
        width: usize,
        height: usize,
    },
}

/// What the find panel asks of its worker.
#[derive(Clone, Debug)]
pub enum WorkerCmd {
    /// Walk the files of the roots again, and read the syntaxes of the plugins of the folder and
    /// the rules of `[find]` of the settings of `config` and the files of `layers` over it again:
    /// the panel opens (FIND-39, FIND-57, REPO-1).
    /// `open` numbers the open of the panel, so that the answers of an older walk do not count;
    /// `notes` are the notes folders, for the modes of the files of dir (FIND-62).
    Walk {
        roots: Vec<PathBuf>,
        notes: Vec<PathBuf>,
        plugins: PathBuf,
        config: PathBuf,
        layers: Sources,
        open: u64,
    },
    /// Search for the query with the number `seq`, in dir by pages; the search of an older number
    /// stops (FIND-40, FIND-62).
    Search {
        seq: u64,
        ask: find_grep::Ask,
        dir: Option<DirAsk>,
    },
    /// The next page of dir of the query `seq`: `want` more files of the mode `view` from the place
    /// `place` in the order of dir, where the last page ended; `fill` numbers this `more` (FIND-66,
    /// FIND-74, FIND-75).
    More {
        seq: u64,
        view: usize,
        want: usize,
        fill: u64,
        place: usize,
    },
    /// The mode in view changed: each `more` before the number `fill` stops (FIND-75).
    Halt { fill: u64 },
    /// No search for now: the running one stops.
    Stop { seq: u64 },
    /// The panel closed: the search stops, and the worker forgets the files (ADR 0038).
    Close { seq: u64 },
}

/// What the runtime tells the find panel: the root gives it on through the docs group (COMP-6).
#[derive(Debug)]
pub enum News {
    /// What the worker sent: the files of the walk, or the matches of a query (FIND-36).
    Found(find_grep::Out),
    /// The titles and the text test of files came.
    Titles(Vec<(PathBuf, String, bool)>),
    /// The file of a preview came, with the blocks of its body.
    Preview {
        ticket: Ticket,
        note: Option<Box<Note>>,
        kept: Option<Box<markdown::Kept>>,
    },
}

/// What the find panel tells its parent.
#[derive(Clone, Debug)]
pub enum Out {
    /// A command for the runtime: for the worker, a read of the titles of files, or the read of
    /// the file of the preview with the rows of a screen around the line of the match.
    Do(Cmd),
    /// Make the list of the mode again.
    List,
    /// The screen under the panel comes back (FIND-12).
    Back,
    /// The read of the preview with this ticket is old: a newer one replaced it, or the panel
    /// closed (TICKET-6, TICKET-7).
    Cancel(Ticket),
    /// `path` is the most recent file (FIND-4).
    Recent(PathBuf),
    /// What a key did in the query.
    Typed(Typed),
    /// Ask the server of `from` for the symbols of the project for `query`, with the dependencies
    /// where `deps`; an empty query asks nothing (NAV-29, NAV-37).
    Symbols {
        query: String,
        deps: bool,
        from: PathBuf,
    },
    /// Ask the agent the question `0` about all notes (FIND-41).
    Ask(String),
    /// Open the file `path` in the note pane, at the line of its match (FIND-11).
    Open { path: PathBuf, line: Option<usize> },
    /// Open the place of the symbol (NAV-29, NAV-36).
    OpenSymbol(Symbol),
    /// The query line took the key: it names what code found and takes no text (NAV-29).
    Took,
    /// Code opened the panel in another agent session than the active one (NAV-7).
    Left,
    /// Open the panel, as `alt-/` opens it (FIND-1).
    Show,
}
