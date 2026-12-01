//! The title of a new note in the float as a component (COMP-1, COMP-4;
//! docs/zendo/float-title.md): the name model writes it when the body has three lines of text, and
//! again when the float closes if the text changed since (FLOAT-18 to FLOAT-23). A title of the
//! user stays (FLOAT-21). The component keeps the closed floats and their questions; the parent
//! asks the agent or its API and writes the title into the float or the file (COMP-7).
use chrono::{DateTime, Local};
use std::collections::VecDeque;
use std::path::PathBuf;

/// The lines with text, or the chars of text, that a body needs for a title (FLOAT-18).
const TITLE_LINES: usize = 3;
const TITLE_CHARS: usize = 200;
/// The closed floats that the component remembers, for titles that come late.
const CLOSED: usize = 8;

/// What the float knows of the title of its note.
#[derive(Clone, Debug, Default)]
pub struct Titling {
    /// The name model got the question while the float is open (FLOAT-23).
    pub asked: bool,
    /// The title of the agent, and the body of the note when the title went in.
    pub agent: Option<(String, String)>,
}

/// A question for the title of the note of the float that opened at `opened`. `old`: the title of
/// the agent that the answer replaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleJob {
    pub opened: DateTime<Local>,
    pub old: Option<String>,
}

/// A closed float: the time it opened, and the file of its note.
#[derive(Clone, Debug)]
struct Closed {
    opened: DateTime<Local>,
    path: PathBuf,
    /// The note went to spec: the task names this file, so a title does not rename it (SPEC-7).
    keeps_name: bool,
}

/// The closed floats, and the questions for their titles that wait (FLOAT-19).
#[derive(Clone, Debug, Default)]
pub struct Titles {
    waiting: VecDeque<TitleJob>,
    closed: VecDeque<Closed>,
}

/// A message of the titles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The float that opened at `opened` closed with its note in `path` and the text `text`;
    /// `agent` is its title of the agent. `quiet`: no question goes (offline, or one runs).
    Closed { opened: DateTime<Local>, path: PathBuf, text: String, agent: Option<(String, String)>, quiet: bool },
    /// The note in `path` went to spec: it keeps the name of its file (SPEC-7).
    KeepName(PathBuf),
    /// The file `old` is `new` now: the note of a closed float follows it.
    Moved { old: PathBuf, new: PathBuf },
    /// The agent can take the next question that waits.
    Next,
    /// The answer for `job`: the title in it, or the error of the turn. `in_float`: the float of
    /// the job is still open.
    Answer { job: TitleJob, title: Option<String>, failed: Option<String>, in_float: bool },
}

/// What the titles tell their parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// A question waits: the agent has to run.
    Waits,
    /// Ask for the title of the note in `path`.
    Ask { job: TitleJob, path: PathBuf },
    /// The next question went: its float is gone.
    Gone,
    /// Put `title` into the open float, in place of `old`.
    IntoFloat { title: String, old: Option<String> },
    /// Put `title` into the file of a closed float, in place of `old`; `rename` by the title.
    IntoFile { path: PathBuf, title: String, old: Option<String>, rename: bool },
    /// A line for the status bar.
    Flash(String),
}

