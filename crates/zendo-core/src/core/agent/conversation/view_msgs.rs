//! The messages of the view of the chat pane, built here, so that the agent group names no message
//! of the view (COMP-2, COMP-5).
use super::Msg;
use super::transcript::ViewMsg;
use crate::core::shared::At;
use std::time::Instant;

impl Msg {
    /// The user opens the chat panel: the root starts the agent and shows the view (PANES-15). A step
    /// of a test with no key (decision D3 of #188).
    pub(in crate::core::agent) fn view_open() -> Msg {
        Msg::View(ViewMsg::Open)
    }

    /// The chat pane opens (PANES-15).
    pub(in crate::core::agent) fn view_show() -> Msg {
        Msg::View(ViewMsg::Show)
    }

    /// The chat pane closes.
    pub(in crate::core::agent) fn view_hide() -> Msg {
        Msg::View(ViewMsg::Hide)
    }

    /// The thread `key` shows regardless of the note, until the unpin.
    pub(in crate::core::agent) fn view_pin(key: String) -> Msg {
        Msg::View(ViewMsg::Pin(key))
    }

    /// The pinned thread goes.
    pub(in crate::core::agent) fn view_unpin() -> Msg {
        Msg::View(ViewMsg::Unpin)
    }

    /// The view shows the end of the thread at once, with the rows that come before the next fit
    /// (PANES-66).
    pub(in crate::core::agent) fn view_to_end() -> Msg {
        Msg::View(ViewMsg::ToEnd)
    }

    /// The transcript gets the keys (`on`), or gives them back (PANES-46).
    pub(in crate::core::agent) fn view_focus(on: bool) -> Msg {
        Msg::View(ViewMsg::Focus(on))
    }

    /// The selection of the transcript goes.
    pub(in crate::core::agent) fn view_unselect() -> Msg {
        Msg::View(ViewMsg::Unselect)
    }

    /// The chat pane does not show the transcript at this fit: a view at the end shows the end at
    /// once when it shows again (PANES-66).
    pub(in crate::core::agent) fn view_away() -> Msg {
        Msg::View(ViewMsg::Away)
    }

    /// The rows of the selection are laid, before its text is read (PANES-50).
    pub(in crate::core::agent) fn view_settle_selection() -> Msg {
        Msg::View(ViewMsg::SettleSelection)
    }

    /// Scroll by `n` rows: up is away from the end (PANES-14).
    pub(in crate::core::agent) fn view_scroll(up: bool, n: usize) -> Msg {
        Msg::View(ViewMsg::Scroll { up, n })
    }

    /// The wheel while the transcript has the keys: the view and the cursor move by `n` rows
    /// (PANES-14, PANES-59).
    pub(in crate::core::agent) fn view_wheel(up: bool, n: usize) -> Msg {
        Msg::View(ViewMsg::Wheel { up, n })
    }

    /// A click on row `y` and column `x` of a view of `h` rows (PANES-46).
    pub(in crate::core::agent) fn view_click(y: usize, h: usize, x: usize) -> Msg {
        Msg::View(ViewMsg::Click { y, h, x })
    }

    /// A drag to row `y` and column `x` of a view of `h` rows; `free`: a free selection (PANES-50).
    pub(in crate::core::agent) fn view_drag(y: usize, h: usize, x: usize, free: bool) -> Msg {
        Msg::View(ViewMsg::Drag { y, h, x, free })
    }

    /// The edge scroll of a drag moves the selection by `by` rows (PANES-52).
    pub(in crate::core::agent) fn view_edge_scroll(by: isize) -> Msg {
        Msg::View(ViewMsg::EdgeScroll(by))
    }

    /// The cursor of the transcript goes to row `row`, char `col`.
    pub(in crate::core::agent) fn view_place(row: usize, col: usize) -> Msg {
        Msg::View(ViewMsg::Place { row, col })
    }

    /// The action `act` of the transcript, with `page` rows a page, at `now`.
    pub(in crate::core::agent) fn view_key(act: &'static str, page: isize, now: Instant) -> Msg {
        Msg::View(ViewMsg::Key { act, page, now })
    }

    /// `bottom`: the new rows come into the frozen transcript at the next draw (PANES-54).
    pub(in crate::core::agent) fn view_bottom() -> Msg {
        Msg::View(ViewMsg::bottom())
    }

    /// A timer message at `now`: the scroll to the end moves, in a view of `height` rows (PANES-60,
    /// PANES-65).
    pub(in crate::core::agent) fn view_follow(height: usize, now: Instant) -> Msg {
        Msg::View(ViewMsg::Follow { height, now })
    }

    /// Before the counts of a fit: the transcript keeps the places of its cursor, or, when it got the
    /// keys since the last fit (`hold`), freezes its rows (PANES-46, PANES-51).
    pub(in crate::core::agent) fn view_before_fit(hold: bool) -> Msg {
        Msg::View(ViewMsg::BeforeFit { hold })
    }

    /// The fit of the thread `key`, `width` by `height`, at `now`; while `hold`, the rows stay as they
    /// were (PANES-51).
    pub(in crate::core::agent) fn view_fit(
        key: String,
        (width, height): (usize, usize),
        hold: bool,
        now: At,
    ) -> Msg {
        Msg::View(ViewMsg::Fit {
            key,
            width,
            height,
            hold,
            now,
        })
    }
}
