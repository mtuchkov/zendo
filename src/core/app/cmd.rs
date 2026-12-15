//! What the core asks the runtime to do (chapter 3 of the zendo book): each effect on the outer
//! world is a command, a value that `update` returns (COMMAND-1, COMMAND-3, COMMAND-4).
use super::{App, Commands, FileOp, PathBuf, StepOutput, Task, TermCmd, Ticket, version};
use crate::agent::api;
use crate::agent::api::Api;
use crate::core::docs::large::LargeCmd;
use crate::core::lsp::LspCmd;
use crate::core::{
    agent as core_agent, attention, background, base_pick, codex_trust, docs, fonts, link_open,
    music, pointer, rekey, syntax_ask, tips,
};
use crate::docs::disk;
use crate::setup::config;
use crate::setup::config::layers;
use crate::text::decor::Highlight;
use crate::{agent as crate_agent, telemetry};
use std::collections::BTreeMap;

/// The effects of zendo on the outer world. Each stage of the move to the core and the runtime
/// (docs/milestones/tea-architecture.md) adds the commands of one kind of IO.
#[derive(Debug)]
pub enum Cmd {
    /// Write the text of a file of zendo itself in `.zendo`.
    Write { file: Own, text: own_text::OwnText },
    /// The core follows the file that a new note got: the commands from here on name it
    /// (NOTE-35).
    NoteFollowed { asked: PathBuf },
    /// A command of a child of the docs group: a command of a backup `name~~` that waits goes in
    /// the queue of the path of its file (WRITE-23).
    Docs(docs::Cmd),
    /// Cancel the task of the request `ticket` of the field `task`: its answer is old (TICKET-6, TICKET-7).
    Cancel(Task, Ticket),
    /// Read one text for `why`: a file, or a file in a commit of git.
    Read { why: Why, source: disk::Source },
    /// A command of the search of a link for the runtime (COMP-6): find the first candidate of a
    /// link whose target is there (LINK-3, LINK-7), or give a web address to the program of the
    /// system that opens it (LINK-4).
    LinkOpen(link_open::Cmd),
    /// Read the saved state of zendo and the undo history of the repository `root`.
    LoadState { root: PathBuf },
    /// Find the light models on the machine: the one that names sessions and images, and the
    /// one of the key hints (NAMES-15, REKEY-6). They get the variables of the agents, `env`
    /// (ENV-1).
    FindApi {
        kind: config::Kind,
        names: Option<String>,
        hints: Option<String>,
        env: BTreeMap<String, String>,
    },
    /// Add the lines to the log of the repository, `.zendo/agent.log` (TRUST-10).
    Log(Vec<String>),
    /// A command of a child of the agent group for the runtime (COMP-6): what the message board
    /// asks of its journal, and the questions about the checkouts of the forks (FORK-7, FORK-10,
    /// FORK-19, HISTORY-12).
    AgentGroup(core_agent::Cmd),
    /// A command of the font list for the runtime (COMP-6): look at the fonts and the recipe of
    /// the terminal (FONT-34), set a font by the recipe (FONT-35), or write the escape sequence
    /// of the recipe, which the loop writes to the terminal between two frames.
    Fonts(fonts::Cmd),
    /// A command of the music for the player of the lofi music (COMP-6).
    Music(music::Cmd),
    /// One event of an action of the user for the telemetry log (TELEM-1).
    Record(telemetry::Event),
    /// Put the text on the clipboard of the system.
    Copy(String),
    /// A command of the attention for the loop of the program (COMP-6): the bell of the terminal
    /// (ATTN-1).
    Attention(attention::Cmd),
    /// A command of the tips for the runtime (COMP-6): read from the config file whether the user
    /// wants the tips (TIPS-7). `layers`: the files of the run over the config, which the root
    /// knows (PROFILE-11, REPO-1).
    Tips {
        ask: tips::Cmd,
        layers: layers::Sources,
    },
    /// A command of the background processes for the runtime (COMP-6): the stop or the kill
    /// signal to a process group (BG-3, BG-9).
    Background(background::Cmd),
    /// A command of the change of a key for the runtime (COMP-6): write the keys of one action and
    /// read the keymap again (REKEY-2), or ask the light model for free keys (REKEY-3).
    /// `layers`: with a write, the files of the run over the config, whose keymap it reads, which
    /// the root knows (REPO-1).
    Rekey {
        ask: rekey::Cmd,
        layers: Option<layers::Sources>,
    },
    /// A command for the service of the terminals: the Claude Code sessions and the shells.
    Term(TermCmd),
    /// Start the process of the agent `command` in `root`, with its log in the file `log`.
    StartAgent {
        command: String,
        env: BTreeMap<String, String>,
        root: PathBuf,
        log: PathBuf,
    },
    /// A command for the agent process.
    Agent(crate_agent::Cmd),
    /// Check that the light model `api` can be used: the `claude` login (NAMES-21).
    CheckApi(Api),
    /// One question to the light model.
    AskApi {
        api: Api,
        question: api::Question,
        prompt: String,
        image: Option<PathBuf>,
    },
    /// List the files of the repository for the `@` suggestions of the chat input of slot `session`.
    ListFiles { root: PathBuf, session: usize },
    /// A question of the syntaxes: the search for the extensions that no syntax covers (SYNTAX-1),
    /// with the `layers` of the run that name the file of a decline (REPO-3), or the load of the
    /// plugin folder (SYNTAX-5).
    Syntax {
        ask: syntax_ask::Cmd,
        layers: layers::Sources,
    },
    /// A question of the machine: the trust of the hooks of zendo in the Codex config
    /// (CODEXCLI-6), or the font recipe (CMD-31).
    Codex(codex_trust::Cmd),
    /// Git for the base window of the worktree changed view (FILES-91 to FILES-95).
    Base(base_pick::Cmd),
    /// Highlight the code of a window of a document into the cache of the view, away from the
    /// loop (DOC-3, ASYNC-4); a result needs no ticket: its key is the hash of its input (TICKET-9).
    Highlight(Box<Highlight>),
    /// A command of the pointer for the loop of the program (COMP-6): read the text of a mouse
    /// selection from the cells of the last frame (MOUSE-2).
    Pointer(pointer::Cmd),
    /// Tell whether `text`, pasted into the chat, is nothing but paths of files that are there.
    DroppedFiles { text: String },
    /// Read the clipboard of the system for a paste into `into`.
    ReadClipboard { into: PasteInto },
    /// Open the file of a chip of agent session `session`: its text for the chip window, or the
    /// program of the system for an image and for a file that is not text (CLAUDE-49, CLAUDE-52).
    OpenChip {
        session: usize,
        ticket: Ticket,
        label: String,
        path: PathBuf,
        image: bool,
    },
    /// Read what the recap of the first file of `candidates` that needs one takes: its text,
    /// and what git has of it. A candidate: the path from `root`, and the hash of the text that
    /// its recap is of. `auto`: a recap that the user did not ask for.
    RecapInput {
        root: PathBuf,
        candidates: Vec<(String, Option<String>)>,
        auto: bool,
    },
    /// A scan or a read of a byte range of a large document, off the loop (A6b draft).
    Large(LargeCmd),
    /// One operation on a file of the repository; the answer gives the operation back.
    File(FileOp),
    /// Change one setting in the config file of the user; only its line changes (CMD-19).
    /// The setting goes to the last overrides file of the run that sets it, or to the overrides
    /// file of the run when the repository file sets it (REPO-3); else to the profile file of the
    /// run when it sets it, else to `config` (PROFILE-23).
    SetConfig {
        config: PathBuf,
        layers: layers::Sources,
        setting: Setting,
    },
    /// A look for the languages of a checkout, or a command for a language server (ADR 0037).
    Lsp(LspCmd),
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
    /// A click on the file of a step in the transcript: the file opens at its line (INTER-9).
    /// The output that the step kept goes with it (INTER-15); only the latest click counts (S81-74).
    Step {
        place: String,
        line: Option<u32>,
        output: Option<StepOutput>,
        ticket: Ticket,
    },
    /// A tab of the note pane shows this file: the runtime tells whether it is there (TABS-4).
    Tab(PathBuf),
}

/// A file of zendo itself in `.zendo`, whole in one write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Own {
    /// `db.json`: the saved state.
    State,
    /// `db.log.json`: the undo loglets of the documents (UNDO-4).
    Logs,
}

/// The saved state changed: the runtime writes it.
pub(crate) fn save_state(app: &mut App, cmds: &mut Commands) {
    cmds.push(Cmd::Write {
        file: Own::State,
        text: app.state.text().into(),
    });
}

impl Cmd {
    /// The command of the root for the docs group: the command of one of its children, or of
    /// the group itself (COMP-5). The root names only its child, the group (COMP-2).
    pub fn docs(cmd: impl Into<docs::Cmd>) -> Self {
        Cmd::Docs(cmd.into())
    }
}

#[path = "own_text.rs"]
pub(crate) mod own_text;

#[path = "cmd_order.rs"]
mod order;

#[path = "cmd_setting.rs"]
mod setting;
pub use setting::Setting;

#[cfg(test)]
#[path = "cmd_tests.rs"]
mod tests;
