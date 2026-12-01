//! What the core asks the runtime to do (chapter 3 of the zendo book): each effect on the outer
//! world is a command, a value that `update` returns (COMMAND-1, COMMAND-3, COMMAND-4).
use super::*;
use crate::keys::Key;
use crate::setup::config::UserConfig;

/// The effects of zendo on the outer world. Each stage of the move to the core and the runtime
/// (docs/milestones/tea-architecture.md) adds the commands of one kind of IO.
#[derive(Debug)]
pub enum Cmd {
    /// Write the text of a file of zendo itself in `.zendo`.
    Write { file: Own, text: String },
    /// Write `body` to the document `path` if the file still holds `base` (none: no file); else
    /// answer with what it holds, and write nothing (WRITE-13, WRITE-15).
    WriteNote { path: PathBuf, body: String, base: Option<String>, new: bool },
    /// The core follows the file that a new note got: the commands from here on name it
    /// (NOTE-35).
    NoteFollowed { asked: PathBuf },
    /// Read the notes of the folder `dir` and the files `extra` from outside it.
    LoadNotes { ticket: Ticket, dir: PathBuf, extra: Vec<PathBuf> },
    /// Read one text for `why`: a file, or a file in a commit of git.
    Read { why: Why, source: crate::docs::disk::Source },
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
    Board { dir: PathBuf, repo: String, at: (u64, u64), asks: Vec<crate::core::board_link::BoardAsk> },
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
    /// `profile`: the profile of the run, whose file goes over the config (PROFILE-11).
    LoadTips { config: PathBuf, profile: Option<String> },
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
    /// The changes of the worktree `wt` against the merge base with main, for its recap.
    WorktreeDiff { root: PathBuf, wt: PathBuf },
    /// List the files of the repository for the `@` suggestions of agent session `session`.
    ListFiles { root: PathBuf, session: usize },
    /// List the folders in the folder `parent` of the repository, for the completion of a path.
    ListFolders { root: PathBuf, parent: String },
    /// The find panel asks its service, which walks and searches away from the UI loop
    /// (ADR 0017).
    Find(FindCmd),
    /// Read the title of each file of `paths`, and whether it is text, for the rows of the find
    /// panel.
    FindMeta { paths: Vec<PathBuf> },
    /// Read the file of the selected row of the find panel, for its preview.
    FindPreview { ticket: Ticket, path: PathBuf },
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
    /// Read `project-structure.toml` of `root`.
    LoadStructure { root: PathBuf },
    /// Tell which files of `known` (path from `root`, hash of the text) have a different text now.
    HashFiles { root: PathBuf, known: Vec<(String, String)> },
    /// Walk the files of the view of the file tree, or ask git for the changes of a worktree.
    ScanTree(crate::docs::tree::Scan),
    /// One operation on a file of the repository; the answer gives the operation back.
    File(FileOp),
    /// Change one setting in the config file of the user; only its line changes (CMD-19).
    /// The setting goes to the profile file of the run when it sets it, else to `config`
    /// (PROFILE-23).
    SetConfig { config: PathBuf, profile: Option<String>, setting: Setting },
    /// Write the keys of one action, and read the keymap again (REKEY-2).
    WriteKeys { config: PathBuf, profile: Option<String>, target: rekey::KeyTarget, keys: Vec<Key>, word: String },
}

/// What the model asks of the service of the terminals. `n` is a slot: an agent session, or
/// `shell(i)` for terminal `i`. A size is rows, columns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TermCmd {
    /// Start the Claude Code session of agent session `n` with the session ID `id` and the
    /// first prompt `prompt`; `env`: the variables of the agents (ENV-1).
    Open { n: usize, command: crate::session::Command, env: std::collections::BTreeMap<String, String>, id: String, prompt: Option<String>, root: PathBuf, size: (u16, u16) },
    /// Start the shell of terminal `i`; `shell`: its program, `env`: the variables of the agents
    /// for a shell (ENV-5), `home`: its home directory.
    OpenShell { i: usize, root: PathBuf, shell: Option<String>, env: std::collections::BTreeMap<String, String>, home: Option<PathBuf>, size: (u16, u16) },
    /// Input for the program of slot `n`.
    Write { n: usize, bytes: Vec<u8> },
    /// Paste `text` into the program of slot `n`, bracketed where the program asks for it.
    /// `soft`: without bracketed paste a new line goes as alt-enter. `submit`: then enter.
    Paste { n: usize, text: String, soft: bool, submit: bool },
    /// Put `command` into the shell of terminal `i` when its prompt is ready; `run`: and press
    /// `enter`.
    Put { i: usize, command: String, run: bool },
    /// Scroll the screen of slot `n` through the lines that left it.
    Scroll { n: usize, up: bool },
    Size { n: usize, size: (u16, u16) },
    /// Tell the facts of the terminals as they are now: the quit decides with them.
    Tell,
    StopAll,
}

