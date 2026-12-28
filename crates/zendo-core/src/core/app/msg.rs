//! The one input of the core (chapter 2 of the zendo book): each event from outside is a message,
//! a value that says what occurred, and each message goes into `update` (MSG-1, MSG-2, MSG-5).
//! The runtime brings the time with the message; the core reads no clock (MSG-3).
use super::{FileOp, KeyEvent, Own, PasteInto, PathBuf, Pointed, Refusal, Saved, Setting, Why};
use crate::core::app::leaving_group;
use crate::core::app::rekey::Active;
use crate::core::machine::{codex_trust, run_settings, syntax_ask, version, watch_limit};
use crate::core::media;
use crate::core::screen::{copies, look, pointer, rekey, status, tips};
use crate::core::{agent, codenav, docs};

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
    /// of zendo and a watch that did not start (COMMAND-2, FAIL-1); a test shows with it a
    /// message there (decision D3 of #188).
    Status(status::Msg),
    /// A message of the question of the limit of the watches, which the root passes on to the
    /// question (COMP-5): the source of the tree tells with it that the limit of the watches of
    /// the user stopped the watch of the folders of the tree (FILES-104).
    WatchLimit(watch_limit::Msg),
    /// A text that the core asked for; none when there is no such file or commit.
    WasRead {
        why: Why,
        text: Option<String>,
    },
    /// The saved state of zendo and the undo history.
    StateLoaded(Saved),
    /// A message of a child of the agent group, which the root passes on to the group (COMP-5):
    /// the runtime tells with it what the source of the message board saw, the answer of the
    /// journal, the answers about the checkouts of the forks, the answers to the chat inputs:
    /// the files of the `@` suggestions, the file of a chip, the files that a paste names, the
    /// news of the terminals: what is new in them, their screens, a program that did not start,
    /// and the news of the link: the light models, the check of the login, an answer of the light
    /// model, and the news of the jobs: the input of a recap (COMP-6); and the events of the agent
    /// process and a question that did not go to the agent, as the write of a note that it reads
    /// failed (COMMAND-7); a test opens with it the chat panel and shows the chat of an agent
    /// session (decision D3 of #188).
    Agent(agent::Msg),
    /// A message of the look group, which the root passes on to the group (COMP-5): the runtime
    /// tells with it the fonts that it found and the end of a set of a font (FONT-34, FONT-35).
    Look(look::Msg),
    /// A message of the sound group, which the root passes on to the group (COMP-5): the player
    /// of the runtime tells with it that the output of the music plays or died (LOFI-3); a test
    /// sends with it what the parts of the core tell the attention, the bell, a blink, a seen
    /// slot, the sound button.
    Sound(media::Msg),
    /// A message of the version, which the root passes on to the version (COMP-5): the runtime
    /// tells with it the answer of the check for a newer zendo, the newer commit or none.
    Version(version::Msg),
    /// A message of the tips, which the root passes on to the tips (COMP-5): the runtime tells
    /// with it whether the config file wants the tips (TIPS-7).
    Tips(tips::Msg),
    /// A message of the leaving group, which the root passes on to the group (COMP-5): the
    /// runtime tells with it that the loop leaves at an error of its draw, and that the writes of
    /// the exit ended, so that the steps of the quit run (WRITE-7, CORE-3); a test asks with it
    /// for a quit and for the end of the actions (decision D3 of #188). What the steps of the quit
    /// decided is the answer of the root to the group, which the runtime cannot build.
    Leaving(leaving_group::Msg),
    /// A message of the copies, which the root passes on to them (COMP-5): the runtime tells with
    /// it a copy that no tool of the clipboard of the system took (COMMAND-8).
    Copies(copies::Msg),
    /// A message of the change of a key, which the root passes on to it (COMP-5): the runtime
    /// tells with it the end of a write of the keys and the answer of the light model (REKEY-2,
    /// REKEY-7, REKEY-27).
    Rekey(rekey::Msg<Active>),
    /// A message of the question about the syntaxes (SYNTAX-1, SYNTAX-2), and the news of the
    /// plugin folder of the syntaxes and of their load (SYNTAX-5).
    Syntax(syntax_ask::Msg),
    /// A message of the questions of the machine: the trust of the hooks of zendo in the Codex
    /// config (CODEXCLI-6) and the font recipe (CMD-31).
    Codex(codex_trust::Msg),
    /// The clipboard of the system, for the paste key: an image as a file, or text; for the
    /// chat also the files that the text names (`chat_input::News::Dropped`).
    Clipboard {
        into: PasteInto,
        image: Option<PathBuf>,
        text: Option<String>,
        files: Option<Vec<PathBuf>>,
    },
    /// A message of the pointer, which the root passes on to the pointer (COMP-5): the short
    /// timer of a drag at the edge of the transcript, and the text of a mouse selection as the
    /// last frame showed it; a test moves with it the focus to a pane (decision D3 of #188).
    Mouse(pointer::Msg),
    /// What the runtime tells the docs group, which the root passes on to the group (COMP-5,
    /// COMP-6): room for the text of the next save (BUDGET-1), the answer of a scan, a read or a
    /// save of a large document (A6b draft), and the answer of a scan of the file tree and
    /// `project-structure.toml` (ADR 0009); a test sends with it a step with no key, the message
    /// of a child of the group in plain data, whose requests the children pass up (decision D3 of
    /// #188).
    Docs(docs::News),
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
    /// A message of the code group, which the root passes on to it (COMP-5): the languages of a
    /// checkout, or an event of a language server (ADR 0037).
    Code(codenav::Msg),
    /// A message of the settings of the run, which the root passes on to them (COMP-5): the
    /// runtime tells with it the end of a keep of the answer of the question at the quit, with the
    /// writes that failed (KEEP-9); the root gives them the width keys, the quit and the keys of
    /// the question.
    RunSettings(run_settings::Msg),
}

