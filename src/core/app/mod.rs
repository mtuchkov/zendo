//! Application state and key handling. Drawing is in `ui`.
pub(crate) mod after;
mod at_keys;
pub mod attention;
pub(crate) mod background;
pub mod board;
mod board_deliver;
mod questions;
pub mod steps;
pub(crate) mod branch;
pub mod chat;
pub(crate) mod cmd;
mod task;
mod commands;
mod msg;
pub mod step;
pub mod sub;
pub mod wake;
mod chat_keys;
mod chat_pane;
pub(crate) mod count;
pub(crate) mod cli;
pub(crate) mod terminal;
mod terminal_mouse;
pub mod cursor_map;
pub(crate) use crate::core::chat_input::composer;
pub(crate) mod chip_keys;
mod date_keys;
pub(crate) mod decor_ask;
pub(crate) mod delta_ask;
pub mod events;
pub(crate) use events::{agent_said, agent_step};
mod effect;
pub mod files;
pub(crate) mod files_apply;
pub(crate) mod files_open;
mod files_state;
mod field_keys;
pub(crate) mod find;
pub mod float;
mod fonts;
mod jobs;
mod link;
pub mod jumps;
pub(crate) mod link_open;
pub mod note_tabs;
pub mod fit;
pub mod hold;
mod held;
pub mod info;
pub mod input;
pub mod modes;
pub(crate) mod mouse;
pub(crate) mod music;
mod fresh;
pub mod new;
mod peek;
mod pointer;
mod read;
pub(crate) mod key_hints;
pub mod overlays;
use overlays::Overlay;
pub mod rekey;
mod base_pick;
pub mod tips;
pub mod watch_limit;
mod say;
pub mod side_info;
pub(crate) mod side_chat;
pub mod forks;
pub(crate) mod spec;
pub(crate) mod selection;
mod tab;
mod target;
mod tasks;
pub mod shown;
mod chat_view;
mod transcript_keys;
mod transcript_mouse;
pub mod tree;
mod undo;
mod upgrade;
mod work;
pub(crate) mod worktree;
mod write;
pub mod write_rows;
mod writes;
pub(crate) mod conflicts;
pub mod conflict;
mod docs_calls;
pub mod lsp;
pub mod code_nav;
pub use crate::core::chat_input::{ComposerMsg, ComposerOut};
pub use writes::writes_msg::{LogsMsg, Msg as WritesMsg, Out as WritesOut, logs_update};
pub use work::work_msg::{Msg as WorkMsg, Out as WorkOut};
pub use files_state::tree_msg::{Msg as TreeMsg, Out as TreeOut};
pub use files_state::files_msg::Msg as FilesMsg;
pub(crate) use files_state::{field as files_field, find_part as files_find, tree_msg as files_tree};
pub(crate) use writes::Writes;
pub use writes::BaseHash;
pub(crate) mod write_large;
pub mod version;
pub use at::{AT_ROWS, AtKey, AtPick};
pub use composer::{Composer, Question};
pub use composer::chips;
pub use composer::chip_view::{ChipMove, ChipView, context_lines};
pub(crate) use composer::{at, slash};
pub use crate::core::attention::Attention;
pub use crate::core::board_link::{BoardAsk, BoardLink, BoardNews, BoardWatch};
pub use background::{Background, Bg, ran};
pub use crate::core::shared::Ask;
pub use effect::Effect;
pub use commands::Commands;
pub use cmd::{Cmd, FileOp, FindCmd, Own, PasteInto, Refusal, Setting, Visible, Why, Wrap};
pub use task::Task;
pub use sub::Sub;
pub use target::{Pointed, Target, Under};
pub use crate::core::terms_io::{TermCmd, Terminals};
pub use crate::core::shared::{At, Programs};
pub use msg::{KeysNow, Msg};
pub use files_state::file_prompt::FilePrompt;
pub use files_state::{Files, Place, StepOutput};
pub use new::{Facts, Machine, Saved};
pub(crate) use new::NOTES as WAITS_FOR_NOTES;
pub use files_state::new::new_text;
pub use files_state::tree_keys::{FilterKey, Picked};
pub use find::{Find, FindItem, FindMode, FindMsg, FindOut, SymbolsAsk, SymbolsTab};
pub use crate::core::editor::Float;
pub use fonts::{FontTip, Msg as FontMsg};
pub use chat_pane::{ChatPane, Msg as ChatMsg, Out as ChatOut};
pub use jobs::*;
pub use crate::core::help::KeyHelp;
pub use crate::core::shared::{Latest, Ticket};
pub use link_open::{LinkAsk, NoLink};
pub use link::{AgentLink, Msg as LinkMsg, Out as LinkOut};
pub use crate::core::version::Update;
pub use crate::core::hold::{CONTINUE, HOLD_AGAIN, Hold};
pub use crate::core::editor::Say;
pub use say::SAY_HERE;
pub use spec::{SPEC_BUTTON, spec_question, spec_task};
pub use undo::external_question;
pub use slash::Slash;
pub use tab::{Msg as TabMsg, TAB_PAUSE, TabRun};
pub use crate::core::shared::{Chip, Item, Outgoing, ToolUse};
pub use crate::core::transcript::{ATTACH_EVERY, CHAT_KEY, NEW_KEY, SESSIONS, Thread, session_key};
pub use chat_view::frozen::{Refreeze, Rows};
pub use shown::{RowPlace, Shown};
pub use crate::core::transcript::Threads;
pub use chat_view::{ChatView, Msg as ViewMsg, Out as ViewOut};
pub use chat_view::transcript::{CHAT_MARK, Transcript};
pub use crate::core::editor::Mode;
pub use pointer::{Msg as PointerMsg, Pointer};
pub use crate::core::editor::{Draft, Pass, Pos, Reader, Writer};
pub use work::{Base, Diffed, Work};
pub use worktree::{RECAP_EVERY, TreeAct, WorktreeUi};