/// What the find panel asks of its service.
#[derive(Clone, Debug)]
pub enum FindCmd {
    /// Walk the files of the roots again: the panel opens (FIND-39).
    Walk(Vec<PathBuf>),
    /// Search for the query with the number `seq`; the search of an older number stops (FIND-40).
    Search { seq: u64, ask: crate::docs::grep::Ask },
    /// No search for now: the running one stops.
    Stop { seq: u64 },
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
    Step { place: String, line: Option<u32> },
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

/// One setting of the config that a button of zendo changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Setting {
    Sound(bool),
    /// `word` is what the status bar says about the change.
    Music { on: bool, word: String },
    TipsOff,
}

impl Setting {
    pub fn apply(&self, user: &mut UserConfig) {
        match self {
            Setting::Sound(on) => user.sound = Some(*on),
            Setting::Music { on, .. } => user.music = Some(*on),
            Setting::TipsOff => user.tips = Some(false),
        }
    }

    /// The key of the setting in the config file.
    pub fn key(&self) -> &'static str {
        match self {
            Setting::Sound(_) => "sound",
            Setting::Music { .. } => "music",
            Setting::TipsOff => "tips",
        }
    }
}

impl Cmd {
    /// Whether the order of this command among the commands of its kind counts: two writes of
    /// one file end in the order in which the core asked for them.
    pub fn in_order(&self) -> bool {
        match self {
            // A read comes after the writes that were asked for before it.
            Cmd::Write { .. } | Cmd::WriteNote { .. } | Cmd::NoteFollowed { .. } | Cmd::LoadNotes { .. } | Cmd::File(_) | Cmd::SetConfig { .. } | Cmd::WriteKeys { .. } => true,
            // A walk of a large repository or git must not hold a write (ADR 0009).
            Cmd::ScanTree(_) | Cmd::LookAtDisk(_) | Cmd::HashFiles { .. } | Cmd::Read { .. } | Cmd::RecapInput { .. } | Cmd::OpenChip { .. } => false,
            Cmd::Find(_) | Cmd::FindMeta { .. } | Cmd::FindPreview { .. } => false,
            Cmd::ListFiles { .. } | Cmd::ListFolders { .. } => false,
            Cmd::Term(_) | Cmd::Ring | Cmd::LoadTips { .. } | Cmd::Record(_) | Cmd::Music(_) | Cmd::LookAtFonts { .. } | Cmd::Escape(_) | Cmd::ReadScreen(_) => false,
            Cmd::SetFont { .. } | Cmd::Board { .. } | Cmd::LoadState { .. } => true,
            Cmd::FindApi { .. } => false,
            // The last copy is the one that the clipboard keeps.
            Cmd::Copy(_) => true,
            // The signals of a quit go out before the program ends.
            Cmd::StopGroup { .. } | Cmd::Log(_) => true,
            Cmd::StartAgent { .. } | Cmd::Agent(_) | Cmd::CheckApi(_) | Cmd::AskApi { .. } | Cmd::WorktreeDiff { .. } => false,
            // The text of a paste comes before the keys after it are done with.
            Cmd::ReadClipboard { .. } | Cmd::DroppedFiles { .. } => true,
            Cmd::LoadStructure { .. } => true,
        }
    }
}

/// The saved state changed: the runtime writes it.
pub(crate) fn save_state(app: &mut App, cmds: &mut Commands) {
    cmds.push(Cmd::Write { file: Own::State, text: app.state.text() });
}


