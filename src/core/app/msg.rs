//! The one input of the core (chapter 2 of the zendo book): each event from outside is a message,
//! a value that says what occurred, and each message goes into `update` (MSG-1, MSG-2, MSG-5).
//! The runtime brings the time with the message; the core reads no clock (MSG-3).
use super::*;

/// What can change the state. A message holds data only (MSG-6).
#[derive(Debug)]
pub enum Msg {
    Key(KeyEvent),
    Paste(String),
    /// A mouse event, with the elements under the pointer in the last frame (MOUSE-1).
    Pointer(Pointed),
    /// The terminal got or lost the focus.
    Focus(bool),
    /// The terminal has this size now (LAYOUT-4).
    Resize { width: u16, height: u16 },
    /// The terminal told its keyboard protocol when its modes went on; `legacy`: not the kitty
    /// protocol, where `ctrl-shift-s` comes as `ctrl-s`.
    Keyboard { legacy: bool },
    Agent(Event),
    /// The poll of the services, until each of them is a subscription.
    Tick,
    /// The find service has a result: the files of the repository, or the matches of a query.
    Found(crate::docs::grep::Out),
    /// The titles of files, and whether each is text, for the rows of the find panel.
    FindMeta(Vec<(PathBuf, String, bool)>),
    /// The file of the selected row of the find panel, and the blocks of its body with the rows
    /// around the match rendered; none: it does not read.
    FindPreview { ticket: Ticket, note: Option<Box<Note>>, kept: Option<Box<crate::text::markdown::Kept>> },
    /// The short timer of a drag at the edge of the transcript.
    Pulse,
    /// The cache of the view has new highlight of code: the screen draws it (DOC-6).
    Highlighted,
    /// The cache of the view has the diff of the delta pane for an input: the model takes its rows
    /// (VIEW-7).
    Diffed(Box<crate::core::app::Diffed>, Vec<u64>),
    /// The diff of the input with this key failed: the pane keeps the diff that it shows (FAIL-1).
    DiffFailed(u64),
    /// The text of the changes of the note for a question about them, with its label (WORK-8).
    DeltaTold { label: String, diff: String },
    /// The writer wrote, at the time of this message, a frame that is not older than the frame
    /// with this number: the number of `Frame` messages before it (RESP-1, FRAME-7).
    Drawn { frame: u64 },
    /// The runtime draws the screen after messages: the thread that the chat shows lays the items
    /// of its window that the events since the last fit changed (MODEL-7). An event lays nothing:
    /// a burst of events before one draw costs one layout.
    Frame,
    /// The write of a file of zendo ended; the failure, if it failed (COMMAND-2).
    Wrote { file: Own, failure: Option<String> },
    /// A command of the kind `command` ended by a defect of zendo, with `error`; the answer of
    /// the command, when it has one, comes beside this message (COMMAND-2, FAIL-1).
    CommandFailed { command: String, error: String },
    /// The write of a document ended: the text that the file holds now, or the failure.
    NoteWritten { path: PathBuf, result: Result<crate::text::shared::Shared, String> },
    /// The hash of a text of the library, which the runtime made (BUDGET-1).
    NoteHashed { body: crate::text::shared::Shared, hash: String },
    /// Room for the text of the next save, which the runtime made (BUDGET-1).
    SpareMade(String),
    /// The writer of the runtime ended the writes of `path` up to its request `done`, counted from
    /// the start, with the requests that a later one took the place of (WRITE-2, S76-21).
    WritesEnded { path: PathBuf, done: u64 },
    /// The question of the thread `key` did not go to the agent: the write of a note that it
    /// reads failed, for the reason `why`, which names the note (COMMAND-7).
    QuestionNotSent { key: String, why: String },
    /// A document was not written: its file holds `disk`, a change from outside zendo.
    NoteOutside { path: PathBuf, disk: String },
    /// The watch of the folders of the documents did not start, for this reason: the look of
    /// each second goes on (FAIL-1, S75-7).
    WatchFailed(String),
    /// The limit of the watches of the user stopped the watch of the folders of the tree: the
    /// number of its folders, and the limit where the system tells it (FILES-104).
    TreeWatchLimit { folders: usize, limit: Option<u64> },
    /// The watch of the folders of the tree did not start, for this reason: the tree walks at its
    /// interval (FAIL-1).
    TreeWatchFailed(String),
    /// What the runtime found at the file `path` and its backup, or did with them (WRITE-23).
    Backup { path: PathBuf, found: crate::core::app::conflicts::Found },
    /// A new note got the file `at`: a file with the name `asked` was there (NOTE-35).
    NotePlaced { asked: PathBuf, at: PathBuf },
    /// The documents as they are on the disk, the newest first; `gone` are the files from outside
    /// the notes folder that are there no more.
    NotesLoaded { ticket: Ticket, notes: Vec<Note>, gone: Vec<PathBuf>, busy: Vec<PathBuf> },
    /// The load of the documents failed: the notes folder cannot be read (FAIL-1).
    NotesFailed { ticket: Ticket, error: String },
    /// What the link at a cursor opens; none: no target of it is there. `ticket` and `or` come
    /// back from the command (LINK-3, TICKET-1).
    LinkFound { ticket: Ticket, or: NoLink, opening: Option<crate::docs::link_find::Opening> },
    /// The program of the system took `target`, or failed (LINK-4, LINK-12).
    OpenedOutside { target: String, failure: Option<String> },
    /// A text that the core asked for; none when there is no such file or commit.
    WasRead { why: Why, text: Option<String> },
    /// The text of the file `rel` at a base of the delta for the read `ticket`, with what the base
    /// was (WORK-15, WORK-17).
    BaseRead { rel: String, ticket: Ticket, read: Box<crate::docs::tree::base::AtBase> },
    /// The answer of the open `ticket` of `path`: the note of its file, when the open read it, and
    /// the blocks of its body; no blocks: it could not be read (DOC-9). `refused`: why a file that
    /// is there could not be read, without its name (S71-21, S71-28).
    DocumentOpened { ticket: u64, path: PathBuf, read: Option<Box<Note>>, kept: Option<Box<crate::text::markdown::Kept>>, refused: Option<String> },
    /// The answer of the open `ticket` of `path`, a file longer than `budget`: it opens from the
    /// windows of a large document, with that budget, and is not read whole (A6b draft).
    LargeOpened { ticket: u64, path: PathBuf, budget: u64 },
    /// The answer of a source of annotations of a document (DOC-19, DOC-24).
    Annotated(Box<crate::core::editor::Annotated>),
    /// The saved state of zendo and the undo history.
    StateLoaded(Saved),
    /// The light models on the machine: the one of the names, the one of the key hints.
    ApiFound { names: Option<crate::agent::api::Api>, hints: Option<crate::agent::api::Api> },
    /// The source of the board: the journal changed, or a process of a post came or went; the
    /// posts whose process runs.
    BoardStirred { alive: Vec<String> },
    /// The answer of the journal of the message board.
    Board(Box<crate::core::board_link::BoardNews>),
    /// The recommended fonts that are not on the machine, whether the font recipe of the
    /// terminal works, and the font that it set last.
    FontsSeen { missing: Vec<String>, works: bool, current: Option<String> },
    /// The font recipe set a font, with an escape sequence for the terminal, or failed.
    FontSet { family: String, name: String, result: Result<Option<String>, String> },
    /// What the sync of the notes repository wants the user to know now; none: nothing.
    SyncLabel(Option<String>),
    /// The audio output of the music plays, or it died (LOFI-3).
    MusicOutput(bool),
    /// The answer of the check for a newer zendo: the newer commit, or none.
    UpdateFound(Option<String>),
    /// The user wants the tips, as the config file says.
    TipsLoaded(bool),
    /// A scan of the process tree: the process of zendo, the processes, and the groups that
    /// the model lists and that are still there.
    Procs { me: u32, procs: Vec<crate::procs::Proc>, exist: Vec<u32> },
    /// A process group got no stop signal: it is not a background process.
    StopRefused { pgid: u32, label: String },
    /// What is new in the terminals: their facts, the ones that ended, the messages of Claude
    /// Code.
    Terms(Box<crate::session::News>),
    /// The screens of the terminals that changed.
    Screens(Vec<(usize, crate::session::Snap)>),
    /// The program of a terminal did not start.
    TermFailed { n: usize, error: String },
    /// The light model can be used, or not: the answer of the check.
    ApiChecked(Option<crate::agent::api::Api>),
    /// The answer of the light model to one question, or its error.
    ApiAnswer { question: crate::agent::api::Question, result: Result<String, String> },
    /// The changes of a worktree, for its recap.
    WorktreeDiff { wt: PathBuf, diff: String, name: String, base: Option<String> },
    /// The files of the repository, for the `@` suggestions of an agent session.
    FilesListed { session: usize, files: Vec<PathBuf> },
    /// The answer to a question about the checkouts of the forks.
    Forks(crate::core::app::forks::io::Told),
    /// The answer to a question about the Codex config (CODEXCLI-6).
    Codex(crate::core::codex_trust::Told),
    /// The folders in a folder of the repository.
    FoldersListed { parent: String, names: Vec<PathBuf> },
    /// What git told for the base window (FILES-91 to FILES-95).
    Base(crate::docs::tree::base::Answer),
    /// The clipboard of the system, for the paste key: an image as a file, or text; for the
    /// chat also the files that the text names (`Dropped`).
    Clipboard { into: PasteInto, image: Option<PathBuf>, text: Option<String>, files: Option<Vec<PathBuf>> },
    /// The text of a mouse selection, as the last frame showed it; `chat`: it goes to the chat
    /// input as a chip (PANES-44), else to the clipboard.
    ScreenText { text: String, chat: bool },
    /// The files that a text pasted into the chat names, when it is nothing but paths of files
    /// that are there: what a terminal pastes when files are dropped on it.
    Dropped { text: String, files: Option<Vec<PathBuf>> },
    /// What the file of a chip gave.
    ChipOpened { session: usize, ticket: Ticket, label: String, opened: crate::docs::disk::Opened },
    /// The input of a recap; none: no file needs one, or its file is not there.
    RecapInput { auto: bool, input: Option<Box<crate::docs::disk::RecapInput>> },
    /// What a look at the disk found.
    DiskSeen(Box<crate::docs::disk::Seen>),
    /// `project-structure.toml` as it is now.
    StructureLoaded(Box<crate::docs::disk::StructureNow>),
    /// The files whose text differs from the last visit that counted, for the ask `ticket`.
    FilesMarked { ticket: Ticket, marks: std::collections::BTreeSet<PathBuf> },
    /// The answer of a scan or a read of a large document (A6b draft).
    Large(crate::core::docs::large::LargeMsg),
    /// The answer to a scan of the file tree.
    TreeScanned(Box<crate::docs::tree::Scanned>),
    /// A file operation ended. A new file comes with its first text.
    FileDone { op: FileOp, result: Result<Option<String>, Refusal> },
    /// The change of a setting in the config ended.
    ConfigSet { setting: Setting, failure: Option<String> },
    /// The write of the keys of an action ended: the keymap as it is now, or the failure.
    KeysWritten { word: String, result: Result<Box<KeysNow>, String> },
    /// The languages of a checkout, or an event of a language server (ADR 0037).
    Lsp(crate::core::lsp::News),
    /// Whose each file of the question `ticket` of the tabs of session `session` is (TABS-21).
    TabsWhose { session: usize, ticket: Ticket, files: crate::core::tabs::whose::Files, whose: Vec<crate::core::tabs::whose::Whose>, rules: Vec<PathBuf> },
}

