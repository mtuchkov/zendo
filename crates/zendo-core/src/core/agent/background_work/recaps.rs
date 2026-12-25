//! The recaps as a component (COMP-1, COMP-4; docs/zendo/work.md): the agent writes a recap of a
//! file on request, and by itself while the user is idle, at most `AUTO_PER_HOUR` an hour
//! (WORK-10, WORK-12). The component keeps the files that wait, the times of the automatic recaps
//! and of the last input; the recaps read the input of a recap with their own command and hear
//! back in their `News` (COMP-6); the parent asks the agent and keeps the recap in the state
//! (COMP-7).
use crate::core::shared::RecapInput;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Claude writes recaps only after the user is idle this long.
pub const IDLE: Duration = Duration::from_secs(45);
/// At most this many automatic recaps per hour.
pub const AUTO_PER_HOUR: usize = 6;
/// The wait before the model asks again which file needs an automatic recap, after the answer
/// that none does. A change of a document that zendo sees ends the wait at once.
pub const AUTO_REST: Duration = Duration::from_secs(300);

/// The files that wait for a recap, and when an automatic one can start.
#[derive(Clone, Debug, Default)]
pub struct Recaps {
    /// The files whose recap the user asked for.
    queue: VecDeque<String>,
    /// The runtime reads the input of a recap: of this file, which the user asked for, or of
    /// the file that needs an automatic one.
    input: Option<Option<String>>,
    /// The time of the last answer that no file needs an automatic recap.
    rested: Option<Instant>,
    /// The times of the automatic recaps of the last hour.
    auto: Vec<Instant>,
    /// The time of the last key or click: recaps wait until the user is idle.
    last_input: Option<Instant>,
    /// The settings turn the automatic recaps off (WORK-18).
    auto_off: bool,
}

/// A message of the recaps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The user asked for a recap of `rel`.
    Ask { rel: String, offline: bool },
    /// A key or a click came.
    Input,
    /// The settings turn the automatic recaps off: a recap comes only on request (WORK-18).
    AutoOff,
    /// Something changed that can give a file a new text: the rest after "no file" ends.
    Stir,
    /// The agent is free and idle: the next recap can start.
    Next,
    /// The files for an automatic recap, the last one worked on first, each with the hash of the
    /// text that its recap is of.
    Auto(Vec<(String, Option<String>)>),
    /// The input of a recap came, or no file needs one. `free`: the agent still has time.
    Read { news: News, free: bool },
    /// The recap turn of `rel` ended with `answer`, or failed with `failed`. The recap is of the
    /// text `of_text` with the hash `of_hash`; `auto`: an automatic one.
    Done {
        rel: String,
        answer: String,
        failed: Option<String>,
        of_hash: String,
        of_text: String,
        auto: bool,
    },
}

/// What the recaps tell their parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// The recap of the file waits: the agent has to run, and the recap shows when it comes.
    Asked,
    /// Find the files for an automatic recap.
    Auto,
    /// A command of the recaps for the runtime, which the parents pass up (COMP-6).
    Do(Cmd),
    /// Ask the agent for the recap of `input`.
    Start { input: RecapInput, auto: bool },
    /// Keep `text` as the recap of `rel`, of the text `of_text` with the hash `of_hash`.
    Keep {
        rel: String,
        text: String,
        of_hash: String,
        of_text: String,
        auto: bool,
    },
    /// A line for the status bar.
    Flash(String),
}

/// A command of the recaps for the runtime (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Read what the recap of the first file of `candidates` that needs one takes: its text,
    /// and what git has of it. A candidate: the path from the root of the repository, and the
    /// hash of the text that its recap is of. `auto`: a recap that the user did not ask for.
    Input {
        candidates: Vec<(String, Option<String>)>,
        auto: bool,
    },
}

/// What the runtime tells the recaps, the answer to their command (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    /// The input of a recap; none: no file needs one, or its file is not there.
    Input {
        auto: bool,
        input: Option<Box<RecapInput>>,
    },
}

