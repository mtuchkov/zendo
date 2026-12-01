//! Application state and key handling. Drawing is in `ui`.

mod at_keys;
pub(crate) mod attention;
pub(crate) mod background;
mod board;
mod board_deliver;
mod questions;
mod steps;
mod branch;
mod chat;
mod cmd;
mod msg;
mod step;
mod sub;
mod wake;
mod chat_keys;
mod chat_pane;
mod count;
mod cli;
mod terminal;
mod terms;
mod terminal_mouse;
pub mod cursor_map;
mod composer;
mod date_keys;
mod events;
mod effect;
mod files;
mod files_apply;
mod files_state;
mod field_keys;
mod find;
mod float;
mod fonts;
mod jobs;
mod link;
mod fit;
mod hold;
mod held;
mod file_prompt;
pub(crate) mod info;
mod input;
mod modes;
mod mouse;
mod music;
mod fresh;
mod new;
mod pointer;
mod read;
mod reader;
mod key_hints;
mod latest;
pub mod overlays;
use overlays::Overlay;
pub mod rekey;
pub mod tips;
mod say;
mod spec;
mod selection;
mod tab;
mod target;
mod tasks;
pub(crate) mod text_edit;
mod thread;
mod frozen;
mod threads;
mod transcript;
mod transcript_keys;
mod transcript_mouse;
mod tree;
mod undo;
mod upgrade;
mod work;
mod worktree;
mod write;
pub mod write_rows;
mod writer;
mod writes;
pub mod version;

pub use at::{AT_ROWS, AtKey, AtPick};
pub use composer::{Composer, Question};
pub use composer::chips;
pub use composer::chip_view::{ChipView, context_lines};
pub(crate) use composer::{at, slash};
pub use crate::core::attention::Attention;
pub use crate::core::board_link::{BoardAsk, BoardLink, BoardNews, BoardWatch};
pub use background::{Background, Bg, ran};
pub use questions::Ask;
pub use effect::Effect;
pub use cmd::{Cmd, FileOp, FindCmd, Own, PasteInto, Refusal, Setting, TermCmd, Why};
pub use sub::Sub;
pub use target::{Pointed, Target, Under};
pub use terms::Terminals;
pub use msg::{At, KeysNow, Msg};
pub use file_prompt::FilePrompt;
pub use files_state::{Files, Place};
pub use new::Saved;
pub(crate) use new::NOTES as WAITS_FOR_NOTES;
pub use files_state::new::new_text;
pub use files_state::tree_keys::{FilterKey, Picked};
pub use find::{Find, FindItem, FindMode};
pub use float::Float;
pub use fonts::FontTip;
pub use chat_pane::ChatPane;
pub use jobs::*;
pub use crate::core::help::KeyHelp;
pub use latest::{Latest, Ticket};
pub use link::{AgentLink, Msg as LinkMsg, Out as LinkOut};
pub use crate::core::version::Update;
pub use crate::core::hold::{CONTINUE, HOLD_AGAIN, Hold};
pub use say::{SAY_HERE, Say};
pub use undo::EXTERNAL_QUESTION;
pub use spec::{SPEC_BUTTON, spec_question, spec_task};
pub use slash::Slash;
pub use tab::{TAB_PAUSE, TabRun};
pub use thread::*;
pub use frozen::{Refreeze, Rows};
pub use threads::Threads;
pub use transcript::{CHAT_MARK, Transcript};
pub use modes::Mode;
pub use pointer::Pointer;
pub use reader::Reader;
pub use work::Work;
pub use writer::{Draft, Writer};
pub use worktree::{RECAP_EVERY, TreeAct, WorktreeUi};

use crate::agent::{self, Attachment, Event};
use crate::text::editor::Editor;
use crate::docs::notes::{self, Note, Store};
use crate::setup::state::{self, State};
use crate::ui::theme::{self, THEMES, Theme};
use crate::agent::work::RECAP_PREFIX;
use chrono::Local;
use crate::text::select::{Region, Selection};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Focus {
    Tree,
    #[default]
    Note,
    Delta,
    Claude,
}

/// What the delta compares the note with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Base {
    /// The text at the end of your last visit that counted as work.
    #[default]
    LastVisit,
    GitHead,
}

/// What the runtime read from the machine at the start, and the core cannot read itself: the
/// core reads no environment variable and no file (CORE-1).
#[derive(Default)]
pub struct Machine {
    /// The version line of the help; empty: the version of the package.
    pub version: String,
    /// The date format of the locale of the system.
    pub dates: crate::text::editor::DateFormat,
}

#[derive(Default)]
pub struct Config {
    pub root: PathBuf,
    pub notes_dir: PathBuf,
    pub agent: String,
    /// The variables of the agents and their profile (ENV-1, PROFILE-1).
    pub agent_env: crate::setup::config::AgentEnv,
    /// Started with --offline: no Claude in this run.
    pub offline: bool,
    /// The private notes repo, when it is on and `--notes` did not override it.
    pub notes_repo: Option<crate::setup::config::NotesRepo>,
    /// The config file of the user that the app reads and writes: `~/.zendo/config.toml`, a file
    /// of its own in a test.
    pub user_config: PathBuf,
}

