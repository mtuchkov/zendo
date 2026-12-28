//! The shared types of the core: what each component may name. They name no component and
//! nothing of the root (COMP-2).
use crate::core::shared::agent::{Attachment, Pick, Question, ToolInfo, ToolState};
use chrono::Local;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// The agent sessions of the chat: F6 to F10.
pub const SESSIONS: usize = 5;

/// The mark at the start of the label of a chip from the transcript.
pub const CHAT_MARK: char = '↩';

/// The start of the key of the throwaway session of a job of the agent: a recap, a review, a title
/// and front matter, a name, a title of a float. Its events never reach the chat.
pub const RECAP_PREFIX: &str = "(recap) ";

/// The start of the key of a throwaway session that names a pasted image (CLAUDE-38).
pub const IMAGE_PREFIX: &str = "(image) ";

/// The rows of the view above the cursor after a jump to a row: the reader of a note and the view of
/// a large document put the line of a jump so.
pub const JUMP_LEAD: usize = 3;

/// The default question of `delta.ask`, which the chat input shows selected (WORK-8).
pub const DELTA_QUESTION: &str = "What do these changes break or leave open?";

pub mod backup;
pub mod backup_io;
pub mod base_git;
pub mod base_hash;
pub mod base_window;
pub use base_hash::BaseHash;
pub mod agent;
pub mod agent_env;
pub mod attention_view;
pub mod board;
pub mod chip_text;
pub mod codex_home;
pub mod delta_base;
pub mod disk;
pub mod doc_facts;
pub mod edit_mode;
pub mod editor_io;
pub mod field_msg;
pub mod history;
pub mod ink;
pub mod input_out;
pub mod input_view;
pub mod items;
pub mod large_doc;
pub mod large_draft;
pub mod large_draw;
pub mod large_read;
pub mod library_io;
pub mod link_ask;
pub mod link_io;
pub mod note;
pub mod note_title;
pub mod notes_repo;
pub mod own_text;
pub mod paint;
pub mod saved_tabs;
pub mod session;
pub mod setting;
pub mod settings;
pub mod state;
pub mod structure;
pub mod tab_row;
pub mod tabs_io;
pub mod task;
pub use task::Task;
pub mod telemetry;
pub mod theme;
pub mod tree;
pub mod tree_io;
pub mod tree_view;
pub use items::Items;
pub mod latest;
pub use latest::{Latest, Ticket};
pub mod renamed;
pub use renamed::renamed;
pub mod changed;
pub use changed::Changed;
pub mod file_op;
pub mod file_prompt;
pub mod find_grep;
pub mod find_io;
pub mod find_mode;
pub mod find_row;
pub mod find_rules;
pub mod gutter;
pub mod lsp;
pub mod nav;
pub use file_op::{FileOp, FileRequest, Refusal};
pub mod other;
pub mod shown;
pub use other::Other;
pub mod place;
pub mod procs;
pub mod profile;
pub mod question;
pub mod rank;
pub mod read_place;
pub mod read_rows;
pub mod row_map;
pub mod row_span;
pub mod row_texts;
pub use place::{Place, StepOutput};
pub mod recap_input;
pub use recap_input::RecapInput;
pub mod title_job;
pub use title_job::TitleJob;
pub mod watches;
pub mod work_io;
pub mod wrap;
pub mod writes_io;
pub use wrap::{Visible, Wrap};

/// A step of the undo history of the document that waits for its writes: the root takes it,
/// and the writes hold it until no write of the path waits (UNDO-12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterWrite {
    Undo,
    Redo,
}

/// The pane that has the keys.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Focus {
    Tree,
    #[default]
    Note,
    Delta,
    Claude,
}

/// The time of a message, as the runtime read it: on the clock that only goes forward, and on the
/// calendar of the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct At {
    pub instant: Instant,
    pub local: chrono::DateTime<Local>,
}

impl At {
    /// The time from `earlier` to this time; zero if `earlier` is later.
    pub fn since(&self, earlier: Instant) -> Duration {
        self.instant.saturating_duration_since(earlier)
    }

    pub fn today(&self) -> chrono::NaiveDate {
        self.local.date_naive()
    }
}