impl Recaps {
    /// The message changes the recaps; `now`: the time of the message (MSG-3); `job`: the file of
    /// the recap that the agent writes now, which the parent knows: an ask for it is on its way.
    pub fn update(&mut self, msg: Msg, now: Instant, job: Option<&str>) -> Vec<Out> {
        let out = match msg {
            Msg::Ask { rel, .. } if job == Some(rel.as_str()) || self.waits(&rel) => {
                Some(Out::Flash("the recap is on its way".into()))
            }
            Msg::Ask { offline: true, .. } => Some(Out::Flash(
                "offline: start zendo without --offline to use {agent}".into(),
            )),
            Msg::Ask { rel, .. } => {
                self.queue.push_back(rel);
                Some(Out::Asked)
            }
            Msg::Input => {
                self.last_input = Some(now);
                None
            }
            Msg::AutoOff => {
                self.auto_off = true;
                None
            }
            Msg::Stir => {
                self.rested = None;
                None
            }
            Msg::Next => self.next(now),
            Msg::Auto(candidates) if candidates.is_empty() => None,
            Msg::Auto(candidates) => {
                self.input = Some(None);
                Some(Out::Do(Cmd::Input {
                    candidates,
                    auto: true,
                }))
            }
            Msg::Read {
                news: News::Input { auto, input },
                free,
            } => self.read(auto, input.map(|input| *input), free, now),
            Msg::Done {
                rel,
                answer,
                failed,
                of_hash,
                of_text,
                auto,
            } => done(rel, &answer, failed, (of_hash, of_text, auto)),
        };
        out.into_iter().collect()
    }

    /// The runtime reads the input of a recap.
    pub fn reads(&self) -> bool {
        self.input.is_some()
    }

    /// A recap of the file waits, or its input is read.
    pub fn waits(&self, rel: &str) -> bool {
        let read = self
            .input
            .as_ref()
            .is_some_and(|asked| asked.as_deref() == Some(rel));
        read || self.queue.iter().any(|r| r == rel)
    }

    /// The automatic recaps are on (WORK-18, WORK-19).
    pub fn auto_on(&self) -> bool {
        !self.auto_off
    }

    /// The time at which an automatic recap can start: the user is idle long enough, the rest
    /// after "no file" is over, and the hour has room. None while they are off (WORK-18).
    pub fn auto_at(&self, now: Instant) -> Option<Instant> {
        let idle = self.last_input.map_or(now, |at| at + IDLE);
        let rest = self.rested.map_or(now, |at| at + AUTO_REST);
        let full = self.auto.len() >= AUTO_PER_HOUR;
        let room = self
            .auto
            .iter()
            .min()
            .filter(|_| full)
            .map_or(now, |first| *first + Duration::from_secs(3600));
        (!self.auto_off).then(|| idle.max(rest).max(room))
    }

    /// The recap that the user asked for first, else an automatic one when the user is idle long
    /// enough and the hour has room.
    fn next(&mut self, now: Instant) -> Option<Out> {
        if let Some(rel) = self.queue.pop_front() {
            self.input = Some(Some(rel.clone()));
            return Some(Out::Do(Cmd::Input {
                candidates: vec![(rel, None)],
                auto: false,
            }));
        }
        self.auto
            .retain(|t| now.saturating_duration_since(*t) < Duration::from_secs(3600));
        let rests = self
            .rested
            .is_some_and(|t| now.saturating_duration_since(t) < AUTO_REST);
        let idle = self
            .last_input
            .is_none_or(|at| now.saturating_duration_since(at) >= IDLE);
        (!self.auto_off && !rests && idle && self.auto.len() < AUTO_PER_HOUR).then_some(Out::Auto)
    }

    /// The recap starts, when the agent still has time for it. Else the one that the user asked
    /// for goes first; an automatic one comes again by itself.
    fn read(
        &mut self,
        auto: bool,
        input: Option<RecapInput>,
        free: bool,
        now: Instant,
    ) -> Option<Out> {
        let asked = self.input.take().flatten();
        let Some(input) = input else {
            if auto {
                self.rested = Some(now);
            }
            return None;
        };
        if !free {
            asked.into_iter().for_each(|rel| self.queue.push_front(rel));
            return None;
        }
        if auto {
            self.auto.push(now);
        }
        Some(Out::Start { input, auto })
    }
}

/// The recap in the answer, or the error of the turn when the answer is empty. `of`: the hash
/// and the text that the recap is of, and whether it is automatic.
fn done(
    rel: String,
    answer: &str,
    failed: Option<String>,
    of: (String, String, bool),
) -> Option<Out> {
    let text = answer.trim().to_string();
    if let Some(e) = failed.filter(|_| text.is_empty()) {
        return Some(Out::Flash(format!(
            "recap failed: {}",
            e.lines().next().unwrap_or("")
        )));
    }
    let (of_hash, of_text, auto) = of;
    (!text.is_empty()).then_some(Out::Keep {
        rel,
        text,
        of_hash,
        of_text,
        auto,
    })
}

#[cfg(test)]
#[path = "recaps_tests.rs"]
mod tests;
