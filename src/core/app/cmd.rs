//! What the core asks the runtime to do (chapter 3 of the zendo book): each effect on the outer
//! world is a command, a value that `update` returns (COMMAND-1, COMMAND-3, COMMAND-4).
use super::*;
use crate::keys::Key;

/// The effects of zendo on the outer world. Each stage of the move to the core and the runtime
/// (docs/milestones/tea-architecture.md) adds the commands of one kind of IO.
#[derive(Debug)]
pub enum Cmd {
    /// Write the text of a file of zendo itself in `.zendo`.
    Write { file: Own, text: own_text::OwnText },
    /// Write `body` to the document `path` if the file is still the base `base`: its text, or the
    /// hash of its bytes (none: no file); else answer with what it holds, and write nothing
    /// (WRITE-10, WRITE-13, WRITE-15). `queued`: the core built `body` on the body of the write of
    /// the path before it, which still waits or runs, and not on the file (WRITE-2).
    WriteNote { path: PathBuf, body: crate::text::shared::Shared, base: Option<BaseHash>, queued: bool, new: bool },
    /// The core follows the file that a new note got: the commands from here on name it
    /// (NOTE-35).
    NoteFollowed { asked: PathBuf },
    /// A command of a backup `name~~` that waits, in the queue of the path of its file (WRITE-23).
    Reconcile(crate::core::app::conflicts::Reconcile),
    /// Cancel the task of the request `ticket` of the field `task`: its answer is old (TICKET-6, TICKET-7).
    Cancel(Task, Ticket),
    /// Read the notes of the folder `dir`, the files `extra` from outside it, and `open` (A6W-91).
    LoadNotes { ticket: Ticket, dir: PathBuf, extra: Vec<PathBuf>, open: Option<PathBuf> },
    /// Read one text for `why`: a file, or a file in a commit of git.
    Read { why: Why, source: crate::docs::disk::Source },
    /// Find the first candidate of a link whose target is there: a file, a note, a heading, a web
    /// address (LINK-3, LINK-7). `ticket` and `or` go back with the answer.
    FindLink { ticket: Ticket, or: NoLink, ask: Box<LinkAsk> },
    /// Give a web address to the program of the system that opens it (LINK-4).
    OpenOutside(String),
    /// The user clicked an annotation of the document `path`: its source takes the message of the
    /// annotation (DOC-23). No source of annotations runs yet.
    Annotation { path: PathBuf, click: u64 },
    /// Open the document `path` (DOC-9): read it, or take `text` that the library has, and parse
    /// and wrap as `wrap` says the part of its body that `visible` names, in one command, for a
    /// document of each size.
    OpenDocument { ticket: u64, path: PathBuf, text: Option<String>, wrap: Wrap, visible: Visible },
    /// Read the saved state of zendo and the undo history of the repository `root`.
    LoadState { root: PathBuf },
    /// Find the light models on the machine: the one that names sessions and images, and the
    /// one of the key hints (NAMES-15, REKEY-6). They get the variables of the agents, `env`
    /// (ENV-1).
    FindApi { kind: crate::setup::config::Kind, names: Option<String>, hints: Option<String>, env: std::collections::BTreeMap<String, String> },
    /// Add the lines to the log of the repository, `.zendo/agent.log` (TRUST-10).
    Log(Vec<String>),
    /// What the model asks of the journal of the message board in `dir`, for the repository
    /// `repo`; `at` is the place that the model read to: the journal file and the offset in it.
    Board(crate::core::board_link::Cmd),
    /// Look at the fonts in `dirs` and at the recipe of `terminal` in the file `recipes`
    /// (FONT-34).
    LookAtFonts { dirs: Vec<PathBuf>, recipes: PathBuf, terminal: String },
    /// Set the font `family` in `terminal` by its recipe (FONT-35).
    SetFont { recipes: PathBuf, terminal: String, family: String, name: String },
    /// An escape sequence for the terminal of zendo: the loop writes it between two frames.
    Escape(String),
    /// A command for the player of the lofi music.
    Music(crate::music::Ask),
    /// One event of an action of the user for the telemetry log (TELEM-1).
    Record(crate::telemetry::Event),
    /// Put the text on the clipboard of the system.
    Copy(String),
    /// Ring the bell of the terminal (ATTN-1).
    Ring,
    /// Read from the config file whether the user wants the tips (TIPS-7).
    /// `layers`: the files of the run over the config (PROFILE-11, REPO-1).
    LoadTips { config: PathBuf, layers: crate::setup::config::layers::Sources },
    /// Send the stop signal to the process group `pgid`, or the kill signal with `force`.
    StopGroup { pgid: u32, force: bool, label: String },
    /// A command for the service of the terminals: the Claude Code sessions and the shells.
    Term(TermCmd),
    /// Start the process of the agent `command` in `root`, with its log in the file `log`.
    StartAgent { command: String, env: std::collections::BTreeMap<String, String>, root: PathBuf, log: PathBuf },
    /// A command for the agent process.
    Agent(crate::agent::Cmd),
    /// Check that the light model `api` can be used: the `claude` login (NAMES-21).
    CheckApi(crate::agent::api::Api),
    /// One question to the light model.
    AskApi { api: crate::agent::api::Api, question: crate::agent::api::Question, prompt: String, image: Option<PathBuf> },
    /// The changes of the worktree `wt` against the merge base with its base, for its recap: the
    /// chosen one, or none for the default, and the name of the base for the prompt (FILES-93,
    /// FILES-97).
    WorktreeDiff { root: PathBuf, wt: PathBuf, base: Option<String>, name: String },
    /// List the files of the repository for the `@` suggestions of the chat input of slot `session`.
    ListFiles { root: PathBuf, session: usize },
    /// Find the extensions of the text files of the repository that no syntax covers (SYNTAX-1),
    /// and the file of the settings `config` and `layers` that the setting `key`, `[highlight]`,
    /// goes to (REPO-3).
    FindUncovered { root: PathBuf, declined: Vec<String>, key: &'static str, config: PathBuf, layers: crate::setup::config::layers::Sources },
    /// Load the syntaxes again from the plugin folder (SYNTAX-5).
    LoadSyntaxes { dir: PathBuf },
    /// A question about the checkouts of the forks (FORK-7, FORK-10, FORK-19, HISTORY-12).
    Forks(crate::core::app::forks::io::ForkAsk),
    /// A question about the trust of the hooks of zendo in the Codex config (CODEXCLI-6).
    Codex(crate::core::codex_trust::Ask),
    /// List the folders in the folder `parent` of the repository, for the completion of a path.
    ListFolders { root: PathBuf, parent: String },
    /// Git for the base window of the worktree changed view (FILES-91 to FILES-95).
    Base(crate::docs::tree::base::Ask),
    /// The find panel asks its service, which walks and searches away from the UI loop
    /// (ADR 0017).
    Find(FindCmd),
    /// Read the title of each file of `paths`, and whether it is text, for the rows of the find
    /// panel.
    FindMeta { paths: Vec<PathBuf> },
    /// Read the file of the selected row of the find panel, for its preview: parse and wrap, at
    /// `width`, the rows of a screen of `height` rows around the source line `line` (BUDGET-1).
    FindPreview { ticket: Ticket, path: PathBuf, line: usize, width: usize, height: usize },
    /// Highlight the code of a window of a document into the cache of the view, away from the
    /// loop (DOC-3, ASYNC-4); a result needs no ticket: its key is the hash of its input (TICKET-9).
    Highlight(Box<crate::text::decor::Highlight>),
    /// Make the diff of the delta pane into the cache of the view, away from the loop (ASYNC-4,
    /// VIEW-4); its key is the key of its input (TICKET-9).
    Diff(Box<crate::text::decor::DiffAsk>),
    /// Make the text of the changes of the note for a question about them, away from the loop
    /// (ASYNC-4, WORK-8).
    DeltaText(Box<crate::text::decor::DeltaText>),
    /// Read the text of a mouse selection from the cells of the last frame: the user selected
    /// what the screen showed (MOUSE-2).
    ReadScreen(crate::text::select::Selection),
    /// Tell whether `text`, pasted into the chat, is nothing but paths of files that are there.
    DroppedFiles { text: String },
    /// Read the clipboard of the system for a paste into `into`.
    ReadClipboard { into: PasteInto },
    /// Open the file of a chip of agent session `session`: its text for the chip window, or the
    /// program of the system for an image and for a file that is not text (CLAUDE-49, CLAUDE-52).
    OpenChip { session: usize, ticket: Ticket, label: String, path: PathBuf, image: bool },
    /// Read what the recap of the first file of `candidates` that needs one takes: its text,
    /// and what git has of it. A candidate: the path from `root`, and the hash of the text that
    /// its recap is of. `auto`: a recap that the user did not ask for.
    RecapInput { root: PathBuf, candidates: Vec<(String, Option<String>)>, auto: bool },
    /// Look at the disk beside the documents: the notes folder, the checkouts, the structure file.
    LookAtDisk(crate::docs::disk::Look),
    /// A scan or a read of a byte range of a large document, off the loop (A6b draft).
    Large(crate::core::docs::large::LargeCmd),
    /// Read `project-structure.toml` of `root`.
    LoadStructure { root: PathBuf },
    /// Tell which files of `known` (path from `root`, hash of the text) have a different text now;
    /// the answer returns `ticket` (TICKET-4).
    HashFiles { ticket: Ticket, root: PathBuf, known: Vec<(String, String)> },
    /// Make the hash of a text of the library, off the loop (BUDGET-1).
    HashNote { body: crate::text::shared::Shared },
    /// Make room for the text of a save of `bytes` bytes, with its pages, off the loop (BUDGET-1).
    Spare { bytes: usize },
    /// Walk the files of the view of the file tree, or ask git for the changes of a worktree.
    ScanTree(crate::docs::tree::Scan),
    /// One operation on a file of the repository; the answer gives the operation back.
    File(FileOp),
    /// Change one setting in the config file of the user; only its line changes (CMD-19).
    /// The setting goes to the last overrides file of the run that sets it, or to the overrides
    /// file of the run when the repository file sets it (REPO-3); else to the profile file of the
    /// run when it sets it, else to `config` (PROFILE-23).
    SetConfig { config: PathBuf, layers: crate::setup::config::layers::Sources, setting: Setting },
    /// Write the keys of one action, and read the keymap again (REKEY-2).
    /// `layers`: the files of the run over the config, whose keymap it reads (REPO-1).
    WriteKeys { config: PathBuf, layers: crate::setup::config::layers::Sources, target: rekey::KeyTarget, keys: Vec<Key>, word: String },
}

/// What the find panel asks of its service.
#[derive(Clone, Debug)]
pub enum FindCmd {
    /// Walk the files of the roots again, and read the syntaxes of the plugins of the folder and
    /// the rules of `[find]` of the settings of `config` and the files of `layers` over it again:
    /// the panel opens (FIND-39, FIND-57, REPO-1).
    /// `open` numbers the open of the panel, so that the answers of an older walk do not count;
    /// `notes` are the notes folders, for the modes of the files of dir (FIND-62).
    Walk { roots: Vec<PathBuf>, notes: Vec<PathBuf>, plugins: PathBuf, config: PathBuf, layers: crate::setup::config::layers::Sources, open: u64 },
    /// Search for the query with the number `seq`, in dir by pages; the search of an older number
    /// stops (FIND-40, FIND-62).
    Search { seq: u64, ask: crate::docs::grep::Ask, dir: Option<crate::docs::grep::DirAsk> },
    /// The next page of dir of the query `seq`: `want` more files of the mode `view` from the place
    /// `place` in the order of dir, where the last page ended; `fill` numbers this `more` (FIND-66,
    /// FIND-74, FIND-75).
    More { seq: u64, view: usize, want: usize, fill: u64, place: usize },
    /// The mode in view changed: each `more` before the number `fill` stops (FIND-75).
    Halt { fill: u64 },
    /// No search for now: the running one stops.
    Stop { seq: u64 },
    /// The panel closed: the search stops, and the worker forgets the files (ADR 0038).
    Close { seq: u64 },
}

/// Where the paste key puts the clipboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasteInto {
    /// The chat input: an image is an attachment, text can be dropped files.
    Chat,
    /// The text field that has the keys when the clipboard comes.
    Field,
    /// The editor of write mode.
    Editor,
}