impl Config {
    /// The key of the threads in `.zendo/db.json`: the agent command, with the profile when there is
    /// one, so that each profile has threads of its own (PROFILE-4, PROFILE-6).
    pub fn threads_key(&self) -> String {
        match &self.agent_env.profile {
            Some(p) => format!("{} --profile {p}", self.agent),
            None => self.agent.clone(),
        }
    }
}

#[derive(smart_default::SmartDefault)]
pub struct App {
    pub cfg: Config,
    pub machine: Machine,
    /// The size of the terminal, as its last message told (LAYOUT-4).
    #[default(ratatui::layout::Size::new(80, 24))]
    pub screen: ratatui::layout::Size,
    /// A message told the size of the terminal: before it, `screen` is a size to start with,
    /// and `update` corrects no scroll for it.
    pub sized: bool,
    /// Events of the agent came since the last correction of the model for its screen (`fit`).
    unfit: bool,
    /// The documents and the open one, the file tree, the find panel, the questions about a file.
    pub files: Files,
    /// The open side panels in the order of their opening (SIDE-6).
    pub side: crate::core::side::SidePanels,
    /// The theme picker and the theme that shows (PANES-15).
    pub picker: crate::core::picker::ThemePicker,
    pub state: State,

    /// The check for a newer zendo, and the upgrade at the quit.
    pub update: Update,
    /// The help of the keys: its pane, the keymap file, the problems of the keymap.
    pub key_help: KeyHelp,
    /// The note pane and the float: the draft in the editor and its view (the read cursor, the
    /// selection, the scroll), the float, the mark of "say it here".
    pub writer: Writer,
    /// The loglets of the documents, in `.zendo/db.log.json` (UNDO-4).
    pub logs: crate::setup::logs::Logs,


    pub focus: Focus,
    /// The chat input of each agent session: what goes into its next question (ADR 0011).
    pub chat: ChatPane,
    /// The chat threads, the transcript cursor, the pinned thread, and the scroll of the chat pane.
    pub threads: Threads,
    /// The keymap of every pane, and what is wrong in `[keys]` of the config.
    pub keys: crate::keys::Keymap,

    /// The connection to the agent, and the questions for the names of sessions and images.
    pub link: AgentLink,
    /// The questions for the names of the agent sessions (NAMES-10).
    pub names: crate::core::names::Names,
    /// The closed floats and the questions for their titles (FLOAT-19).
    pub titles: crate::core::titles::Titles,
    /// The delta, the visit that counts, and the recaps and reviews of the agent.
    pub work: Work,
    /// The run of `tab`s (CLAUDE-36).
    pub tab_run: TabRun,
    /// The width of the text column from the config, when the repository sets none.
    pub width_default: u16,
    /// The message of the status bar, and the ones that wait for it (ENV-7).
    pub status: crate::core::status::Status,
    /// The time of each action of the user; off until the start turns it on (RESP-1).
    pub responsiveness: crate::responsiveness::Responsiveness,
    pub quit: bool,
    /// The Claude Code sessions of the agent sessions, in terminals that zendo owns.
    pub cli: Terminals,
    /// `ctrl-o` while the chat answers: the session view waits for the end of the turn (HANDOFF-1).
    pub hold: Option<Hold>,
    /// The bell and the blinking buttons when a turn ends, and the sound button (ATTN-1 to ATTN-11).
    pub attention: Attention,
    /// The background processes of the agent and of the Claude Code sessions (BG-1 to BG-10).
    pub bg: Background,
    /// The message board between the sessions (BOARD, ADR 0021); none without a folder.
    pub board: BoardLink,
    /// The lofi music, its button, and the question at the first start (LOFI-8 to LOFI-15).
    pub music: crate::music::Music,
    /// The font list of the theme picker (FONT-34 to FONT-38).
    pub font_tip: FontTip,

    /// The key button and the key float: the change of a key in place (REKEY-1).
    pub rekey: rekey::Rekey,
    /// The tip menu at start and the tip of the status bar (TIPS-1, TIPS-6).
    pub tips: tips::Tips,
    /// The open overlays in the order of opening; the top one is the active panel (OVERLAY-1).
    pub overlays: overlays::Overlays,
    /// The mouse: its selection, the pane edge in a drag, and the text that it copies.
    pub pointer: Pointer,
    /// The time of the message that `update` handles; the core reads no clock (MSG-3).
    pub now: At,
    /// What the start waits for: the first documents, the first look at the disk.
    pub(crate) start_waits: u8,
    /// The timed steps of the model.
    wakes: wake::Wakes,
    /// The input that waits for an answer of the runtime.
    held: held::Held,
    /// The commands of the message that `update` handles; `update` returns them (COMMAND-6).
    pub(crate) out: Vec<Cmd>,
    /// The writes of documents that the runtime has not confirmed (WRITE-13).
    pub(crate) writes: writes::Writes,
    /// The files of zendo whose last write failed, and the user saw it (FAIL-1).
    write_failed: Vec<Own>,
}

pub const ALL_KEY: &str = "(all notes)";

/// The word limit of a document when project-structure.toml does not set one.
pub const DEFAULT_WORDS: usize = 1000;
pub const SPLIT_PROMPT: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/split-document.md"));

pub const DELTA_QUESTION: &str = "What do these changes break or leave open?";