#[derive(Clone, Debug, Default)]
pub struct ToolUse {
    pub id: String,
    pub title: String,
    pub kind: String,
    /// Where the call is in its life (ACT-1, ACT-8).
    pub state: ToolState,
    /// Its file, error, input, output and exit code; the file from the root of the repository
    /// when it is inside it (ACT-6, ACT-8, INTER-2).
    pub info: ToolInfo,
    /// The user opened the step: its input and output show under its line (INTER-2).
    pub open: bool,
    /// When zendo got the call: a command that starts after it belongs to it (BG-1).
    pub started: Option<Instant>,
}

#[derive(Clone, Debug)]
pub enum Item {
    User(String),
    Agent(String),
    Tools {
        uses: Vec<ToolUse>,
        started: Instant,
        took: Option<Duration>,
    },
    Blocked(String),
    Info(String),
    Error(String),
    /// A question of the agent with choices (ACT-4).
    Question(Box<Ask>),
}

/// A question as it goes to the agent: the text with its context, and the files.
#[derive(Clone, Debug)]
pub struct Outgoing {
    /// What the user asked, as the thread shows it.
    pub question: String,
    pub text: String,
    pub attach: Vec<Attachment>,
    /// The notes that the question reads, attached or named in its text (COMMAND-7, S72-9).
    pub reads: Vec<PathBuf>,
    /// The file that went with it, for CLAUDE-26.
    pub sent: Option<String>,
    /// A slash command: no context.
    pub command: bool,
    /// The number of the question among the questions of this zendo process (`Threads::number`):
    /// what the user waits for, until its answer ends (RESP-1). 0: the transcript gives it one.
    pub n: usize,
    /// `/new`: a new thread first; an empty `text` sends nothing (HISTORY-8, HISTORY-9). `question`
    /// keeps `/new`, for the queue and for the way back into the chat input (CLAUDE-34).
    pub fresh: bool,
    /// The start instructions of the repository as they were when the question went, for a session
    /// that it starts (CLAUDE-9).
    pub instructions: Option<String>,
}

/// A chip in the chat input: a selection that goes as context, or a file or an image that goes
/// with the prompt.
#[derive(Clone, Debug)]
pub struct Chip {
    pub label: String,
    pub context: Option<String>,
    pub attach: Option<Attachment>,
}

/// A question of the agent in a thread, and what the user picked so far.
#[derive(Clone, Debug, Default)]
pub struct Ask {
    pub request: u64,
    pub questions: Vec<Question>,
    pub picks: Vec<Pick>,
    /// The question that the user answers now.
    pub at: usize,
    /// The choice under the cursor.
    pub cursor: usize,
    /// The answer went to the agent, or the user cancelled the question.
    pub done: bool,
    /// A question of the turn of its thread: the end of the turn closes it (ACT-4).
    pub in_turn: bool,
}

impl Ask {
    pub fn new(request: u64, questions: Vec<Question>) -> Self {
        let picks = vec![Pick::default(); questions.len()];
        Ask {
            request,
            questions,
            picks,
            ..Default::default()
        }
    }

    /// A question that the agent asks in the turn of its thread: the end of the turn closes it,
    /// as no answer can reach the agent then (ACT-4).
    pub fn in_turn(request: u64, questions: Vec<Question>) -> Self {
        Ask {
            in_turn: true,
            ..Ask::new(request, questions)
        }
    }

    /// The question that waits for the user.
    pub fn current(&self) -> Option<&Question> {
        self.questions.get(self.at).filter(|_| !self.done)
    }
}

/// The programs of the terminals of a run, when they are not the ones of the system: a test gives
/// its own.
#[derive(Clone, Debug, Default)]
pub struct Programs {
    /// The program of the Claude Code sessions; none: the one of the agent profile.
    pub handoff: Option<session::Command>,
    /// The shell of the terminals; none: `$SHELL`.
    pub shell: Option<String>,
    /// The home folder of the shells; none: the one of the user.
    pub home: Option<PathBuf>,
}

/// A line that did not go into the log of the agent (TRUST-10): the log file and the error. Each
/// owner of a line of the log says it with the same words (COMMAND-8, FAIL-1, FAIL-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogFailure {
    pub file: PathBuf,
    pub error: String,
}

impl LogFailure {
    /// The words of the failure for the status bar: the dependency that it names (FAIL-6).
    pub fn words(&self) -> String {
        format!(
            "zendo cannot write its log {}: {}",
            self.file.display(),
            self.error
        )
    }
}