/// The keymap after a write of keys, read again from the config.
#[derive(Debug)]
pub struct KeysNow {
    /// The file that got the keys.
    pub path: PathBuf,
    pub keys: crate::keys::Keymap,
    pub problems: Vec<String>,
    /// The keymap file that the config names.
    pub file: Option<String>,
}

impl Msg {
    /// The type of the message, for the records of the time budget (BUDGET-3).
    pub fn kind(&self) -> &'static str {
        match self {
            Msg::Key(_) => "Key",
            Msg::Paste(_) => "Paste",
            Msg::Pointer(_) => "Pointer",
            Msg::Focus(_) => "Focus",
            Msg::Resize { .. } => "Resize",
            Msg::Keyboard { .. } => "Keyboard",
            Msg::CommandFailed { .. } => "CommandFailed",
            Msg::Agent(_) => "Agent",
            Msg::Tick => "Tick",
            Msg::Found(_) => "Found",
            Msg::FindMeta(_) => "FindMeta",
            Msg::FindPreview { .. } => "FindPreview",
            Msg::Pulse => "Pulse",
            Msg::Highlighted => "Highlighted",
            Msg::Diffed(..) => "Diffed",
            Msg::DiffFailed(_) => "DiffFailed",
            Msg::DeltaTold { .. } => "DeltaTold",
            Msg::Drawn { .. } => "Drawn",
            Msg::Frame => "Frame",
            answer => answer.answer_kind(),
        }
    }

    /// The type of an answer of the runtime to a command.
    fn answer_kind(&self) -> &'static str {
        match self {
            Msg::Wrote { .. } => "Wrote",
            Msg::NoteWritten { .. } => "NoteWritten",
            Msg::NoteHashed { .. } => "NoteHashed",
            Msg::SpareMade(_) => "SpareMade",
            Msg::WritesEnded { .. } => "WritesEnded",
            Msg::NoteOutside { .. } => "NoteOutside",
            Msg::Backup { .. } => "Backup",
            Msg::WatchFailed(_) => "WatchFailed",
            Msg::TreeWatchLimit { .. } => "TreeWatchLimit",
            Msg::TreeWatchFailed(_) => "TreeWatchFailed",
            Msg::QuestionNotSent { .. } => "QuestionNotSent",
            Msg::NotePlaced { .. } => "NotePlaced",
            Msg::NotesLoaded { .. } => "NotesLoaded",
            Msg::NotesFailed { .. } => "NotesFailed",
            Msg::WasRead { .. } => "WasRead",
            Msg::BaseRead { .. } => "BaseRead",
            Msg::LinkFound { .. } => "LinkFound",
            Msg::OpenedOutside { .. } => "OpenedOutside",
            Msg::DocumentOpened { .. } => "DocumentOpened",
            Msg::LargeOpened { .. } => "LargeOpened",
            Msg::Annotated(_) => "Annotated",
            Msg::StateLoaded(_) => "StateLoaded",
            Msg::ApiFound { .. } => "ApiFound",
            Msg::BoardStirred { .. } => "BoardStirred",
            Msg::Board(_) => "Board",
            Msg::FontsSeen { .. } => "FontsSeen",
            Msg::FontSet { .. } => "FontSet",
            Msg::SyncLabel(_) => "SyncLabel",
            Msg::MusicOutput(_) => "MusicOutput",
            Msg::UpdateFound(_) => "UpdateFound",
            Msg::TipsLoaded(_) => "TipsLoaded",
            Msg::Procs { .. } => "Procs",
            Msg::StopRefused { .. } => "StopRefused",
            Msg::Terms(_) => "Terms",
            Msg::Screens(_) => "Screens",
            Msg::TermFailed { .. } => "TermFailed",
            Msg::ApiChecked(_) => "ApiChecked",
            Msg::ApiAnswer { .. } => "ApiAnswer",
            Msg::WorktreeDiff { .. } => "WorktreeDiff",
            Msg::FilesListed { .. } => "FilesListed",
            Msg::Forks(_) => "Forks",
            Msg::Codex(_) => "Codex",
            Msg::FoldersListed { .. } => "FoldersListed",
            Msg::Base(_) => "Base",
            Msg::Clipboard { .. } => "Clipboard",
            Msg::Dropped { .. } => "Dropped",
            Msg::ScreenText { .. } => "ScreenText",
            Msg::ChipOpened { .. } => "ChipOpened",
            Msg::RecapInput { .. } => "RecapInput",
            Msg::DiskSeen(_) => "DiskSeen",
            Msg::StructureLoaded(_) => "StructureLoaded",
            Msg::FilesMarked { .. } => "FilesMarked",
            Msg::TreeScanned(_) => "TreeScanned",
            Msg::FileDone { .. } => "FileDone",
            Msg::ConfigSet { .. } => "ConfigSet",
            Msg::KeysWritten { .. } => "KeysWritten",
            Msg::Large(_) => "Large",
            Msg::Lsp(_) => "Lsp",
            Msg::TabsWhose { .. } => "TabsWhose",
            // The messages that `kind` names itself.
            Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_) | Msg::Focus(_) | Msg::Resize { .. } | Msg::Keyboard { .. } | Msg::CommandFailed { .. } | Msg::Agent(_) | Msg::Tick => self.kind(),
            Msg::Found(_) | Msg::FindMeta(_) | Msg::FindPreview { .. } | Msg::Pulse | Msg::Highlighted | Msg::Diffed(..) | Msg::DiffFailed(_) | Msg::DeltaTold { .. } | Msg::Drawn { .. } | Msg::Frame => self.kind(),
        }
    }
}
