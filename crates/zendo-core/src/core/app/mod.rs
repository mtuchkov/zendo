//! Application state and key handling. Drawing is in `ui`.
pub(in crate::core) mod after;
mod app_config;
mod at_keys;
pub mod attention;
pub(in crate::core) mod background;
pub mod board;
mod board_deliver;
pub(in crate::core) mod branch;
pub mod chat;
mod chat_keys;
pub(in crate::core) mod cli;
pub(in crate::core) mod cmd;
mod commands;
pub(in crate::core) mod count;
pub mod cursor_map;
mod msg;
mod questions;
pub mod step;
pub mod steps;
pub mod sub;
mod task;
pub(in crate::core) mod terminal;
mod terminal_mouse;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod wake;
use crate::core::agent::Agent;
pub(in crate::core) use crate::core::agent::chat_input::composer;
use crate::core::app::leaving_group::Leaving;
use crate::core::codenav::CodeNav;
use crate::core::docs;
use crate::core::docs::base_pick::BasePick;
use crate::core::docs::link_open::LinkOpen;
use crate::core::machine::syntax_ask::SyntaxAsk;
use crate::core::machine::watch_limit::WatchLimit;
use crate::core::media::Sound;
use crate::core::screen::look::Look;
use crate::core::screen::rekey::Rekey;
use crate::core::screen::side::SidePanels;
use crate::core::screen::{copies, key_seq, status};
use crate::keys;
use crate::responsiveness::Responsiveness;
use std::collections::HashSet;
pub(in crate::core) mod chip_keys;
mod date_keys;
pub(in crate::core) mod decor_ask;
pub mod ending;
pub mod events;
pub(in crate::core) use events::agent_said;
mod field_keys;
pub mod files;
pub(in crate::core) mod files_apply;
pub(in crate::core) mod files_open;
pub(in crate::core) mod find;
pub mod fit;
pub mod float;
mod fresh;
pub mod handoff;
mod held;
pub mod hold;
pub mod info;
pub mod input;
pub mod jumps;
pub(in crate::core) mod leaving;
pub mod leaving_group;
pub(in crate::core) mod library;
pub(in crate::core) mod library_said;
pub(in crate::core) mod link_open;
pub mod modes;
pub(in crate::core) mod mouse;
pub mod new;
pub mod note_tabs;
pub mod overlays;
pub(in crate::core) mod pointer;
pub mod query;
mod read;
pub(in crate::core) mod sound;
use overlays::Overlay;
mod base_pick;
mod chat_view;
pub mod code_nav;
pub(in crate::core) mod codenav;
pub mod conflict;
pub mod delta;
mod docs_calls;
pub mod forks;
pub mod lsp;
pub mod rekey;
mod say;
pub(in crate::core) mod selection;
pub mod shown;
pub(in crate::core) mod side_chat;
pub mod side_info;
pub(in crate::core) mod spec;
pub mod syntax_question;
mod tab;
mod target;
mod tasks;
pub mod tips;
mod transcript_keys;
mod transcript_mouse;
pub mod tree;
mod undo;
mod upgrade;
pub mod watch_limit;
pub mod work;
pub(in crate::core) mod worktree;
mod write;
pub mod write_rows;
pub use crate::core::agent::chat_input::{ComposerMsg, Msg as ChatMsg};
pub use crate::core::shared::BaseHash;
pub mod version;
pub(in crate::core) mod write_large;
pub use crate::core::agent::hold::{CONTINUE, HOLD_AGAIN, Hold};
pub use crate::core::agent::transcript::Threads;
pub use crate::core::agent::transcript::{ATTACH_EVERY, SESSIONS, Thread};
pub use crate::core::docs::SAY_HERE;
pub use crate::core::docs::editor::Float;
pub use crate::core::docs::editor::Mode;
pub use crate::core::docs::editor::Say;
pub use crate::core::docs::editor::{Draft, Pass, Pos, Reader, Writer};
pub use crate::core::machine::version::Update;
pub use crate::core::screen::help::KeyHelp;
pub use crate::core::screen::pointer::{
    Context as PointerContext, Msg as PointerMsg, Out as PointerOut, Pointer,
};
pub use crate::core::shared::Ask;
pub use crate::core::shared::Focus;
pub use crate::core::shared::agent::{CHAT_KEY, NEW_KEY, session_key};
pub use crate::core::shared::question::Question;
pub use crate::core::shared::{At, Programs};
pub use crate::core::shared::{Chip, Item, Outgoing, ToolUse};
pub use crate::core::shared::{FileOp, Place, Refusal, StepOutput, Visible, Wrap};
pub use crate::core::shared::{Latest, Ticket};
pub use app_config::Config;
pub use at::{AT_ROWS, AtKey};
pub use chat_view::frozen::{Refreeze, Rows};
pub use chat_view::transcript::{CHAT_MARK, Transcript};
pub use chat_view::{ChatView, Msg as ViewMsg, Out as ViewOut};
pub use cmd::{Cmd, Own, PasteInto, SafeCmd, Setting, Why};
pub use commands::Commands;
pub(in crate::core) use composer::at;
pub use composer::chip_view::ChipMove;
pub use composer::chips;
pub use msg::Msg;
pub(in crate::core) use new::NOTES as WAITS_FOR_NOTES;
pub use new::{Facts, Machine, Saved};
pub use shown::{RowPlace, Shown};
pub use spec::{SPEC_BUTTON, spec_question, spec_task};
pub use sub::Sub;
pub use tab::{Msg as TabMsg, TAB_PAUSE, TabRun};
pub use target::{Pointed, Target, Under};
pub use task::Task;
pub use undo::external_question;

