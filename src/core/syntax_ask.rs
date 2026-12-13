//! The question at start about the extensions of the repository that no syntax covers
//! (SYNTAX-2), and the load of the syntaxes of the plugin folder (SYNTAX-5): a component with its
//! own messages and commands (COMP-1). The list waits until the user stops typing and no other
//! popup shows, so that a key meant for the chat or the note does not answer it (SYNTAX-13). It
//! asks the runtime with its own command, which the root wraps in `Cmd::Syntax` (COMP-5, COMP-6).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The pause of the input after which the question shows.
pub const QUIET: Duration = Duration::from_secs(1);

/// The instructions of zendo to find the syntaxes (SYNTAX-6 to SYNTAX-8).
const SYNTAX_PROMPT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/resources/syntax-prompt.md"
));

/// The extensions that the popup names at most: a longer list ends with the number of the others,
/// so that the popup fits the screen (SYNTAX-14).
const NAMED: usize = 6;

/// The messages of the question; the parent gives the time of the step beside each (MSG-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The start asks for the search in the repository `root`, without the extensions that the
    /// user `declined` (SYNTAX-1). `config` is the config of the user, and `key` the setting of a
    /// decline, which names the file that a change of `[highlight]` goes to (REPO-3). The start
    /// counts as the last input (SYNTAX-13).
    Start {
        root: PathBuf,
        config: PathBuf,
        declined: Vec<String>,
        key: &'static str,
    },
    /// The search found these extensions; it counts only while the start waits for it (TICKET-1).
    /// `file` is the settings file that a change of `[highlight]` goes to (REPO-3).
    Found { exts: Vec<String>, file: PathBuf },
    /// The user typed, pasted or clicked.
    Heard,
    /// A step ended; `free`: no other popup shows.
    Settle { free: bool },
    /// The answer: yes, no, or none for `esc` (SYNTAX-15).
    Answer(Option<bool>),
    /// A syntax came or changed in the plugin folder `dir` (SYNTAX-5). The source of the folder in
    /// the runtime tells it.
    Changed { dir: PathBuf },
    /// The load of the syntaxes ended: the next frame draws with them (SYNTAX-5).
    Loaded,
}

/// What the question asks the runtime.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Find the extensions of the text files of the repository `root` that no syntax covers and
    /// that are not `declined` (SYNTAX-1), and the file of the settings `config` that the setting
    /// `key`, `[highlight]`, goes to (REPO-3). The answer is `Msg::Found`.
    FindUncovered {
        root: PathBuf,
        declined: Vec<String>,
        key: &'static str,
        config: PathBuf,
    },
    /// Load the syntaxes again from the plugin folder `dir` (SYNTAX-5). The answer is
    /// `Msg::Loaded`.
    Load { dir: PathBuf },
}

/// What the question tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// What the runtime has to do.
    Do(Cmd),
    /// Open a new chat of the agent: the transcript shows `shown`, and the agent gets `text`, the
    /// instructions of zendo with the extensions (SYNTAX-3).
    AskAgent { shown: String, text: String },
    /// Add these extensions to `[highlight] declined` (SYNTAX-4).
    Decline(Vec<String>),
}

/// What the screen shows of the question (VIEW-1): the words of the popup while it shows; the
/// screen draws them with the answers and their keys (SYNTAX-2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    pub question: Option<String>,
}

#[derive(Debug, Default)]
pub struct SyntaxAsk {
    /// The start waits for the answer of the search.
    searching: bool,
    /// The list that waits for a pause.
    waiting: Option<Vec<String>>,
    /// The list that the popup shows.
    asking: Option<Vec<String>>,
    /// The time of the last key, paste or click.
    input_at: Option<Instant>,
    /// The settings file that a change of `[highlight]` goes to, from the search (REPO-3).
    file: PathBuf,
    /// The config of the user, from the start: the plugin folder is beside it (SYNTAX-3).
    config: PathBuf,
}