impl Titles {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Closed { opened, path, text, agent, quiet } => self.closed(opened, path, &text, agent, quiet),
            Msg::KeepName(path) => self.closed.iter_mut().filter(|c| c.path == path).for_each(|c| c.keeps_name = true),
            Msg::Moved { old, new } => self.closed.iter_mut().filter(|c| c.path == old).for_each(|c| c.path.clone_from(&new)),
            Msg::Next => return self.waiting.pop_front().map(|job| self.ask(job)).into_iter().collect(),
            Msg::Answer { job, title, failed, in_float } => return self.answer(job, title, failed, in_float).into_iter().collect(),
        }
        vec![]
    }

    /// A question for a closed float waits (FLOAT-19).
    pub fn waits(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// The file of the note of the closed float that opened at `opened`.
    pub fn closed_note(&self, opened: DateTime<Local>) -> Option<&PathBuf> {
        self.closed.iter().find(|c| c.opened == opened).map(|c| &c.path)
    }

    /// A title does not rename the note of the closed float that opened at `opened` (SPEC-7).
    pub fn keeps_name(&self, opened: DateTime<Local>) -> bool {
        self.closed.iter().any(|c| c.opened == opened && c.keeps_name)
    }

    /// A question goes when the note has no title, or has the title of the agent and new text
    /// (FLOAT-19, FLOAT-21).
    fn closed(&mut self, opened: DateTime<Local>, path: PathBuf, text: &str, agent: Option<(String, String)>, quiet: bool) {
        let old = match (title_of(text), agent) {
            (None, _) => None,
            (Some(t), Some((a, body))) if t == a && body_of(text) != body => Some(a),
            _ => return,
        };
        self.closed.retain(|c| c.opened != opened);
        self.closed.push_back(Closed { opened, path, keeps_name: false });
        while self.closed.len() > CLOSED {
            self.closed.pop_front();
        }
        if !quiet {
            self.waiting.push_back(TitleJob { opened, old });
        }
    }

    fn ask(&self, job: TitleJob) -> Out {
        match self.closed_note(job.opened) {
            Some(path) => Out::Ask { path: path.clone(), job },
            None => Out::Gone,
        }
    }

    fn answer(&self, job: TitleJob, title: Option<String>, failed: Option<String>, in_float: bool) -> Option<Out> {
        let Some(title) = title else {
            return failed.map(|e| Out::Flash(format!("no title from the agent: {}", e.lines().next().unwrap_or(""))));
        };
        if in_float {
            return Some(Out::IntoFloat { title, old: job.old });
        }
        let path = self.closed_note(job.opened)?.clone();
        // A note that went to spec gets a title only where it has none (SPEC-7).
        let rename = !self.keeps_name(job.opened);
        Some(Out::IntoFile { path, title, old: job.old.filter(|_| rename), rename })
    }
}

/// The title line of a note and its index: the first line with text, when it is `# …` or an
/// empty title, `#` (FLOAT-17).
fn title_line(text: &str) -> Option<(usize, &str)> {
    text.split('\n').enumerate().find(|(_, l)| !l.trim().is_empty()).filter(|(_, l)| l.trim() == "#" || l.starts_with("# "))
}

/// The title of a note: the text of its title line, when it has some.
pub fn title_of(text: &str) -> Option<&str> {
    title_line(text).map(|(_, l)| l.trim().trim_start_matches('#').trim()).filter(|t| !t.is_empty())
}

/// The body of a note: the text after the title line, without the blank lines around it.
pub fn body_of(text: &str) -> &str {
    let body = match title_line(text) {
        Some((i, _)) => text.splitn(i + 2, '\n').nth(i + 1).unwrap_or(""),
        None => text,
    };
    body.trim()
}

/// The body has enough text for a title: three lines with text, or 200 chars (FLOAT-18).
pub fn ripe(text: &str) -> bool {
    let lines: Vec<&str> = body_of(text).lines().filter(|l| !l.trim().is_empty()).collect();
    lines.len() >= TITLE_LINES || lines.iter().map(|l| l.chars().count()).sum::<usize>() >= TITLE_CHARS
}

/// The text with the title of the agent: in the empty title line, as the first line when the
/// text has no title line, or in place of `old` while the title is still `old`. None: the title
/// stays (FLOAT-18, FLOAT-21).
pub fn with_title(text: &str, title: &str, old: Option<&str>) -> Option<String> {
    let title = title.trim();
    let at = match (title_line(text), title_of(text)) {
        (None, _) => return Some(format!("# {title}\n\n{text}")),
        (Some((i, _)), None) => i,
        (Some((i, _)), Some(t)) if Some(t) == old && t != title => i,
        _ => return None,
    };
    let line = format!("# {title}");
    let lines: Vec<&str> = text.split('\n').enumerate().map(|(k, l)| if k == at { line.as_str() } else { l }).collect();
    Some(lines.join("\n"))
}

#[cfg(test)]
#[path = "titles_tests.rs"]
mod tests;