impl Msg {
    /// The message of the root for the docs group: the news of one of its children, or of the
    /// group itself (COMP-5). The root names only its child, the group (COMP-2).
    pub fn docs(news: impl Into<docs::News>) -> Self {
        Msg::Docs(news.into())
    }

    /// The message of the root for the agent group: the answer of one of its children, or a
    /// message of the group itself (COMP-5). The root names only its child, the group (COMP-2).
    pub fn agent(msg: impl Into<agent::Msg>) -> Self {
        Msg::Agent(msg.into())
    }

    /// The message of the root for the look group: the message of the theme picker or of its
    /// font list (COMP-5). The root names only its child, the group (COMP-2).
    pub fn look(msg: impl Into<look::Msg>) -> Self {
        Msg::Look(msg.into())
    }

    /// The message of the root for the leaving group: the message of the ending (COMP-5). The root
    /// names only its child, the group (COMP-2).
    pub fn leaving(msg: impl Into<leaving_group::Msg>) -> Self {
        Msg::Leaving(msg.into())
    }

    /// The message of the root for the sound group: the message of the attention or of the music
    /// (COMP-5). The root names only its child, the group (COMP-2).
    pub fn sound(msg: impl Into<media::Msg>) -> Self {
        Msg::Sound(msg.into())
    }

    /// The message of the root for the status bar: the words that the runtime says, such as what
    /// the exit gave up (FAIL-6, S76-5). The runtime names no child of the root for them.
    pub fn say(words: String) -> Self {
        Msg::Status(status::Msg::Say(words))
    }

    /// The message of the root for the settings of the run: the end of a keep, with the words of
    /// each write that failed (KEEP-9).
    pub fn kept(failed: Vec<String>) -> Self {
        Msg::RunSettings(run_settings::Msg::Kept(failed))
    }

    /// The message of the root for the code group: the news of the language servers (COMP-5).
    /// The root names only its child, the group (COMP-2).
    pub fn code(msg: impl Into<codenav::Msg>) -> Self {
        Msg::Code(msg.into())
    }
}

#[path = "msg_kind.rs"]
mod kind;

#[cfg(test)]
#[path = "msg_tests.rs"]
mod tests;
