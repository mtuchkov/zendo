//! What the core asks the runtime to do (chapter 3 of the zendo book): each effect on the outer
//! world is a command, a value that `update` returns (COMMAND-1, COMMAND-3, COMMAND-4).
use super::{App, Commands, FileOp, PathBuf, StepOutput, Task, Ticket, version};
use crate::core::docs::large::LargeCmd;
use crate::core::lsp::LspCmd;
use crate::core::{
    agent as core_agent, agent_log, attention, background, base_pick, codex_trust, copies, docs,
    fonts, link_open, music, pointer, rekey, syntax_ask, tips,
};
use crate::docs::disk;
use crate::setup::config::layers;
use crate::telemetry;
use crate::text::decor::Highlight;

/// The effects of zendo on the outer world. Each stage of the move to the core and the runtime
/// (docs/milestones/tea-architecture.md) adds the commands of one kind of IO.
#[derive(Debug)]
pub enum Cmd {
    /// Write the text of a file of zendo itself in `.zendo`.
    Write { file: Own, text: own_text::OwnText },
    /// A command that gets no answer (COMMAND-9): it keeps its place in the order of a step.
    Safe(SafeCmd),
    /// A command of a child of the docs group: a command of a backup `name~~` that waits goes in
    /// the queue of the path of its file (WRITE-23).
    Docs(docs::Cmd),
    /// Read one text for `why`: a file, or a file in a commit of git.
    Read { why: Why, source: disk::Source },
    /// A command of the search of a link for the runtime (COMP-6): find the first candidate of a
    /// link whose target is there (LINK-3, LINK-7), or give a web address to the program of the
    /// system that opens it (LINK-4).
    LinkOpen(link_open::Cmd),
    /// Read the saved state of zendo and the undo history of the repository `root`.
    LoadState { root: PathBuf },
    /// A command of the log of the start for the runtime (COMP-6): add the lines to the log of
    /// the repository, `.zendo/agent.log` (TRUST-10); only a failure answers (COMMAND-8).
    AgentLog(agent_log::Cmd),
    /// A command of a child of the agent group for the runtime (COMP-6): what the message board
    /// asks of its journal, the questions about the checkouts of the forks (FORK-7, FORK-10,
    /// FORK-19, HISTORY-12), what the chat inputs ask: the files of the `@` suggestions, the
    /// file of a chip, the files that a paste names (CLAUDE-16, CLAUDE-49, CLAUDE-52), the commands
    /// of the terminals, those of the link: the start of the agent, the commands for it, and
    /// the search, the check and the questions of the light model (NAMES-15, NAMES-21), and the
    /// read of the input of a recap of the jobs (WORK-12).
    Agent(core_agent::Cmd),
    /// A command of the font list for the runtime (COMP-6): look at the fonts and the recipe of
    /// the terminal (FONT-34), or set a font by the recipe (FONT-35).
    Fonts(fonts::Cmd),
    /// A command of the music for the player of the lofi music (COMP-6).
    Music(music::Cmd),
    /// A command of the copies for the runtime (COMP-6): put the text on the clipboard of the
    /// system; only a failure answers (COMMAND-8).
    Copies(copies::Cmd),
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
    /// Read the clipboard of the system for a paste into `into`.
    ReadClipboard { into: PasteInto },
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

/// A command that gets no answer: it only changes the memory of the runtime, or hands its work
/// over to a worker that owns the result (COMMAND-9, ADR 0042). A panic in its work sends the
/// failure of the guard (COMMAND-10).
#[derive(Clone, Debug, PartialEq)]
pub enum SafeCmd {
    /// Cancel the task of the request `ticket` of the field `task`: its answer is old (TICKET-6,
    /// TICKET-7). The executor aborts the task (TICKET-8).
    Cancel(Task, Ticket),
    /// The core follows the file that a new note got: the commands from here on name it
    /// (NOTE-35).
    NoteFollowed { asked: PathBuf },
    /// One event of an action of the user for the telemetry log (TELEM-1); its writer owns the
    /// write (TELEM-5, TELEM-11).
    Record(telemetry::Event),
    /// A safe command of the attention: the bell of the terminal (ATTN-1, ATTN-12).
    Attention(attention::SafeCmd),
    /// A safe command of the font list: the escape sequence of the recipe, which the loop writes
    /// to the terminal between two frames (FONT-35).
    Fonts(fonts::SafeCmd),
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

    /// The command of the root for the agent group: the command of one of its children, or of
    /// the group itself (COMP-5). The root names only its child, the group (COMP-2).
    pub fn agent(cmd: impl Into<core_agent::Cmd>) -> Self {
        Cmd::Agent(cmd.into())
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
