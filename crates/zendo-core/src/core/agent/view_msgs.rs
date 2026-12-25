//! The messages that the root sends to the view of the chat pane, built here so that the root
//! names no message of the view (COMP-5, step S6). Each one is written by hand: the graph of the
//! app sees a function as an item, not one that a macro writes.
use super::Msg;
use super::transcript::ViewMsg;
use super::transcript::lay::Known;
use crate::core::shared::At;
use crate::core::shared::agent::AfterFacts;
use std::time::Instant;

/// The view of the chat pane (PANES-14 to PANES-66).
impl Msg {
    /// The user opens the chat panel: the root starts the agent and shows the view (PANES-15). A step
    /// of a test with no key (decision D3 of #188).
    pub fn view_open() -> Msg {
        Msg::View(ViewMsg::Open)
    }

    /// The chat pane opens (PANES-15).
    pub fn view_show() -> Msg {
        Msg::View(ViewMsg::Show)
    }

    /// The chat pane closes.
    pub fn view_hide() -> Msg {
        Msg::View(ViewMsg::Hide)
    }

    /// The thread `key` shows regardless of the note, until the unpin.
    pub fn view_pin(key: String) -> Msg {
        Msg::View(ViewMsg::Pin(key))
    }

    /// The pinned thread goes.
    pub fn view_unpin() -> Msg {
        Msg::View(ViewMsg::Unpin)
    }

    /// The view shows the end of the thread at once, with the rows that come before the next fit
    /// (PANES-66).
    pub fn view_to_end() -> Msg {
        Msg::View(ViewMsg::ToEnd)
    }

    /// The transcript gets the keys (`on`), or gives them back (PANES-46).
    pub fn view_focus(on: bool) -> Msg {
        Msg::View(ViewMsg::Focus(on))
    }

    /// The selection of the transcript goes.
    pub fn view_unselect() -> Msg {
        Msg::View(ViewMsg::Unselect)
    }

    /// The chat pane does not show the transcript at this fit: a view at the end shows the end at
    /// once when it shows again (PANES-66).
    pub fn view_away() -> Msg {
        Msg::View(ViewMsg::Away)
    }

    /// The rows of the selection are laid, before its text is read (PANES-50).
    pub fn view_settle_selection() -> Msg {
        Msg::View(ViewMsg::SettleSelection)
    }

    /// Scroll by `n` rows: up is away from the end (PANES-14).
    pub fn view_scroll(up: bool, n: usize) -> Msg {
        Msg::View(ViewMsg::Scroll { up, n })
    }

    /// The wheel while the transcript has the keys: the view and the cursor move by `n` rows
    /// (PANES-14, PANES-59).
    pub fn view_wheel(up: bool, n: usize) -> Msg {
        Msg::View(ViewMsg::Wheel { up, n })
    }

    /// A click on row `y` and column `x` of a view of `h` rows (PANES-46).
    pub fn view_click(y: usize, h: usize, x: usize) -> Msg {
        Msg::View(ViewMsg::Click { y, h, x })
    }

    /// A drag to row `y` and column `x` of a view of `h` rows; `free`: a free selection (PANES-50).
    pub fn view_drag(y: usize, h: usize, x: usize, free: bool) -> Msg {
        Msg::View(ViewMsg::Drag { y, h, x, free })
    }

    /// The edge scroll of a drag moves the selection by `by` rows (PANES-52).
    pub fn view_edge_scroll(by: isize) -> Msg {
        Msg::View(ViewMsg::EdgeScroll(by))
    }

    /// The cursor of the transcript goes to row `row`, char `col`.
    pub fn view_place(row: usize, col: usize) -> Msg {
        Msg::View(ViewMsg::Place { row, col })
    }

    /// The action `act` of the transcript, with `page` rows a page, at `now`.
    pub fn view_key(act: &'static str, page: isize, now: Instant) -> Msg {
        Msg::View(ViewMsg::Key { act, page, now })
    }

    /// `bottom`: the new rows come into the frozen transcript at the next draw (PANES-54).
    pub fn view_bottom() -> Msg {
        Msg::View(ViewMsg::bottom())
    }

    /// A step opened or closed: the rows below it, which move, freeze again (PANES-56).
    pub(super) fn view_step_moved() -> Msg {
        Msg::View(ViewMsg::step_moved())
    }

    /// A timer message at `now`: the scroll to the end moves, in a view of `height` rows (PANES-60,
    /// PANES-65).
    pub fn view_follow(height: usize, now: Instant) -> Msg {
        Msg::View(ViewMsg::Follow { height, now })
    }

    /// Before the counts of a fit: the transcript keeps the places of its cursor, or, when it got the
    /// keys since the last fit (`hold`), freezes its rows (PANES-46, PANES-51).
    pub fn view_before_fit(hold: bool) -> Msg {
        Msg::View(ViewMsg::BeforeFit { hold })
    }

    /// The fit of the thread `key`, `width` by `height`, at `now`; while `hold`, the rows stay as they
    /// were (PANES-51).
    pub fn view_fit(key: String, (width, height): (usize, usize), hold: bool, now: At) -> Msg {
        Msg::View(ViewMsg::Fit {
            key,
            width,
            height,
            hold,
            now,
        })
    }

    /// The rows after the items of the thread `key` of the chat pane at the width `w`: the group
    /// lays them from the facts of the root (MODEL-7).
    pub fn lay_after(key: String, w: usize, facts: AfterFacts) -> Msg {
        Msg::LayAfter {
            key,
            w,
            facts: Box::new(facts),
            pane: true,
        }
    }

    /// The rows after the items of the thread `key`, `w` wide, laid by the view from the facts of
    /// the root and from what the group knows (`known`) at `now`: those of the chat pane (`pane`),
    /// else those of the session view that waits (MODEL-7, HANDOFF-1).
    pub(super) fn view_lay(
        (key, w, pane): (String, usize, bool),
        facts: Box<AfterFacts>,
        known: Known,
        now: Instant,
    ) -> Msg {
        Msg::View(match pane {
            true => ViewMsg::LayAfter {
                key,
                w,
                facts,
                known,
                now,
            },
            false => ViewMsg::LayTail {
                key,
                w,
                facts,
                known,
                now,
            },
        })
    }

    /// The same for the end of the thread `key` in the session view that waits (HANDOFF-1).
    pub fn lay_tail(key: String, w: usize, facts: AfterFacts) -> Msg {
        Msg::LayAfter {
            key,
            w,
            facts: Box::new(facts),
            pane: false,
        }
    }
}

#[cfg(test)]
#[path = "view_msgs_tests.rs"]
mod tests;
