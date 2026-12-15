//! The keys: the active panel gets them, through the keymap (KEYMAP-1 to KEYMAP-6).

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Size;

use super::active;
use crate::tea_demo::core::app::test_model::{BIG, conflicted, file, key, screen, started};
use crate::tea_demo::core::app::{Cmd, Msg, update};
use crate::tea_demo::core::board;
use crate::tea_demo::core::keymap::Panel;
use crate::tea_demo::core::store;

#[test]
fn a_key_goes_to_the_active_panel() {
    // KEYMAP-1, KEYMAP-2: `n` on the board asks for a seed; in the conflict it does nothing.
    let mut model = started(BIG, 1, 1);
    assert!(matches!(
        update(&mut model, key('n'))[..],
        [Cmd::Board(board::Cmd::NewSeed(_))]
    ));
    let mut model = conflicted();
    assert_eq!(update(&mut model, key('n')), vec![]);
}

#[test]
fn a_global_key_works_everywhere() {
    // KEYMAP-3: ctrl-c quits on the board, in the conflict and on the notice.
    let ctrl_c = || Msg::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
    for mut model in [
        started(BIG, 1, 1),
        conflicted(),
        started(Size::new(60, 40), 1, 1),
    ] {
        assert_eq!(update(&mut model, ctrl_c()), vec![Cmd::Quit]);
    }
}

#[test]
fn an_unknown_key_changes_nothing() {
    // KEYMAP-6
    let mut model = started(BIG, 1, 1);
    let before = screen(&model);
    assert_eq!(update(&mut model, key('x')), vec![]);
    assert_eq!(screen(&model), before);
}

#[test]
fn the_conflict_overlay_takes_the_keys() {
    // OVERLAY-2, OVERLAY-3, ACTIVE-1: the overlay is active until it closes.
    let mut model = conflicted();
    assert_eq!(model.overlays.len(), 1);
    assert_eq!(active(&model), Panel::Conflict);
    let cmds = update(&mut model, key('k'));
    assert!(matches!(cmds[..], [Cmd::Store(store::Cmd::Resolve { .. })]));
    update(&mut model, Msg::Store(store::Msg::Resolved(Ok(file(1, 9)))));
    assert!(model.overlays.is_empty());
    assert_eq!(active(&model), Panel::Board);
}

#[test]
fn a_conflict_survives_a_small_screen() {
    // TEA-6: the notice hides the conflict, and the conflict is back after the resize.
    let mut model = conflicted();
    update(&mut model, Msg::Resize(Size::new(60, 40)));
    assert_eq!(active(&model), Panel::Notice);
    assert_eq!(
        update(&mut model, key('k')),
        vec![],
        "the hidden dialog takes no key"
    );
    update(&mut model, Msg::Resize(BIG));
    assert_eq!(active(&model), Panel::Conflict);
}