/// What a text that the runtime reads is for, with the ticket of the request where a later
/// request replaces it (TICKET-4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// `m` or `u` held in read mode: the other version of the open document (FILES-45, FILES-47).
    Peek(version::Other, Ticket),
    /// The delta pane: the file of this path in git HEAD.
    DeltaHead(String, Ticket),
    /// A click on the file of a step in the transcript: the file opens at its line (INTER-9).
    /// The output that the step kept goes with it (INTER-15); only the latest click counts (S81-74).
    Step { place: String, line: Option<u32>, output: Option<StepOutput>, ticket: Ticket },
    /// A tab of the note pane shows this file: the runtime tells whether it is there (TABS-4).
    Tab(PathBuf),
}

/// An operation on a file of the repository, from the file tree or the notes list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileOp {
    Delete { path: PathBuf },
    /// Rename or move: the runtime makes the folder of `target`, and refuses a target that is
    /// there. `done` is the word for the message, "renamed" or "moved"; none for a move that the
    /// model made by itself and shows already.
    Move { old: PathBuf, target: PathBuf, done: Option<&'static str> },
    /// A new file: a markdown note gets `title` in the text of `template`, or alone; a file with
    /// no title is empty. The runtime refuses a path that is there.
    Make { path: PathBuf, title: Option<String>, template: Option<PathBuf> },
    MakeFolder { path: PathBuf },
}

