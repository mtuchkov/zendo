//! The model of the occurrences of a name in code (docs/zendo/panes/code-occurrences.md, NAV-28,
//! NAV-31): where the cursor rests on a name and since when, the request that waits, and the
//! occurrences that show. The root reads the cursor and asks the server
//! (`code_occurrences.rs`); the view gives the occurrences their backgrounds.
use crate::lsp::client::Occurrence;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// How long the cursor rests on a name before its occurrences are asked (NAV-28).
pub const REST: Duration = Duration::from_millis(300);

/// A name under the cursor: the document and the version of its text, the source line and the
/// chars `from..to` of the name in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct At {
    pub doc: PathBuf,
    pub version: u64,
    pub line: usize,
    pub from: usize,
    pub to: usize,
}

/// The cursor rests on the name `at` since `since`; `asked`: the request went; `waits`: its answer
/// has not come.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Rest {
    at: At,
    since: Instant,
    asked: bool,
    waits: bool,
}

/// What the place of the cursor depends on: the document, the version of its text, write mode and
/// the cursor. While it stays, the name under the cursor stays, and the parent does not look for
/// it again.
pub type Seen = (PathBuf, u64, bool, (usize, usize));

/// The occurrences of the name under the cursor.
#[derive(Clone, Debug, Default)]
pub struct Occ {
    rest: Option<Rest>,
    shown: Option<(At, Vec<Occurrence>)>,
    /// The name under the cursor where the cursor was last seen.
    seen: Option<(Seen, Option<At>)>,
}

/// A message of the occurrences.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The cursor, seen as `seen` (none: the occurrences do not apply), is on the name `on`, or on
    /// none, at `now`; `ready`: the server reads no code. A pause that is over asks once while the
    /// server is ready (NAV-28, NAV-31).
    Cursor { seen: Option<Seen>, on: Option<At>, now: Instant, ready: bool },
    /// The answer of the server for the name where the cursor rests.
    Answer(Vec<Occurrence>),
}

/// What the occurrences tell their parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    Done,
    /// The pause on this name is over: ask its occurrences.
    Ask(At),
    /// The request that went is not wanted any more: the parent cancels it at its server.
    Cancelled,
}

impl Occ {
    pub fn update(&mut self, msg: Msg) -> Out {
        match msg {
            Msg::Cursor { seen, on, now, ready } => {
                self.seen = seen.map(|seen| (seen, on.clone()));
                self.cursor(on, now, ready)
            }
            Msg::Answer(list) => {
                let Some(rest) = self.rest.as_mut().filter(|r| r.waits) else { return Out::Done };
                rest.waits = false;
                let at = rest.at.clone();
                // Each other occurrence: the one under the cursor has the cursor (NAV-28).
                let others: Vec<Occurrence> = list.into_iter().filter(|o| !(o.line == at.line && o.from < at.to && at.from < o.to)).collect();
                self.shown = (!others.is_empty()).then_some((at, others));
                Out::Done
            }
        }
    }

    fn cursor(&mut self, on: Option<At>, now: Instant, ready: bool) -> Out {
        if self.rest.as_ref().map(|r| &r.at) != on.as_ref() {
            let waited = self.rest.take().is_some_and(|r| r.waits);
            self.shown = None;
            self.rest = on.map(|at| Rest { at, since: now, asked: false, waits: false });
            return if waited { Out::Cancelled } else { Out::Done };
        }
        let Some(rest) = self.rest.as_mut() else { return Out::Done };
        if !ready {
            // While the server reads the code nothing shows, and the pause asks when it is ready.
            (self.shown, rest.asked) = (None, false);
            return if std::mem::replace(&mut rest.waits, false) { Out::Cancelled } else { Out::Done };
        }
        if rest.asked || now < rest.since + REST {
            return Out::Done;
        }
        (rest.asked, rest.waits) = (true, true);
        Out::Ask(rest.at.clone())
    }

    /// The name under the cursor, where the cursor was seen as `seen` last.
    pub fn known(&self, seen: &Seen) -> Option<&Option<At>> {
        self.seen.as_ref().filter(|(was, _)| was == seen).map(|(_, on)| on)
    }

    /// The time at which the pause of the cursor is over, while its request has not gone.
    pub fn due_at(&self) -> Option<Instant> {
        self.rest.as_ref().filter(|r| !r.asked).map(|r| r.since + REST)
    }

    /// The occurrences that show, with the name that they are of.
    pub fn shown(&self) -> Option<&(At, Vec<Occurrence>)> {
        self.shown.as_ref()
    }
}

#[cfg(test)]
#[path = "code_occurrences_model_tests.rs"]
mod tests;