impl SyntaxAsk {
    /// The question takes a message at `at`, the time that the message of the root brought (MSG-3).
    pub fn update(&mut self, msg: Msg, at: Instant) -> Vec<Out> {
        match msg {
            Msg::Start {
                root,
                config,
                declined,
                key,
            } => {
                (self.searching, self.input_at) = (true, Some(at));
                self.config = config.clone();
                let find = Cmd::FindUncovered {
                    root,
                    declined,
                    key,
                    config,
                };
                return vec![Out::Do(find)];
            }
            // An empty list asks nothing (SYNTAX-2).
            Msg::Found { exts, file }
                if std::mem::take(&mut self.searching) && !exts.is_empty() =>
            {
                (self.waiting, self.file) = (Some(exts), file)
            }
            Msg::Found { .. } | Msg::Loaded => {}
            Msg::Heard => self.input_at = Some(at),
            Msg::Settle { free } => self.settle(at, free),
            Msg::Answer(yes) => return self.answer(yes),
            Msg::Changed { dir } => return vec![Out::Do(Cmd::Load { dir })],
        }
        Vec::new()
    }

    /// The list that waits shows now, if the input paused and no other popup shows.
    fn settle(&mut self, now: Instant, free: bool) {
        if free && self.input_at.is_none_or(|at| now >= at + QUIET) && self.waiting.is_some() {
            self.asking = self.waiting.take();
        }
    }

    /// The answer closes the popup: yes asks the agent, no declines the extensions, and `esc`
    /// tells nothing (SYNTAX-3, SYNTAX-4, SYNTAX-15).
    fn answer(&mut self, yes: Option<bool>) -> Vec<Out> {
        let Some(exts) = self.asking.take() else {
            return Vec::new();
        };
        match yes {
            Some(true) => vec![Out::AskAgent {
                shown: format!("Find syntax colors for {}", short(&exts)),
                text: instructions(&exts, &self.config, self.file()),
            }],
            Some(false) => vec![Out::Decline(exts)],
            None => Vec::new(),
        }
    }

    /// The time when the list that waits may show, while it waits for a pause that is not over and
    /// no other popup shows (`free`). Behind another popup the list needs no wake: the step that
    /// closes that popup shows it.
    pub fn due(&self, now: Instant, free: bool) -> Option<Instant> {
        self.waiting
            .as_ref()
            .and(self.input_at)
            .map(|at| at + QUIET)
            .filter(|at| free && *at > now)
    }

    /// The settings file that a change of `[highlight]` goes to; none before the search.
    fn file(&self) -> Option<&Path> {
        Some(self.file.as_path()).filter(|f| !f.as_os_str().is_empty())
    }

    /// The popup shows.
    pub fn asking(&self) -> bool {
        self.asking.is_some()
    }

    /// What the screen shows of the question (VIEW-1).
    pub fn view(&self) -> Shown {
        Shown {
            question: self.asking.as_deref().map(question),
        }
    }
}

/// The extensions as the instructions name them: "`.proto`, `.tf`".
fn named(exts: &[String]) -> String {
    exts.iter()
        .map(|e| format!("`.{e}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The extensions as the popup and the chat name them: at most `NAMED`, and the number of the
/// others.
fn short(exts: &[String]) -> String {
    let more = exts.len().saturating_sub(NAMED);
    let first = named(&exts[..exts.len().min(NAMED)]);
    if more == 0 {
        first
    } else {
        format!("{first} and {more} more")
    }
}

/// The text of the popup.
fn question(exts: &[String]) -> String {
    format!(
        "No syntax colors for {}. Ask the agent to find them?",
        short(exts)
    )
}

/// The instructions with the extensions, the plugin folder beside the config `config` of the user,
/// and the file `file` that a change of `[highlight]` goes to, as a change in zendo (SYNTAX-3,
/// REPO-3); the config while the search did not name it.
fn instructions(exts: &[String], config: &Path, file: Option<&Path>) -> String {
    let plugins = config
        .parent()
        .map_or_else(|| PathBuf::from("syntaxes"), |dir| dir.join("syntaxes"));
    let file = file.unwrap_or(config);
    SYNTAX_PROMPT
        .replace("{{EXTENSIONS}}", &named(exts))
        .replace("{{PLUGINS}}", &plugins.display().to_string())
        .replace("{{CONFIG}}", &file.display().to_string())
}

#[cfg(test)]
#[path = "syntax_ask_tests.rs"]
mod tests;
