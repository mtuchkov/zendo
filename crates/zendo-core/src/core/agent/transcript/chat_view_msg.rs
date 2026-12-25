//! The messages of the view of the chat pane (COMP-1, COMP-4; PANES-46, PANES-50 to PANES-58).
use super::ChatView;
use super::frozen::Refreeze;
use crate::core::agent::transcript::Threads;
use crate::core::agent::transcript::lay::{Known, after_rows};
use crate::core::shared::agent::AfterFacts;
use crate::core::shared::theme::Theme;
use crate::core::shared::{At, StepOutput};
use crate::text::ink::Row;
use ratatui::text::Line;
use std::ops::Range;
use std::time::Instant;

/// A message of the view of the chat pane.
#[derive(Clone, Debug)]
pub enum Msg {
    /// Before the counts of a fit: the transcript keeps the places of its cursor, or, when it got
    /// the keys since the last fit (`hold`), freezes its rows as they are (PANES-46, PANES-51).
    BeforeFit {
        hold: bool,
    },
    /// The fit: the laid rows of the thread `key` at `width`, with the rows after its items and
    /// the clocks at `now`, in a view of `height` rows. While `hold`, the rows stay as they were
    /// (PANES-51), and the view follows the cursor.
    Fit {
        key: String,
        width: usize,
        height: usize,
        hold: bool,
        now: At,
    },
    /// The rows after the items of the thread of the chat pane, with no theme and with places for
    /// what changes with the time and the keymap: the state of the turn, the queue, the agent
    /// (MODEL-7, VIEW-8); and the names of their keys in the keymap, which the steps of `update`
    /// read, as the draw reads the keymap (KEYMAP-11).
    After {
        rows: Vec<Row>,
        names: Vec<(&'static str, String)>,
    },
    /// The same for the end of the thread in the session view that waits (HANDOFF-1).
    Tail(Vec<Row>),
    /// Lay the rows after the items of the thread `key`, `w` wide, at `now`, from the facts of the
    /// root and from what the group knows (`known`), with the names of their keys (MODEL-7,
    /// KEYMAP-11).
    LayAfter {
        key: String,
        w: usize,
        facts: Box<AfterFacts>,
        known: Known,
        now: Instant,
    },
    /// The same for the end of the thread in the session view that waits (HANDOFF-1).
    LayTail {
        key: String,
        w: usize,
        facts: Box<AfterFacts>,
        known: Known,
        now: Instant,
    },
    /// An event of the agent comes: the cursor keeps the places of its rows, which the event can
    /// move, unless they are frozen (PANES-51).
    Keep,
    /// The rows of the selection are laid, before its text is read.
    SettleSelection,
    /// The user opens the chat panel: the parent starts the agent, and shows the view (PANES-15).
    /// A step of a test with no key (decision D3 of #188).
    Open,
    /// The chat pane opens, or closes.
    Show,
    Hide,
    /// The thread `key` shows regardless of the note, until the unpin.
    Pin(String),
    Unpin,
    /// A timer message at `now`: the scroll to the end moves, in a view of `height` rows
    /// (PANES-60, PANES-65).
    Follow {
        height: usize,
        now: Instant,
    },
    /// The view shows the end of the thread at once, with the rows that come before the next fit
    /// (PANES-66).
    ToEnd,
    /// An event of a replay of the history of the thread `key` comes: a view of that thread at the
    /// end or in the scroll to the end shows its end at once (PANES-66).
    Replayed(String),
    /// The chat pane does not show the transcript at this fit: a view at the end shows the end at
    /// once when it shows again (PANES-66).
    Away,
    /// Scroll by `n` rows: up is away from the end.
    Scroll {
        up: bool,
        n: usize,
    },
    /// The wheel while the transcript has the keys: the view and the cursor move by `n` rows, as
    /// in read mode, so the view that follows the cursor goes on to the first row (PANES-14, PANES-59).
    Wheel {
        up: bool,
        n: usize,
    },
    /// A click on row `y` and column `x` of a view of `h` rows (PANES-46).
    Click {
        y: usize,
        h: usize,
        x: usize,
    },
    /// A drag to row `y` and column `x` of a view of `h` rows; `free`: a free selection (PANES-50).
    Drag {
        y: usize,
        h: usize,
        x: usize,
        free: bool,
    },
    /// The edge scroll of a drag moves the selection by `by` rows (PANES-52).
    EdgeScroll(isize),
    /// The parent laid the rows of the last `Settle`: the fit, the step or the read goes on.
    Settled,
    /// The transcript gets the keys, or gives them back.
    Focus(bool),
    /// The selection of the transcript goes.
    Unselect,
    /// The cursor of the transcript goes to row `row`, char `col`.
    Place {
        row: usize,
        col: usize,
    },
    /// The action `act` of the transcript, with `page` rows a page, at `now`.
    Key {
        act: &'static str,
        page: isize,
        now: Instant,
    },
    /// The next draw freezes the rows again (PANES-54, PANES-56).
    Refreeze(Refreeze),
    /// `o` or a click on a step of the thread `key`: the step under the cursor opens or closes; on
    /// the line of a run, all of its steps (INTER-2).
    ToggleStep(String),
    /// A click on a step of the thread `key`: on the file of the step, the file opens at its line
    /// (INTER-9); on another part of the step, the step opens or closes (INTER-2).
    ClickStep(String),
}

/// What the view tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// The transcript did nothing with the key: the parent may.
    Unused,
    /// Lay the items with a row in `rows` of the thread `key`, then send `Settled` (MODEL-7,
    /// COMP-3).
    Settle { key: String, rows: Range<usize> },
    /// Open the chat panel (PANES-15).
    Open,
    /// Open or close the step `step` of the item `item` of the thread `key`, all the steps of the
    /// run with none, then send the refreeze of a step (INTER-2, PANES-56).
    Step {
        key: String,
        item: usize,
        step: Option<usize>,
    },
    /// Open the file `place` of a step at its `line`, with the output that the step kept (INTER-9,
    /// INTER-15).
    OpenStepFile {
        place: String,
        line: Option<u32>,
        output: Option<StepOutput>,
    },
}

