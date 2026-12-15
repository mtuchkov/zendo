//! The layout gives all the geometry of the screen (LAYOUT-1, LAYOUT-2, LAYOUT-5).

use ratatui::layout::{Position, Rect, Size};

use super::{Layer, Layout, layout};
use crate::tea_demo::core::app::test_model::{BIG, conflicted, started};
use crate::tea_demo::core::app::{Msg, view};
use crate::tea_demo::core::board;
use crate::tea_demo::core::conflict_dialog::{self, Choice};

#[test]
fn the_layout_has_a_layer_for_each_overlay() {
    // LAYOUT-5, LAYOUT-6: the panels, then one layer for each overlay; the overlay does not move
    // the panels.
    let (
        Layout::Fits {
            board,
            status,
            overlays,
        },
        Layout::Fits {
            board: board2,
            status: status2,
            overlays: overlays2,
        },
    ) = (layout(&started(BIG, 1, 1)), layout(&conflicted()))
    else {
        panic!("a big screen fits")
    };
    assert_eq!((board, status), (board2, status2));
    assert_eq!(board.field, Rect::new(0, 0, 200, 99));
    assert_eq!(status, Rect::new(0, 99, 200, 1));
    assert!(overlays.is_empty());
    let [Layer::Conflict(dialog)] = &overlays2[..] else {
        panic!("one layer: {overlays2:?}")
    };
    assert_eq!(
        dialog.veil,
        Rect::new(0, 0, 200, 100),
        "the background of a modal overlay is the whole screen"
    );
    assert!(
        dialog.frame.intersection(dialog.keep) == dialog.keep
            && dialog.frame.intersection(dialog.take) == dialog.take
    );
}

#[test]
fn the_clicks_land_where_the_layout_says() {
    // LAYOUT-2, MOUSE-1: the view draws its clickable elements in the areas of the layout.
    let model = conflicted();
    let Layout::Fits { overlays, .. } = layout(&model) else {
        panic!()
    };
    let [Layer::Conflict(dialog)] = &overlays[..] else {
        panic!()
    };
    let ui = view(&model);
    let hit = ui
        .hits
        .iter()
        .rev()
        .find(|h| h.area.contains(Position::new(dialog.keep.x, dialog.keep.y)))
        .unwrap();
    assert_eq!(hit.area, dialog.keep);
    assert_eq!(
        (hit.click)(Position::ORIGIN),
        Msg::Dialog(conflict_dialog::Msg::Choose(Choice::KeepMine))
    );

    let model = started(BIG, 1, 1);
    let Layout::Fits { board: areas, .. } = layout(&model) else {
        panic!()
    };
    let button = view(&model)
        .hits
        .into_iter()
        .find(|h| h.area == areas.button)
        .expect("the button takes a click");
    assert_eq!(
        (button.click)(Position::ORIGIN),
        Msg::Board(board::Msg::NewSeed)
    );
}

#[test]
fn a_small_screen_gives_only_the_notice() {
    // TEA-6
    let Layout::TooSmall { needed, notice, .. } = layout(&started(Size::new(100, 40), 1, 1)) else {
        panic!()
    };
    assert_eq!(needed, Size::new(80, 41));
    assert_eq!(notice.height, 2);
}
