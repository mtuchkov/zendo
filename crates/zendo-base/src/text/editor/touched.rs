//! The lines that each change of the text touched, for its last versions: a reader that keeps the
//! text of an earlier version takes only the lines that changed since, with no compare of the rest
//! (DOC-7, BUDGET-1).
use super::Editor;
use std::collections::VecDeque;
use std::ops::Range;

/// The versions whose changes the editor keeps: a reader that is further behind compares all
/// lines.
const KEPT: usize = 64;

/// The change of one version: the lines that stay the same at its start and at its end.
#[derive(Clone, Copy, Debug)]
struct Step {
    version: u64,
    same: usize,
    after: usize,
}

/// The changes of the last versions, and the lines of the text now.
#[derive(Clone, Debug, Default)]
pub(super) struct Touched {
    steps: VecDeque<Step>,
    lines: usize,
}

impl Touched {
    pub(super) fn new(lines: usize) -> Self {
        Touched {
            steps: VecDeque::new(),
            lines,
        }
    }
}

/// The lines that changed since a version: the lines that stay the same at the start of the text
/// and at its end, both in the text of that version and in the text now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Since {
    pub same: usize,
    pub after: usize,
}

impl Editor {
    /// A new version of the text whose change is in the lines `lines` of the new text: the lines
    /// before them and after them are the lines of before, in the same order. An empty range is no
    /// change while the number of lines stays.
    pub(super) fn touch_lines(&mut self, lines: Range<usize>) {
        let (old, new) = (self.touched.lines, self.lines.len());
        let step = if lines.is_empty() && old == new {
            Step {
                version: self.version + 1,
                same: usize::MAX,
                after: usize::MAX,
            }
        } else {
            let same = lines.start.min(old).min(new);
            let after = new.saturating_sub(lines.end.max(same)).min(old - same);
            Step {
                version: self.version + 1,
                same,
                after,
            }
        };
        self.record(step, new);
    }

    /// A new version of the text whose lines were `old`: the lines that changed are found by a
    /// compare of the lines, as a new text from outside comes.
    pub(super) fn touch_compared(&mut self, old: &[String]) {
        let same = old
            .iter()
            .zip(&self.lines)
            .take_while(|(a, b)| a == b)
            .count();
        let room = old.len().min(self.lines.len()) - same;
        let after = old
            .iter()
            .rev()
            .zip(self.lines.iter().rev())
            .take(room)
            .take_while(|(a, b)| a == b)
            .count();
        let step = Step {
            version: self.version + 1,
            same,
            after,
        };
        self.record(step, self.lines.len());
    }

    fn record(&mut self, step: Step, lines: usize) {
        if self.touched.steps.len() == KEPT {
            self.touched.steps.pop_front();
        }
        self.touched.steps.push_back(step);
        self.history.fold(step.same, step.after);
        self.touched.lines = lines;
        self.version += 1;
    }

    /// The lines that changed since the version `version`, from the changes of the versions after
    /// it; none when the editor does not keep each of them (DOC-7).
    pub fn touched_since(&self, version: u64) -> Option<Since> {
        let steps = &self.touched.steps;
        let first = steps
            .iter()
            .position(|s| s.version > version)
            .unwrap_or(steps.len());
        let known =
            version == self.version || steps.get(first).is_some_and(|s| s.version == version + 1);
        if !known || version > self.version {
            return None;
        }
        let (same, after) = steps
            .range(first..)
            .fold((usize::MAX, usize::MAX), |(a, b), s| {
                (a.min(s.same), b.min(s.after))
            });
        let lines = self.lines.len();
        let same = same.min(lines);
        Some(Since {
            same,
            after: after.min(lines - same),
        })
    }
}
