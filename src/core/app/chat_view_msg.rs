//! The messages of the view of the chat pane (COMP-1, COMP-4; PANES-46, PANES-50 to PANES-58).
use super::ChatView;
use crate::core::app::Refreeze;

/// The rows of a thread as the view made them for a fit.
#[derive(Clone)]
pub struct Live(pub crate::core::app::Shown);

impl std::fmt::Debug for Live {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Live({} rows)", self.0.len())
    }
}

/// A message of the view of the chat pane.
#[derive(Clone, Debug)]
pub enum Msg {
    /// Before the rows of a fit: the transcript lets its rows go, or, when it got the keys since
    /// the last fit (`hold`), freezes them as they are (PANES-46, PANES-51).
    BeforeFit { hold: bool },
    /// The fit: the rows `live` of the thread `key` at `width`, in a view of `height` rows.
    /// While `hold`, the rows stay as they were (PANES-51), and the view follows the cursor.
    Fit { key: String, width: usize, height: usize, hold: bool, live: Live },
    /// An event of the agent comes: the transcript lets the rows of the last fit go, unless they
    /// are frozen (BUDGET-1).
    Release,
    /// The rows of the selection get the counts of their render, before its text is read.
    SettleSelection,
    /// The chat pane opens, or closes.
    Show,
    Hide,
    /// The thread `key` shows regardless of the note, until the unpin.
    Pin(String),
    Unpin,
    /// The view shows the end of the thread.
    ToEnd,
    /// Scroll by `n` rows: up is away from the end.
    Scroll { up: bool, n: usize },
    /// A click on row `y` and column `x` of a view of `h` rows (PANES-46).
    Click { y: usize, h: usize, x: usize },
    /// A drag to row `y` and column `x` of a view of `h` rows; `free`: a free selection (PANES-50).
    Drag { y: usize, h: usize, x: usize, free: bool },
    /// The edge scroll of a drag moves the selection by `by` rows (PANES-52).
    EdgeScroll(isize),
    /// The transcript gets the keys, or gives them back.
    Focus(bool),
    /// The selection of the transcript goes.
    Unselect,
    /// The cursor of the transcript goes to row `row`, char `col`.
    Place { row: usize, col: usize },
    /// The action `act` of the transcript, with `page` rows a page, at `now`.
    Key { act: &'static str, page: isize, now: std::time::Instant },
    /// The next draw freezes the rows again (PANES-54, PANES-56).
    Refreeze(Refreeze),
}

/// What the view tells its parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    /// The transcript did nothing with the key: the parent may.
    Unused,
}

impl ChatView {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::BeforeFit { hold } => self.before_fit(hold),
            Msg::Fit { key, width, height, hold, live } => {
                self.view_rows(&key, width, hold, live.0);
                self.fit_rows(height, hold);
            }
            Msg::Release => self.release_rows(),
            Msg::SettleSelection => self.transcript.settle_selection(),
            Msg::Show => self.shown = true,
            Msg::Hide => self.shown = false,
            Msg::Pin(key) => self.pinned = Some(key),
            Msg::Unpin => self.pinned = None,
            Msg::ToEnd => self.scroll = 0,
            Msg::Scroll { up, n } => self.scroll_by(up, n),
            Msg::Click { y, h, x } => self.click(y, h, x),
            Msg::Drag { y, h, x, free } => {
                self.transcript.set_free(free);
                self.drag(y, h, x);
            }
            Msg::EdgeScroll(by) => self.transcript.move_rows(by),
            Msg::Focus(on) => {
                self.kept = None;
                self.transcript.focus(on);
            }
            Msg::Unselect => self.transcript.unselect(),
            Msg::Place { row, col } => self.transcript.place(row, col),
            Msg::Key { act, page, now } => return (!self.transcript.key(act, page, now)).then_some(Out::Unused).into_iter().collect(),
            Msg::Refreeze(why) => self.freeze.refreeze(why),
        }
        vec![]
    }
}