impl Msg {
    /// `bottom`: the new rows come into the frozen transcript at the next draw (PANES-54).
    pub(in crate::core) fn bottom() -> Msg {
        Msg::Refreeze(Refreeze::End)
    }

    /// `o`: a step opens or closes; the cursor stays, and the selection goes (PANES-56).
    pub(in crate::core) fn step_moved() -> Msg {
        Msg::Refreeze(Refreeze::Step)
    }
}

impl ChatView {
    /// The message changes the view; the rows of the transcript are the laid rows of the thread in
    /// `threads`, whose items in its window a fit asks its parent to lay (MODEL-7, COMP-3).
    pub fn update(&mut self, msg: Msg, threads: &Threads) -> Vec<Out> {
        // A round of laid rows waits only for the `Settled` that answers it (COMP-3, TICKET-1).
        if !matches!(msg, Msg::Settled) {
            self.asked = None;
        }
        // A scroll of the user, or the keys, stop the scroll to the end (PANES-61).
        if matches!(
            msg,
            Msg::ToEnd
                | Msg::Scroll { .. }
                | Msg::Wheel { .. }
                | Msg::Click { .. }
                | Msg::Drag { .. }
                | Msg::EdgeScroll(_)
                | Msg::Focus(true)
                | Msg::Key { .. }
                | Msg::Hide
        ) {
            self.follow = None;
        }
        match msg {
            Msg::BeforeFit { hold } => self.before_fit(hold, threads),
            Msg::Fit {
                key,
                width,
                height,
                hold,
                now,
            } => {
                self.live.at = Some(now);
                self.view_rows(&key, width, hold, threads);
                return self.fit_rows(height, hold, threads);
            }
            Msg::After { rows, names } => (self.live.after, self.live.names) = (rows, names),
            Msg::Tail(rows) => self.tail = rows,
            Msg::LayAfter { .. } | Msg::LayTail { .. } => self.lay(msg, threads),
            Msg::Keep => {
                if !self.freeze.holds() {
                    self.keep_places(threads);
                }
            }
            Msg::SettleSelection => return self.selection_rounds(threads),
            Msg::Settled => return self.settled(threads),
            Msg::Open => return vec![Out::Open],
            Msg::Show => self.shown = true,
            Msg::Hide => self.shown = false,
            Msg::Pin(key) => self.pinned = Some(key),
            Msg::Unpin => self.pinned = None,
            Msg::Follow { height, now } => return self.follow_step(threads, height, now),
            Msg::ToEnd => (self.scroll, self.jump) = (0, true),
            Msg::Replayed(key) if self.freeze.key() != Some(key.as_str()) => {}
            // The rows that come meanwhile have no reader, also during a scroll (PANES-66).
            Msg::Replayed(_) | Msg::Away => {
                if self.follow.take().is_some() {
                    self.scroll = 0;
                }
                self.jump |= self.scroll == 0;
            }
            Msg::Scroll { up, n } => self.scroll_by(up, n),
            Msg::ToggleStep(key) => return self.step_toggle(threads, key).into_iter().collect(),
            Msg::ClickStep(key) => return self.step_click(threads, key).into_iter().collect(),
            other => return self.cursor(other, threads),
        }
        vec![]
    }