use crate::core::shared::RECAP_PREFIX;
use crate::core::shared::agent::{self, Attachment, Event};
use crate::core::shared::state::State;
use crate::core::shared::theme::{self, THEMES, Theme};
use crate::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEventKind};
use crate::text::select::{Region, Selection};
use ratatui::layout::{Rect, Size};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// `new::init` makes the one model of a run from its config (CORE-6): it has no `Default`.
pub struct App {
    /// The identity of this app among the apps of the process, from the runtime: the key of a
    /// result of the cache of the view that names a text by its version has it (VIEW-6).
    identity: u64,
    cfg: Config,
    machine: Facts,
    /// The size of the terminal, as its last message told (LAYOUT-4).
    screen: Size,
    /// A message told the size of the terminal: before it, `screen` is a size to start with,
    /// and `update` corrects no scroll for it.
    sized: bool,
    /// Events of the agent came since the last correction of the model for its screen (`fit`).
    unfit: bool,
    /// The open side panels in the order of their opening (SIDE-6).
    side: SidePanels,
    /// The look group: the theme picker and the theme that shows (PANES-15), and the font list
    /// of the theme picker (FONT-34 to FONT-38).
    look: Look,
    state: State,
    /// The check for a newer zendo, and the upgrade at the quit.
    update: Update,
    /// The help of the keys: its pane, the keymap file, the problems of the keymap.
    key_help: KeyHelp,

    focus: Focus,
    /// The docs group: the documents, the editors, the writes, the undo history, the delta (COMP-8).
    docs: docs::Docs,
    /// The agent group: the link, the threads, the terminals, the chat inputs, the board (COMP-8).
    pub agent: Agent,
    /// The keymap of every pane, and what is wrong in `[keys]` of the config.
    pub keys: keys::Keymap,
    /// The run of `tab`s (CLAUDE-36).
    tab_run: TabRun,
    /// The first key of a sequence of two keys, while it waits for the second (NAV-19).
    key_seq: key_seq::KeySeq,
    /// The width of the text column from the config, when the repository sets none.
    width_default: u16,
    /// The message of the status bar, and the ones that wait for it (ENV-7).
    status: status::Status,
    /// The messages that show in red: the strict settings with an error (PROFILE-19).
    red: HashSet<String>,
    /// The time of each action of the user; off until the start turns it on (RESP-1).
    responsiveness: Responsiveness,
    quit: bool,
    /// The quit asked the terminals what runs, and has not decided: a step that calls the quit off
    /// tells them (TERM-18, TICKET-1).
    quit_asked: bool,
    /// The leaving group: what the steps of the quit decided (WRITE-7), the background
    /// processes of the agent and of the Claude Code sessions (BG-1 to BG-13), and the log of the
    /// agent, whose lines the start writes (TRUST-10, COMMAND-8).
    leaving: Leaving,
    /// What the screen showed at the last look that the sound group got: none, when the group asked
    /// to look again (ATTN-4, ATTN-11).
    looked: Option<attention::Looked>,
    /// The sound group: the bell and the blinking buttons when a turn ends, the sound button
    /// (ATTN-1 to ATTN-13), and the lofi music with its button and the question at the first
    /// start (LOFI-8 to LOFI-15).
    sound: Sound,
    /// The copies to the clipboard of the system, and whether one went only to the terminal
    /// (PANES-13, COMMAND-8).
    copies: copies::Copies,
    /// The question of the limit of the watches of the tree (FILES-104 to FILES-108).
    watch_limit: WatchLimit,
    /// The question about the extensions that no syntax covers (SYNTAX-2).
    syntaxes: SyntaxAsk,
    /// The key button and the key float: the change of a key in place (REKEY-1).
    rekey: Rekey<rekey::Active>,
    /// The name of the worktree changed view as a button, and the base window (FILES-91).
    base_pick: BasePick,
    /// The tip menu at start and the tip of the status bar (TIPS-1, TIPS-6).
    tips: tips::Tips,
    /// The open overlays in the order of opening; the top one is the active panel (OVERLAY-1).
    overlays: overlays::Overlays,
    /// What the find panel stands over: the focus and a session on the full screen (FIND-12).
    find_back: Option<(Focus, Option<usize>)>,
    /// The mouse: its selection, the pane edge in a drag, and the text that it copies.
    pointer: Pointer,
    /// The time of the message that `update` handles; the core reads no clock (MSG-3).
    now: At,
    /// What the start waits for: the first documents, the first look at the disk.
    start_waits: u8,
    /// The timed steps of the model.
    wakes: wake::Wakes,
    /// The input that waits for an answer of the runtime.
    held: held::Held,
    /// The search of a link that waits for its answer (LINK-8, TICKET-1).
    link_open: LinkOpen,
    /// The read of the file of the latest click on a step, and its view (INTER-9, TICKET-1, S81-74, A5R-40).
    step_read: steps::StepWait,
    /// The files of zendo whose last write failed, and the user saw it (FAIL-1).
    write_failed: Vec<Own>,
    /// The code group: the language servers of the checkouts and code navigation, its request,
    /// its hover, its occurrences and its comments (ADR 0037, NAV-7, NAV-11, NAV-28).
    codenav: CodeNav,
    /// The actions that wait for an answer about the checkouts of the forks (TICKET-1).
    fork_waits: forks::pending::Waits,
}

pub const ALL_KEY: &str = "(all notes)";

/// The word limit of a document when project-structure.toml does not set one.
pub const DEFAULT_WORDS: usize = 1000;
pub const SPLIT_PROMPT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../resources/split-document.md"
));

pub use crate::core::shared::DELTA_QUESTION;
