//! The mouse: clicks, drags, the wheel, and pane widths.
use super::{
    App, Commands, Focus, MouseButton, MouseEventKind, Pass, Pointed, PointerMsg, Rect, Region,
    SESSIONS, Selection, TabMsg, Target,
};
use crate::core::app::{
    cmd, delta, events, files_apply, fit, jumps, pointer, read as app_read, selection, steps,
    tasks, terminal_mouse, transcript_mouse, work, write_rows,
};
use crate::core::screen::key_seq;
use crate::core::{agent, docs, ui};
use crate::text::select;

/// A press, a release or the wheel is input of the user: the recaps wait, a run of `tab` ends, and
/// the sequence of keys that waits drops (NAV-19).
fn input_of_mouse(app: &mut App, cmds: &mut Commands) {
    app.key_seq.update(key_seq::Msg::Drop, &app.keys);
    events::agent_msg(app, cmds, agent::Msg::recap_input());
    app.tab_run.update(TabMsg::End);
}

/// Mouse: drag selects inside one panel, release copies, the wheel scrolls the panel under it.
/// A program in a terminal that takes the mouse gets it first (TERM-43, TERM-44). The event
/// names the elements under the pointer; the core gets no place of the screen (MOUSE-7).
pub(super) fn mouse_in(app: &mut App, cmds: &mut Commands, p: Pointed) {
    if app.shown.agent.held {
        return;
    }
    if !matches!(p.kind, MouseEventKind::Moved) {
        input_of_mouse(app, cmds);
    }
    // The hover sees each move and each press first: a part that takes the mouse after this
    // leaves it no stale pause (NAV-14).
    match p.kind {
        MouseEventKind::Down(_) => super::code_nav::hover::pressed(app, cmds, &p),
        MouseEventKind::Moved => super::code_nav::hover::moved(app, cmds, &p),
        _ => {}
    }
    if overlay_mouse(app, cmds, &p) {
        return;
    }
    // The float takes the mouse: only what happens over it counts, and the drag and the release of
    // a selection that started in it (PANES-3, PANES-13).
    if app.shown.docs.float_open {
        if !p.on(&Target::Float) && !drags_on(app, &p) {
            return;
        }
    } else if terminal_mouse::mouse_to_program(app, cmds, &p) {
        return;
    } else if let Some(n) = app.shown.agent.full_screen {
        return terminal_mouse::mouse_cli(app, cmds, n, &p);
    }
    match p.kind {
        MouseEventKind::Down(MouseButton::Left)
            if jumps::click_back(app, cmds, &p) || start_drag(app, cmds, &p) => {}
        MouseEventKind::Down(MouseButton::Left) => {
            click(app, cmds, &p);
            pointer::pointer_msg(app, cmds, PointerMsg::Hold(p.mods));
        }
        // A drag moves a pane edge in the grab, else the selection (PANES-10).
        MouseEventKind::Drag(MouseButton::Left) => selection::drag_selection(app, cmds, &p),
        MouseEventKind::Up(MouseButton::Left) => selection::end_selection(app, cmds, p.mods),
        MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
            wheel(app, cmds, &p, p.kind == MouseEventKind::ScrollUp)
        }
        _ => {}
    }
}

/// A drag or the release of the left button while a selection grows: it goes on also off the
/// panel where it started (PANES-3, PANES-13).
fn drags_on(app: &App, p: &Pointed) -> bool {
    let left = [
        MouseEventKind::Drag(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ];
    left.contains(&p.kind) && app.pointer.dragging()
}

/// The rows that a turn of the wheel moves a window: one, up or down; none for another event.
fn wheel_rows(p: &Pointed) -> Option<isize> {
    [
        (MouseEventKind::ScrollUp, -1),
        (MouseEventKind::ScrollDown, 1),
    ]
    .into_iter()
    .find_map(|(kind, by)| (p.kind == kind).then_some(by))
}

pub fn pane_key(f: Focus) -> Option<&'static str> {
    match f {
        Focus::Tree => Some("tree"),
        Focus::Claude => Some("chat"),
        Focus::Delta => Some("delta"),
        Focus::Note => None,
    }
}

/// Change a pane width by `by` columns, from its width on the screen.
pub fn resize(app: &mut App, cmds: &mut Commands, pane: Focus, by: i32) {
    let Some(key) = pane_key(pane) else { return };
    let now = ui::layout(app, Pass::Front)
        .pane(pane)
        .map_or(40, |area| area.width);
    let w = (now as i32 + by).clamp(20, max_width(app, pane) as i32) as u16;
    app.state.widths.insert(key.into(), w);
    cmd::save_state(app, cmds);
}

/// The widest a pane can get: the note keeps 50 columns, the other panes keep theirs.
fn max_width(app: &App, pane: Focus) -> u16 {
    let lay = ui::layout(app, Pass::Front);
    let total: u16 = lay.panes().iter().map(|(_, r)| r.width).sum();
    let others: u16 = lay
        .panes()
        .iter()
        .filter(|(p, _)| *p != pane && *p != Focus::Note)
        .map(|(_, r)| r.width)
        .sum();
    let note = if lay.pane(Focus::Note).is_some() {
        50
    } else {
        0
    };
    total.saturating_sub(others + note).max(20)
}