    /// The rows after the items, which the view lays from the facts of the root (MODEL-7).
    fn lay(&mut self, msg: Msg, threads: &Threads) {
        match msg {
            Msg::LayAfter {
                key,
                w,
                facts,
                known,
                now,
            } => {
                (self.live.after, self.live.names) =
                    after_rows(threads.get(&key), &facts, (w, now, true), known);
            }
            Msg::LayTail {
                key,
                w,
                facts,
                known,
                now,
            } => {
                (self.tail, self.tail_names) =
                    after_rows(threads.get(&key), &facts, (w, now, false), known);
            }
            _ => {}
        }
    }

    /// The messages of the cursor of the transcript, over the rows of the last fit.
    fn cursor(&mut self, msg: Msg, threads: &Threads) -> Vec<Out> {
        let rows = super::rows_of(&self.freeze, &self.live, threads);
        match msg {
            Msg::Click { y, h, x } => {
                let (row, col) = self.under(y, h, x, &rows);
                self.transcript.enter_at(row, col);
            }
            Msg::Drag { y, h, x, free } => {
                self.transcript.set_free(free);
                let (row, col) = self.under(y, h, x, &rows);
                self.transcript.drag_to(row, col);
            }
            Msg::EdgeScroll(by) => self.transcript.move_rows(by, &rows),
            Msg::Wheel { up, n } => {
                self.transcript
                    .move_rows(if up { -(n as isize) } else { n as isize }, &rows);
                self.scroll = if up {
                    self.scroll + n
                } else {
                    self.scroll.saturating_sub(n)
                };
            }
            Msg::Focus(on) => {
                self.kept = None;
                self.transcript.focus(on, &rows);
            }
            Msg::Unselect => self.transcript.unselect(),
            Msg::Place { row, col } => self.transcript.place(row, col),
            Msg::Key { act, page, now } => {
                return (!self.transcript.key(act, page, now, &rows))
                    .then_some(Out::Unused)
                    .into_iter()
                    .collect();
            }
            Msg::Refreeze(why) => self.freeze.refreeze(why),
            _ => {}
        }
        vec![]
    }
}

impl ChatView {
    /// The rows after the items of the thread `key` of `threads`, `w` wide, laid from the facts of
    /// the root and from what the group knows as `LayAfter` and `LayTail` lay them, in the colors
    /// of `t` with their places filled at `now`: those of the chat pane (`pane`), else those of the
    /// session view that waits (MODEL-7, VIEW-8, KEYMAP-11).
    pub fn after_lines(
        threads: &Threads,
        (key, w, pane): (&str, usize, bool),
        (facts, known): (&AfterFacts, Known),
        (t, now): (&Theme, At),
    ) -> Vec<Line<'static>> {
        let (rows, names) = after_rows(threads.get(key), facts, (w, now.instant, pane), known);
        super::Shown::lines(&rows, Some(now))
            .named(&names)
            .window(0..rows.len(), |row| row.line(t))
            .lines
    }
}