use crate::agent::{self, Attachment, Event};
use crate::docs::notes::{self, Note, Store};
use crate::setup::state::{self, State};
use crate::core::ui::theme::{self, THEMES, Theme};
use crate::core::work::RECAP_PREFIX;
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
    /// The error of the `notes` of the run: no note opens, saves or syncs (PROFILE-14, PROFILE-16).
    pub notes_off: Option<String>,
    /// The config file of the user that the app reads and writes: `~/.zendo/config.toml`, a file
    /// of its own in a test.
    pub user_config: PathBuf,
    /// The programs of the terminals: none takes the ones of the system and of the agent.
    pub programs: crate::core::shared::Programs,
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

/// `new::init` makes the one model of a run from its config (CORE-6): it has no `Default`.
pub struct App {
    /// The identity of this app among the apps of the process, from the runtime: the key of a
    /// result of the cache of the view that names a text by its version has it (VIEW-6).
    identity: u64,
    pub cfg: Config,
    pub machine: Facts,
    /// The size of the terminal, as its last message told (LAYOUT-4).
    pub screen: ratatui::layout::Size,
    /// A message told the size of the terminal: before it, `screen` is a size to start with,
    /// and `update` corrects no scroll for it.
    sized: bool,
    /// Events of the agent came since the last correction of the model for its screen (`fit`).
    unfit: bool,
    /// The open side panels in the order of their opening (SIDE-6).
    side: crate::core::side::SidePanels,
    /// The theme picker and the theme that shows (PANES-15).
    pub picker: crate::core::picker::ThemePicker,
    pub state: State,
    /// The check for a newer zendo, and the upgrade at the quit.
    pub update: Update,
    /// The help of the keys: its pane, the keymap file, the problems of the keymap.
    pub key_help: KeyHelp,

    pub focus: Focus,
    /// The docs group: the documents, the editors, the writes, the undo history, the delta (COMP-8).
    pub docs: crate::core::docs::Docs,
    /// The agent group: the link, the threads, the terminals, the chat inputs, the board (COMP-8).
    pub agent: crate::core::agent::Agent,
    /// The keymap of every pane, and what is wrong in `[keys]` of the config.
    pub keys: crate::keys::Keymap,
    /// The run of `tab`s (CLAUDE-36).
    pub tab_run: TabRun,
    /// The first key of a sequence of two keys, while it waits for the second (NAV-19).
    key_seq: Option<input::key_seq::Waiting>,
    /// The width of the text column from the config, when the repository sets none.
    width_default: u16,
    /// The message of the status bar, and the ones that wait for it (ENV-7).
    pub status: crate::core::status::Status,
    /// The messages that show in red: the strict settings with an error (PROFILE-19).
    pub red: std::collections::HashSet<String>,
    /// The time of each action of the user; off until the start turns it on (RESP-1).
    pub responsiveness: crate::responsiveness::Responsiveness,
    pub quit: bool,
    /// The bell and the blinking buttons when a turn ends, and the sound button (ATTN-1 to ATTN-11).
    pub attention: Attention,
    /// The background processes of the agent and of the Claude Code sessions (BG-1 to BG-10).
    pub bg: Background,
    /// The lofi music, its button, and the question at the first start (LOFI-8 to LOFI-15).
    pub music: crate::music::Music,
    /// The font list of the theme picker (FONT-34 to FONT-38).
    pub font_tip: FontTip,
    /// The question of the limit of the watches of the tree (FILES-104 to FILES-108).
    watch_limit: crate::core::watch_limit::WatchLimit,
    /// The key button and the key float: the change of a key in place (REKEY-1).
    pub rekey: rekey::Rekey,
    /// The name of the worktree changed view as a button, and the base window (FILES-91).
    base_pick: crate::core::base_pick::BasePick,
    /// The tip menu at start and the tip of the status bar (TIPS-1, TIPS-6).
    pub tips: tips::Tips,
    /// The open overlays in the order of opening; the top one is the active panel (OVERLAY-1).
    pub overlays: overlays::Overlays,
    /// What the find panel stands over: the focus and a session on the full screen (FIND-12).
    find_back: Option<(Focus, Option<usize>)>,
    /// The mouse: its selection, the pane edge in a drag, and the text that it copies.
    pub pointer: Pointer,
    /// The time of the message that `update` handles; the core reads no clock (MSG-3).
    pub now: At,
    /// What the start waits for: the first documents, the first look at the disk.
    start_waits: u8,
    /// The timed steps of the model.
    wakes: wake::Wakes,
    /// The input that waits for an answer of the runtime.
    held: held::Held,
    link_wait: link_open::LinkWait,
    /// The read of the file of the latest click on a step, and its view (INTER-9, TICKET-1, S81-74, A5R-40).
    step_read: steps::StepWait,
    /// The files of zendo whose last write failed, and the user saw it (FAIL-1).
    write_failed: Vec<Own>,
    /// The language servers of the checkouts (ADR 0037).
    lsp: crate::core::lsp::Lsp,
    /// Code navigation: its request, its hover and its occurrences (NAV-7, NAV-11, NAV-28).
    nav: code_nav::Nav,
}

pub const ALL_KEY: &str = "(all notes)";

/// The word limit of a document when project-structure.toml does not set one.
pub const DEFAULT_WORDS: usize = 1000;
pub const SPLIT_PROMPT: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/split-document.md"));

pub use crate::core::shared::DELTA_QUESTION;