/// A press on the edge between two panes, or one column beside it, starts a drag; returns true
/// when it did (PANES-10). The drag changes the width that the pane has now.
fn start_drag(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    let Some(right) = p.find(|t| {
        if let Target::Edge(pane) = t {
            Some(*pane)
        } else {
            None
        }
    }) else {
        return false;
    };
    let lay = ui::layout(app, Pass::Front);
    let Some(&[(left, lr), (_, rr)]) = lay.panes().windows(2).find(|w| w[1].0 == right) else {
        return false;
    };
    // The note fills the rest: resize the other pane of the edge.
    let grab = if right == Focus::Note {
        (left, lr.width, true)
    } else {
        (right, rr.width, false)
    };
    pointer::pointer_msg(app, cmds, PointerMsg::Grab(grab));
    true
}

/// The drag of the pane edge gives `pane` the width `w`, within its bounds.
pub(in crate::core) fn drag_to(app: &mut App, pane: Focus, w: i32) {
    let Some(key) = pane_key(pane) else { return };
    let max = max_width(app, pane);
    app.state
        .widths
        .insert(key.into(), (w.max(0) as u16).clamp(20, max));
}

/// A press in a region of the screen: a selection starts, and a task, a row of the transcript, a
/// step or the reader takes the click.
fn press(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    let Some((region, at)) = p.region() else {
        return;
    };
    // The border of the hover covers the code: a press there is on the hover (NAV-14).
    if p.on(&Target::Hover) && region != Region::Hover {
        return;
    }
    // The selection is in the cells of its region, whose first cell is (0, 0) (MOUSE-2).
    pointer::pointer_msg(
        app,
        cmds,
        PointerMsg::Press(Some(Selection::start(
            region,
            Rect::new(0, 0, at.width, at.height),
            at.x,
            at.y,
        ))),
    );
    let (dx, dy) = (usize::from(at.x), usize::from(at.y));
    if region == Region::Note && tasks::click_task(app, cmds, dy, dx) {
        pointer::pointer_msg(app, cmds, PointerMsg::Clear);
        return work::interact(app, cmds, 1);
    }
    match region {
        Region::Panel if app.focus == Focus::Claude && app.shown.agent.pane_slot.is_none() => {
            transcript_mouse::click_rows(app, cmds, dy, usize::from(at.height), dx);
            steps::click_step(app, cmds);
        }
        // A press in the hover starts a selection of its text (NAV-14).
        Region::Panel | Region::Hover => {}
        Region::Note if super::info::reads(app, Pass::Front) => place_reader(app, cmds, dy, dx),
        _ => work::interact(app, cmds, 1),
    }
}

/// A click in the note in read mode: the cursor goes to the char under the pointer, and the view
/// stays, so that the text under the pointer does not move (PANES-73).
fn place_reader(app: &mut App, cmds: &mut Commands, dy: usize, dx: usize) {
    work::interact(app, cmds, 1);
    let at = app.docs.read_scroll() + dy;
    if app_read::click_annotation(app, cmds, at) {
        return;
    }
    let row = app
        .docs
        .read_row_text(fit::shown_key(app, Pass::Front), at)
        .unwrap_or_default()
        .to_string();
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::read_press(at, select::col_at(&row, dx)),
    );
    files_apply::docs_msg(app, cmds, docs::Msg::read_unselect());
}

/// The wheel scrolls the pane under the pointer; a drag in the transcript keeps its selection.
fn wheel(app: &mut App, cmds: &mut Commands, p: &Pointed, up: bool) {
    let n = pointer::scroll_lines(app, cmds);
    if super::code_nav::hover::wheel(app, cmds, p, up, n) {
        return;
    }
    if transcript_mouse::wheel_drag(app, cmds, up, n) {
        return;
    }
    pointer::pointer_msg(app, cmds, PointerMsg::Clear);
    if p.find(|t| matches!(t, Target::TreeRow(_)).then_some(()))
        .is_some()
    {
        super::tree::scroll(app, cmds, up, n);
        return;
    }
    match p.region().map(|(r, _)| r) {
        // The wheel over a terminal in the chat pane scrolls through the lines that left it.
        Some(Region::Panel) if app.shown.agent.pane_slot.is_some() => {
            let n = app.shown.agent.pane_slot.unwrap_or_default();
            events::agent_msg(app, cmds, agent::Msg::term_scroll(n, up));
        }
        Some(Region::Panel) => transcript_mouse::wheel_rows(app, cmds, up, n),
        Some(Region::Delta) => {
            delta::scroll(app, cmds, up, n);
        }
        // Write mode: by the rows of the screen, as the keys move (PANES-14, BUDGET-1).
        Some(Region::Note) if app.shown.docs.writing => {
            write_rows::move_rows(app, cmds, if up { -(n as isize) } else { n as isize });
        }
        Some(Region::Note) => app_read::wheel(app, cmds, up, n),
        Some(Region::Hover) | None => {}
    }
}

#[path = "mouse_buttons.rs"]
mod buttons;

#[path = "mouse_clicks.rs"]
mod clicks;
use clicks::{click, overlay_mouse};