/// Why the runtime did not do a file operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A file with the name of the target is there.
    Exists,
    Failed(String),
}

/// A file of zendo itself in `.zendo`, whole in one write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Own {
    /// `db.json`: the saved state.
    State,
    /// `db.log.json`: the undo loglets of the documents (UNDO-4).
    Logs,
}

/// The wrap of a document that opens: the column of prose, or the code pane `columns` wide with
/// the code width `width`, whose gutter needs the number of lines of the text (DOC-8, DOC-9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrap {
    Prose(usize),
    Code { columns: u16, width: u16 },
}

/// The part of a document that its open renders (DOC-9): the screen of `height` rows and the
/// margin, around the source line `line` where the open goes, the top for 0, with `lead` rows of
/// the screen above it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Visible {
    pub line: usize,
    pub lead: usize,
    pub height: usize,
}

impl Wrap {
    /// The width of the text of `text` in the read view.
    pub fn width(self, text: &str) -> usize {
        match self {
            Wrap::Prose(width) => width,
            Wrap::Code { columns, width } => usize::from(crate::core::ui::code_column(ratatui::layout::Rect::new(0, 0, columns, 1), width, text.lines().count()).1.width),
        }
    }

    pub fn code(self) -> bool {
        matches!(self, Wrap::Code { .. })
    }
}

/// The saved state changed: the runtime writes it.
pub(crate) fn save_state(app: &mut App, cmds: &mut Commands) {
    cmds.push(Cmd::Write { file: Own::State, text: app.state.text().into() });
}

#[path = "own_text.rs"]
pub(crate) mod own_text;

#[path = "cmd_order.rs"]
mod order;

#[path = "cmd_setting.rs"]
mod setting;
pub use setting::Setting;
