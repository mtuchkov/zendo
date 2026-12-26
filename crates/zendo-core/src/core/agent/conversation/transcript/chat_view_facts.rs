//! The facts of the view of the chat pane, which its parent gives out (COMP-11): the keys, the
//! cursor and the selection of the transcript, the text and the shell block under its cursor, and
//! the time of the scroll to the end, in the rows of the last fit of the thread in `threads`.
use super::Out;
use super::{ChatView, Threads};
use crate::core::agent::conversation::transcript::shown::SourceMap;
use crate::core::shared::{StepOutput, ToolUse};
use std::time::Instant;

/// The file of a step, its line and the output that it kept (INTER-9, INTER-15).
pub type StepFile = (String, Option<u32>, Option<StepOutput>);

/// The step `j` of the item `item` of the thread `key` in `threads`.
pub fn step<'a>(threads: &'a Threads, key: &str, (item, j): (usize, usize)) -> Option<&'a ToolUse> {
    threads.run_steps(key, item)?.get(j)
}

/// The lines at the end of the output of a step that `a` puts into the question: a step keeps up
/// to 1 MB (ACT-16), more than a question takes (INTER-10, W2R-4).
const CHIP_LINES: usize = 200;

impl ChatView {
    /// The title of the step of the thread `key` under the cursor, and what `a` puts into the
    /// question for it: its title, its input, its exit code and the end of its output; none
    /// without a step or while the transcript selects (INTER-10).
    pub fn step_chip(&self, threads: &Threads, key: &str) -> Option<(String, String)> {
        if self.selecting() {
            return None;
        }
        let (item, Some(j)) = self.step_at_cursor(threads)? else {
            return None;
        };
        let u = step(threads, key, (item, j))?;
        let mut ctx = format!("A step of the agent in this chat: {}\n", u.title);
        ctx.extend(u.info.input.iter().map(|i| format!("Input: {i}\n")));
        ctx.extend(u.info.exit.iter().map(|c| format!("Exit code: {c}\n")));
        let skip = u.info.output.len().saturating_sub(CHIP_LINES);
        ctx.extend(u.info.output[skip..].iter().map(|l| format!("> {l}\n")));
        Some((u.title.clone(), ctx))
    }

    /// The out that opens or closes the step of the thread `key` under the cursor, and on the line
    /// of a run all of its steps; none off a run (INTER-2).
    pub(super) fn step_toggle(&self, threads: &Threads, key: String) -> Option<Out> {
        let (item, step) = self.step_at_cursor(threads)?;
        threads.run_steps(&key, item)?;
        Some(Out::Step { key, item, step })
    }

    /// A click on a step of the thread `key`: the file of the step under the cursor opens, else
    /// the step opens or closes (INTER-2, INTER-9, INTER-15).
    pub(super) fn step_click(&self, threads: &Threads, key: String) -> Option<Out> {
        match self.step_file_at(threads, &key) {
            Some((place, line, output)) => Some(Out::OpenStepFile {
                place,
                line,
                output,
            }),
            None => self.step_toggle(threads, key),
        }
    }
}

impl ChatView {
    /// The transcript has the keys (PANES-46).
    pub fn on(&self) -> bool {
        self.transcript.on()
    }

    /// The row and the char of the cursor of the transcript (PANES-46).
    pub fn cursor_at(&self) -> (usize, usize) {
        self.transcript.cursor()
    }

    /// A drag or a shift key selects in the transcript now (PANES-50).
    pub fn selecting(&self) -> bool {
        self.transcript.selecting()
    }

    /// The selection of the transcript holds text: its ends differ (PANES-50).
    pub fn selects(&self) -> bool {
        self.transcript
            .selection()
            .is_some_and(|(from, to)| from != to)
    }

    /// The selected text of the transcript, or the message under its cursor (PANES-50).
    pub fn text(&self, threads: &Threads) -> String {
        self.transcript.text(&self.rows(threads))
    }

    /// The text of the row `row` in the rows of the last fit (PANES-50).
    pub fn row_text(&self, threads: &Threads, row: usize) -> String {
        self.transcript.row_text(row, &self.rows(threads))
    }

    /// The ends of the selection of the transcript, each a row and a char (PANES-50).
    pub fn selection(&self) -> Option<((usize, usize), (usize, usize))> {
        self.transcript.selection()
    }

    /// The shell block under the cursor of the transcript (TERM-11).
    pub fn block(&self, threads: &Threads) -> Option<String> {
        self.transcript.block(&self.rows(threads))
    }

    /// A shell block is under the cursor in the rows that the view draws (TERM-11, VIEW-1).
    pub fn shows_block(&self, threads: &Threads) -> bool {
        self.transcript.block(&self.rows(threads).drawn()).is_some()
    }

    /// The time of the next row of the scroll to the end at `now` (PANES-65).
    pub fn follow_time(&self, threads: &Threads, now: Instant) -> Option<Instant> {
        self.follow_at(&self.rows(threads), now)
    }

    /// The item and the step at the row of the cursor; no step for the line of a run (INTER-2).
    fn step_at_cursor(&self, threads: &Threads) -> Option<(usize, Option<usize>)> {
        let row = self.transcript.cursor().0;
        self.transcript.step_at(row, &self.rows(threads))
    }

    /// The file of the step of the thread `key` under the cursor, its line and the output that it
    /// kept, when the cursor is on the file in its row (INTER-9, INTER-15).
    fn step_file_at(&self, threads: &Threads, key: &str) -> Option<StepFile> {
        let (row, col) = self.transcript.cursor();
        let rows = self.rows(threads);
        let (item, Some(j)) = self.transcript.step_at(row, &rows)? else {
            return None;
        };
        let u = step(threads, key, (item, j))?;
        let place = u.info.place.clone().filter(|p| !p.is_empty())?;
        let text = rows.text(row)?;
        let start = text[..text.find(&place)?].chars().count();
        let title = if u.title.is_empty() {
            place.clone()
        } else {
            u.title.clone()
        };
        let output = || {
            (!u.info.output.is_empty()).then(|| StepOutput {
                title,
                lines: u.info.output.clone(),
            })
        };
        (start..start + place.chars().count())
            .contains(&col)
            .then(|| (place, u.info.line, output()))
    }

    /// The texts in which a link under the cursor is looked for, each with the char of the
    /// cursor in it: in a message of the agent its source line first, which has the target of a
    /// markdown link and the whole of a long address; then the row, joined with the next and with
    /// the row before, which the wrap broke (LINK-1, ADR 0031). None without a row there.
    pub fn link_texts(&self, threads: &Threads, map: SourceMap) -> Option<Vec<(String, usize)>> {
        let ((row, col), rows) = (self.transcript.cursor(), self.rows(threads));
        let here = rows.text(row)?;
        let mut texts: Vec<(String, usize)> = rows.source_at((row, col), map).into_iter().collect();
        texts.push((here.clone(), col));
        if let Some(next) = rows.text(row + 1) {
            texts.push((format!("{here}{}", next.trim_start()), col));
        }
        if let Some(prev) = row.checked_sub(1).and_then(|r| rows.text(r)) {
            let prev = prev.trim_end();
            let lead = here.chars().take_while(|c| c.is_whitespace()).count();
            texts.push((
                format!("{prev}{}", here.trim_start()),
                (col + prev.chars().count()).saturating_sub(lead),
            ));
        }
        Some(texts)
    }
}
