//! The review on request as a component (COMP-1, COMP-4): `ctrl-r` twice asks Claude for the
//! lines of the open file that a reader finds confusing, and a short summary. The summary shows at
//! the top of the file, and the lines show marked, until the user opens another file. The parent
//! saves the file, starts the agent and sends the prompt (COMP-7).
use crate::core::shared::At;
use chrono::Local;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// The review of a file: a summary, and the confusing lines (from 0) with why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    pub rel: String,
    pub summary: String,
    pub lines: Vec<(usize, String)>,
    pub at: chrono::DateTime<Local>,
}

/// The second `ctrl-r` must come within this time of the first.
pub const REVIEW_CHORD: Duration = Duration::from_millis(1500);
/// Claude marks at most this many lines.
pub const REVIEW_LINES: usize = 12;

/// Reviews on their way, and the time of the first `ctrl-r`.
#[derive(Clone, Debug, Default)]
pub struct Reviews {
    queue: VecDeque<String>,
    armed: Option<Instant>,
    /// The review of the open file.
    shown: Option<Review>,
}

/// The review of a file, as the agent writes it: `SUMMARY: …`, then `LINE <n>: <why>`.
pub fn parse_review(s: &str) -> (String, Vec<(usize, String)>) {
    let mut summary = Vec::new();
    let mut lines = Vec::new();
    for l in s
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && *l != "END")
    {
        match l
            .strip_prefix("LINE ")
            .and_then(|rest| rest.split_once(':'))
        {
            Some((n, why)) => {
                let n: String = n.trim().chars().take_while(char::is_ascii_digit).collect();
                if let Ok(n) = n.parse::<usize>().map(|n| n.saturating_sub(1)) {
                    lines.push((n, why.trim().to_string()));
                }
            }
            None if lines.is_empty() => {
                summary.push(l.strip_prefix("SUMMARY:").unwrap_or(l).trim())
            }
            None => {}
        }
    }
    lines.truncate(REVIEW_LINES);
    (summary.join(" "), lines)
}

/// A message of the reviews.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The review key: the second press within the chord asks.
    Key,
    /// The user asked for a review of `rel`.
    Ask(String),
    /// The agent is free: the next review that waits starts.
    Next,
    /// The review turn of `rel` ended with the answer `buf`, or failed with `failed`.
    Done {
        rel: String,
        buf: String,
        failed: Option<String>,
    },
    /// The open file is `here`: the review of another file goes.
    Here(Option<String>),
}

/// What the reviews tell their parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// The second press: ask for the review of the open file now.
    Now,
    /// The first press: say that a second one asks.
    Hint,
    /// The review of `rel` waits for the agent: the parent starts it when the agent is free.
    Asked,
    /// Start the review of `rel` now.
    Start(String),
    /// A line for the status bar.
    Flash(String),
}

impl Reviews {
    pub fn queue(&self) -> &VecDeque<String> {
        &self.queue
    }

    pub fn armed(&self) -> Option<Instant> {
        self.armed
    }

    pub fn shown(&self) -> &Option<Review> {
        &self.shown
    }

    /// The message changes the reviews; `at`: the time of the message (MSG-3).
    pub fn update(&mut self, msg: Msg, at: At) -> Vec<Out> {
        match msg {
            Msg::Key
                if self
                    .armed
                    .take()
                    .is_some_and(|t| at.since(t) < REVIEW_CHORD) =>
            {
                return vec![Out::Now];
            }
            Msg::Key => {
                self.armed = Some(at.instant);
                return vec![Out::Hint];
            }
            Msg::Ask(rel) if !self.queue.contains(&rel) => {
                self.queue.push_back(rel);
                return vec![Out::Asked];
            }
            Msg::Ask(_) => {}
            Msg::Next => return self.queue.pop_front().map(Out::Start).into_iter().collect(),
            Msg::Done { rel, buf, failed } => {
                let (summary, lines) = parse_review(&buf);
                if summary.is_empty() && lines.is_empty() {
                    let why = failed
                        .as_deref()
                        .and_then(|e| e.lines().next())
                        .unwrap_or("no answer")
                        .to_string();
                    return vec![Out::Flash(format!("review failed: {why}"))];
                }
                let n = lines.len();
                self.shown = Some(Review {
                    rel,
                    summary,
                    lines,
                    at: at.local,
                });
                return vec![Out::Flash(format!(
                    "review ready: {n} confusing line{}",
                    if n == 1 { "" } else { "s" }
                ))];
            }
            Msg::Here(here) => {
                if self
                    .shown
                    .as_ref()
                    .is_some_and(|r| Some(r.rel.as_str()) != here.as_deref())
                {
                    self.shown = None;
                }
            }
        }
        Vec::new()
    }

    /// A review of the file waits for the agent.
    pub fn waits(&self, rel: &str) -> bool {
        self.queue.iter().any(|r| r == rel)
    }
}

pub const REVIEW_PROMPT: &str = "Find the lines of this file that a reader will find confusing: unclear, ambiguous, \
    contradictory, or hard to follow. Do not use tools and do not edit files.\n\
    Answer in this format only, with no other text:\n\
    SUMMARY: <at most 3 sentences: what the file says, and what in it is most confusing>\n\
    LINE <number>: <why the line is confusing, in at most 15 words>\n\
    Give at most 12 lines, the most confusing first. The numbers are the line numbers below.\n\n";

/// The prompt of the review of the file `rel` with the text `text`: the agent gets the file with
/// line numbers (WORK-13).
pub fn prompt(rel: &str, text: &str) -> String {
    let numbered: String = text
        .lines()
        .enumerate()
        .map(|(i, l)| format!("{:>4}| {l}\n", i + 1))
        .collect();
    format!("{REVIEW_PROMPT}File: {rel}\n--- the file, with line numbers ---\n{numbered}")
}

#[cfg(test)]
#[path = "reviews_tests.rs"]
mod tests;
