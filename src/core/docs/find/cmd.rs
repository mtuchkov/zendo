//! The commands of the find panel, which the docs group gives to the runtime (COMP-6).
use crate::core::shared::Ticket;
use crate::core::shared::agent_env::Sources;
use crate::core::shared::find_grep;
use crate::core::shared::find_grep::DirAsk;
use std::path::PathBuf;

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
