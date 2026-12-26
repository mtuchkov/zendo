//! The model of the occurrences of a name in code (docs/zendo/panes/code-occurrences.md, NAV-28,
//! NAV-31): where the cursor rests on a name and since when, the request that waits, and the
//! occurrences that show. The root reads the cursor (`code_occurrences.rs`), the code group asks
//! the server (`core::codenav`), and the view gives the marks of the occurrences, which the screen
//! gives their backgrounds.
use crate::core::shared::lsp::client::{Access, Occurrence};
use crate::core::shared::nav::{At, Mark, OccView};
use std::mem;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How long the cursor rests on a name before its occurrences are asked (NAV-28).
pub const REST: Duration = Duration::from_millis(300);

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
/// it again (`Out::Look`).
pub type Seen = (PathBuf, u64, bool, (usize, usize));

/// The occurrences of the name under the cursor.
#[derive(Clone, Debug, Default)]
pub struct Occ {
    rest: Option<Rest>,
    shown: Option<(At, Vec<Mark>)>,
    /// The name under the cursor where the cursor was last seen.
    seen: Option<(Seen, Option<At>)>,
}

/// A message of the occurrences.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The cursor is seen as `seen` (none: the occurrences do not apply) at `now`; `ready`: the
    /// server reads no code. The name of a cursor seen the same is known; a cursor seen anew asks
    /// the parent to look for the name under it (`Out::Look`).
    Seen {
        seen: Option<Seen>,
        now: Instant,
        ready: bool,
    },
    /// The parent looked: the cursor seen as `seen` is on the name `on`, or on none, at `now`. A
    /// pause that is over asks once while the server is ready (NAV-28, NAV-31).
    Looked {
        seen: Option<Seen>,
        on: Option<At>,
        now: Instant,
        ready: bool,
    },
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
    /// The cursor is seen anew: the parent looks for the name under it, and tells it again.
    Look,
}

impl Occ {
    pub fn update(&mut self, msg: Msg) -> Out {
        match msg {
            Msg::Seen { seen, now, ready } => match seen.as_ref().map(|s| self.known(s).cloned()) {
                Some(None) => Out::Look,
                Some(Some(on)) => self.looked(seen, on, now, ready),
                None => self.looked(None, None, now, ready),
            },
            Msg::Looked {
                seen,
                on,
                now,
                ready,
            } => self.looked(seen, on, now, ready),
            Msg::Answer(list) => {
                let Some(rest) = self.rest.as_mut().filter(|r| r.waits) else {
                    return Out::Done;
                };
                rest.waits = false;
                let at = rest.at.clone();
                // Each other occurrence: the one under the cursor has the cursor (NAV-28).
                let mark = |o: Occurrence| Mark {
                    line: o.line,
                    from: o.from,
                    to: o.to,
                    writes: o.access == Access::Write,
                };
                let others: Vec<Mark> = list
                    .into_iter()
                    .filter(|o| !(o.line == at.line && o.from < at.to && at.from < o.to))
                    .map(mark)
                    .collect();
                self.shown = (!others.is_empty()).then_some((at, others));
                Out::Done
            }
        }
    }

    /// The cursor seen as `seen` is on the name `on`: the name is kept for that cursor.
    fn looked(&mut self, seen: Option<Seen>, on: Option<At>, now: Instant, ready: bool) -> Out {
        self.seen = seen.map(|seen| (seen, on.clone()));
        self.cursor(on, now, ready)
    }

    fn cursor(&mut self, on: Option<At>, now: Instant, ready: bool) -> Out {
        if self.rest.as_ref().map(|r| &r.at) != on.as_ref() {
            let waited = self.rest.take().is_some_and(|r| r.waits);
            self.shown = None;
            self.rest = on.map(|at| Rest {
                at,
                since: now,
                asked: false,
                waits: false,
            });
            return if waited { Out::Cancelled } else { Out::Done };
        }
        let Some(rest) = self.rest.as_mut() else {
            return Out::Done;
        };
        if !ready {
            // While the server reads the code nothing shows, and the pause asks when it is ready.
            (self.shown, rest.asked) = (None, false);
            return if mem::replace(&mut rest.waits, false) {
                Out::Cancelled
            } else {
                Out::Done
            };
        }
        if rest.asked || now < rest.since + REST {
            return Out::Done;
        }
        (rest.asked, rest.waits) = (true, true);
        Out::Ask(rest.at.clone())
    }

    /// The name under the cursor, where the cursor was seen as `seen` last.
    fn known(&self, seen: &Seen) -> Option<&Option<At>> {
        self.seen
            .as_ref()
            .filter(|(was, _)| was == seen)
            .map(|(_, on)| on)
    }

    /// The time at which the pause of the cursor is over, while its request has not gone.
    pub fn due_at(&self) -> Option<Instant> {
        self.rest
            .as_ref()
            .filter(|r| !r.asked)
            .map(|r| r.since + REST)
    }

    /// What the screen draws of the occurrences in the text `text` of the note pane, its document
    /// and the version of its text: their marks, none in another text (VIEW-1, NAV-28, NAV-31).
    pub fn view(&self, text: Option<(&Path, u64)>) -> OccView<'_> {
        let marks = match &self.shown {
            Some((at, marks)) if text == Some((at.doc.as_path(), at.version)) => marks.as_slice(),
            _ => &[],
        };
        OccView { marks }
    }
}

#[cfg(test)]
#[path = "occ_tests.rs"]
mod tests;
