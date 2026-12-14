//! The one input of the core (chapter 2 of the zendo book): each event from outside is a message,
//! a value that says what occurred, and each message goes into `update` (MSG-1, MSG-2, MSG-5).
//! The runtime brings the time with the message; the core reads no clock (MSG-3).
use super::{
    Event, FileOp, KeyEvent, Own, PasteInto, PathBuf, Pointed, Refusal, Saved, Setting, Ticket, Why,
};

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
    Resize {
        width: u16,
        height: u16,
    },
    /// The terminal told its keyboard protocol when its modes went on; `legacy`: not the kitty
    /// protocol, where `ctrl-shift-s` comes as `ctrl-s`.
    Keyboard {
        legacy: bool,
    },
    Agent(Event),
    /// The poll of the services, until each of them is a subscription.
    Tick,
    /// The cache of the view has new highlight of code: the screen draws it (DOC-6).
    Highlighted,
    /// The writer wrote, at the time of this message, a frame that is not older than the frame
    /// with this number: the number of `Frame` messages before it (RESP-1, FRAME-7).
    Drawn {
        frame: u64,
    },
    /// The runtime draws the screen after messages: the thread that the chat shows lays the items
    /// of its window that the events since the last fit changed (MODEL-7). An event lays nothing:
    /// a burst of events before one draw costs one layout.
    Frame,
    /// The write of a file of zendo ended; the failure, if it failed (COMMAND-2).
    Wrote {
        file: Own,
        failure: Option<String>,
    },
    /// A message of the status bar, which the root passes on to the status bar (COMP-5): the
    /// runtime tells with it a failure that the user sees there, a command that ended by a defect
    /// of zendo and a watch that did not start (COMMAND-2, FAIL-1).
    Status(crate::core::status::Msg),
    /// The question of the thread `key` did not go to the agent: the write of a note that it
    /// reads failed, for the reason `why`, which names the note (COMMAND-7).
    QuestionNotSent {
        key: String,
        why: String,
    },
    /// A message of the question of the limit of the watches, which the root passes on to the
    /// question (COMP-5): the source of the tree tells with it that the limit of the watches of
    /// the user stopped the watch of the folders of the tree (FILES-104).
    WatchLimit(crate::core::watch_limit::Msg),
    /// A new note got the file `at`: a file with the name `asked` was there (NOTE-35).
    NotePlaced {
        asked: PathBuf,
        at: PathBuf,
    },
    /// An answer of the runtime to the search of a link, which the root passes on to it (COMP-5,
    /// COMP-6): what the link at a cursor opens (LINK-3, TICKET-1), and whether the program of the
    /// system took a web address (LINK-4, LINK-12).
    LinkOpen(crate::core::link_open::News),
    /// A text that the core asked for; none when there is no such file or commit.
    WasRead {
        why: Why,
        text: Option<String>,
    },
    /// The saved state of zendo and the undo history.
    StateLoaded(Saved),
    /// The light models on the machine: the one of the names, the one of the key hints.
    ApiFound {
        names: Option<crate::agent::api::Api>,
        hints: Option<crate::agent::api::Api>,
    },
    /// A message of a child of the agent group, which the root passes on to the group (COMP-5):
    /// the runtime tells with it what the source of the message board saw, the answer of the
    /// journal, and the answers about the checkouts of the forks (COMP-6).
    AgentGroup(crate::core::agent::Msg),
    /// A message of the font list, which the root passes on to the font list (COMP-5): the
    /// runtime tells with it the fonts that it found and the end of a set of a font (FONT-34,
    /// FONT-35).
    Fonts(crate::core::fonts::Msg),
    /// A message of the music, which the root passes on to the music (COMP-5): the player of the
    /// runtime tells with it that its output plays or died (LOFI-3).
    Music(crate::core::music::Msg),
    /// A message of the version, which the root passes on to the version (COMP-5): the runtime
    /// tells with it the answer of the check for a newer zendo, the newer commit or none.
    Version(crate::core::version::Msg),
    /// A message of the tips, which the root passes on to the tips (COMP-5): the runtime tells
    /// with it whether the config file wants the tips (TIPS-7).
    Tips(crate::core::tips::Msg),
    /// A message of the attention, which the root passes on to the attention (COMP-5): a test
    /// sends with it what the parts of the core tell the attention, the bell, a blink, a seen
    /// slot, the sound button.
    Attention(crate::core::attention::Msg),
    /// A message of the background processes, which the root passes on to them (COMP-5): the
    /// runtime tells with it a scan of the process tree, and a group that got no stop signal.
    Background(crate::core::background::Msg),
    /// A message of the change of a key, which the root passes on to it (COMP-5): the runtime
    /// tells with it the end of a write of the keys and the answer of the light model (REKEY-2,
    /// REKEY-7, REKEY-27).
    Rekey(crate::core::rekey::Msg<crate::core::app::rekey::Active>),
    /// What is new in the terminals: their facts, the ones that ended, the messages of Claude
    /// Code.
    Terms(Box<crate::session::News>),
    /// The screens of the terminals that changed.
    Screens(Vec<(usize, crate::session::Snap)>),
    /// The program of a terminal did not start.
    TermFailed {
        n: usize,
        error: String,
    },
    /// The light model can be used, or not: the answer of the check.
    ApiChecked(Option<crate::agent::api::Api>),
    /// The answer of the light model to one question, or its error.
    ApiAnswer {
        question: crate::agent::api::Question,
        result: Result<String, String>,
    },
    /// The files of the repository, for the `@` suggestions of an agent session.
    FilesListed {
        session: usize,
        files: Vec<PathBuf>,
    },
    /// A message of the question about the syntaxes (SYNTAX-1, SYNTAX-2), and the news of the
    /// plugin folder of the syntaxes and of their load (SYNTAX-5).
    Syntax(crate::core::syntax_ask::Msg),
    /// A message of the questions of the machine: the trust of the hooks of zendo in the Codex
    /// config (CODEXCLI-6) and the font recipe (CMD-31).
    Codex(crate::core::codex_trust::Msg),
    /// A message of the base window of the worktree changed view: what git told (FILES-91 to
    /// FILES-95).
    Base(crate::core::base_pick::Msg),
    /// The clipboard of the system, for the paste key: an image as a file, or text; for the
    /// chat also the files that the text names (`Dropped`).
    Clipboard {
        into: PasteInto,
        image: Option<PathBuf>,
        text: Option<String>,
        files: Option<Vec<PathBuf>>,
    },
    /// A message of the pointer, which the root passes on to the pointer (COMP-5): the short
    /// timer of a drag at the edge of the transcript, and the text of a mouse selection as the
    /// last frame showed it.
    Mouse(crate::core::pointer::Msg),
    /// The files that a text pasted into the chat names, when it is nothing but paths of files
    /// that are there: what a terminal pastes when files are dropped on it.
    Dropped {
        text: String,
        files: Option<Vec<PathBuf>>,
    },
    /// What the file of a chip gave.
    ChipOpened {
        session: usize,
        ticket: Ticket,
        label: String,
        opened: crate::docs::disk::Opened,
    },
    /// The input of a recap; none: no file needs one, or its file is not there.
    RecapInput {
        auto: bool,
        input: Option<Box<crate::docs::disk::RecapInput>>,
    },
    /// What the runtime tells the docs group, which the root passes on to the group (COMP-5,
    /// COMP-6): room for the text of the next save (BUDGET-1), the answer of a scan, a read or a
    /// save of a large document (A6b draft), and the answer of a scan of the file tree and
    /// `project-structure.toml` (ADR 0009).
    Docs(crate::core::docs::News),
    /// A file operation ended. A new file comes with its first text.
    FileDone {
        op: FileOp,
        result: Result<Option<String>, Refusal>,
    },
    /// The change of a setting in the config ended.
    ConfigSet {
        setting: Setting,
        failure: Option<String>,
    },
    /// The languages of a checkout, or an event of a language server (ADR 0037).
    Lsp(crate::core::lsp::News),
}

impl Msg {
    /// The message of the root for the docs group: the news of one of its children, or of the
    /// group itself (COMP-5). The root names only its child, the group (COMP-2).
    pub fn docs(news: impl Into<crate::core::docs::News>) -> Self {
        Msg::Docs(news.into())
    }
}

#[path = "msg_kind.rs"]
mod kind;

#[cfg(test)]
#[path = "msg_tests.rs"]
mod tests;
