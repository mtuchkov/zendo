//! The keys and the mouse of the list of places over the note pane (NAV-6): up and down, a page,
//! the first and the last select; `enter` or a click opens; `esc` or a click off the list closes.
use super::*;

/// The places that a page of the list moves: the rows of the list on the screen.
fn page(app: &App) -> isize {
    let lay = crate::core::ui::layout(app, Pass::Front);
    let rows = lay.layers.iter().find(|l| l.overlay == Overlay::Places).map_or(1, |l| l.area.height.saturating_sub(2));
    isize::from(rows.max(1) as i16)
}

/// A key in the list: the list keys of `[list]` select and open, the page keys and the keys of the
/// top and the bottom of `[read]` move by a page or to an end, `esc` closes (NAV-6).
pub(crate) fn key_places(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    use crate::keys::{ListAct, ReadAct};
    let by = match (app.keys.get::<ListAct>(&k), app.keys.get::<ReadAct>(&k)) {
        (Some(ListAct::Open), _) => return pick(app, cmds, app.nav.list().map_or(0, |l| l.selected)),
        (Some(ListAct::Down), _) => 1,
        (Some(ListAct::Up), _) => -1,
        (_, Some(ReadAct::PageDown)) => page(app),
        (_, Some(ReadAct::PageUp)) => -page(app),
        (_, Some(ReadAct::Bottom)) => isize::MAX / 4,
        (_, Some(ReadAct::Top)) => -(isize::MAX / 4),
        _ if k.code == KeyCode::Esc => return drop(app.nav.update(NavMsg::Close)),
        _ => return,
    };
    app.nav.update(NavMsg::Step(by));
}

/// The mouse over the list: the wheel moves the selection by the rows of a turn, as in the other
/// panes; a click on a row opens its place, a click off the list closes it (NAV-6, MOUSE-5).
pub(crate) fn mouse_places(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    let down = p.kind == MouseEventKind::Down(MouseButton::Left);
    let row = p.find(|t| if let Target::PlaceRow(i) = t { Some(*i) } else { None });
    if matches!(p.kind, MouseEventKind::ScrollUp | MouseEventKind::ScrollDown) {
        let n = app.pointer.scroll_step(app.now.instant) as isize;
        app.pointer.update(PointerMsg::Scrolled(app.now.instant));
        app.nav.update(NavMsg::Step(if p.kind == MouseEventKind::ScrollUp { -n } else { n }));
        return;
    }
    match row {
        Some(i) if down => pick(app, cmds, i),
        None if down && !p.on(&Target::Layer(Overlay::Places)) => drop(app.nav.update(NavMsg::Close)),
        _ => {}
    }
}

/// The list closes and its place `i` opens.
fn pick(app: &mut App, cmds: &mut Commands, i: usize) {
    if let NavOut::Chosen(Some(place)) = app.nav.update(NavMsg::Take(i)) {
        open(app, cmds, place);
    }
}
