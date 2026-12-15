//! A tile alone, with no board and no other tile (COMP-4).

use ratatui::layout::{Position, Rect};

use super::{Hue, Msg, Out, Tile, TileId, nudge, view};
use crate::tea_demo::core::rng::Seed;
use crate::tea_demo::core::ui::Ui;

const FIELD: Rect = Rect::new(0, 0, 200, 99);

fn tile() -> Tile {
    Tile::new(
        TileId(0),
        Rect::new(40, 40, 12, 6),
        Hue::new(3).unwrap(),
        Seed(1),
    )
}

#[test]
fn a_click_moves_the_tile_and_changes_its_color() {
    // TEA-3, TEA-4: away from the click, another color, and the parent learns to sink it.
    let mut moved = tile();
    assert_eq!(
        moved.update(
            Msg::Clicked {
                at: Position::new(1, 1)
            },
            FIELD
        ),
        vec![Out::Sink]
    );
    assert_ne!(moved.area(), tile().area());
    assert_ne!(moved.hue(), tile().hue());
}

#[test]
fn a_tile_without_room_still_changes_its_color() {
    // TEA-9: it has no room to move, and TEA-4 still holds.
    let field = Rect::new(40, 40, 12, 6);
    let mut stuck = tile();
    assert_eq!(
        stuck.update(
            Msg::Clicked {
                at: Position::new(5, 3)
            },
            field
        ),
        vec![Out::Sink]
    );
    assert_eq!(stuck.area(), tile().area());
    assert_ne!(stuck.hue(), tile().hue());
}

#[test]
fn the_same_tile_and_seed_give_the_same_colors() {
    // MSG-4
    let colors = || {
        let mut t = tile();
        (0..5)
            .map(|_| {
                t.update(
                    Msg::Clicked {
                        at: Position::new(1, 1),
                    },
                    FIELD,
                );
                t.hue()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(colors(), colors());
}

/// The move rule alone, on a field of 200 x 100.
const ROOM: Rect = Rect::new(0, 0, 200, 100);

#[test]
fn a_click_moves_the_tile_away() {
    // TEA-3: tile 12 x 10 at (40, 40). A click at (42, 41): up needs 14, right 8, down 7, left 15.
    let tile = Rect::new(40, 40, 12, 10);
    let moved = nudge(tile, Position::new(42, 41), ROOM).unwrap();
    assert_eq!(moved, Rect::new(40, 47, 12, 10));
    assert_eq!(
        moved.y - 41 - 1,
        5,
        "5 free cells between the click and the tile"
    );
    // A click near the right edge: up 10, right 16, down 11, left 7.
    assert_eq!(
        nudge(tile, Position::new(50, 45), ROOM),
        Some(Rect::new(33, 40, 12, 10))
    );
}

#[test]
fn a_tie_prefers_up_then_right_then_down_then_left() {
    // TEA-3: from the center of an 11 x 11 tile, each direction needs a shift of 11.
    let tile = Rect::new(40, 40, 11, 11);
    let center = Position::new(45, 45);
    assert_eq!(nudge(tile, center, ROOM), Some(Rect::new(40, 29, 11, 11)));
    // Without room above, right wins over down and left.
    let high = Rect::new(40, 0, 11, 11);
    assert_eq!(
        nudge(high, Position::new(45, 5), ROOM),
        Some(Rect::new(51, 0, 11, 11))
    );
}

#[test]
fn a_direction_that_leaves_the_field_is_skipped() {
    // TEA-3: down would be the smallest, but it leaves the field.
    let tile = Rect::new(40, 88, 12, 10);
    let moved = nudge(tile, Position::new(42, 89), ROOM).unwrap();
    assert_eq!(
        moved,
        Rect::new(48, 88, 12, 10),
        "right (8) instead of down (7, out of the field)"
    );
}

#[test]
fn a_tile_with_no_room_stays() {
    // TEA-9: a tile as large as the field has no place to go.
    let field = Rect::new(0, 0, 12, 12);
    assert_eq!(
        nudge(Rect::new(0, 0, 12, 12), Position::new(5, 5), field),
        None
    );
}

#[test]
fn the_tile_draws_itself_and_names_its_click() {
    // COMP-4, MOUSE-6, VIEW-12: the view of a tile needs no board. It writes each cell of its
    // area, so nothing of a lower layer shows through, and its click holds the place inside it.
    let mut ui = Ui::new(FIELD);
    for at in tile().area().positions() {
        ui.buffer[at].set_symbol("x");
    }
    view(&tile(), &mut ui);
    let inside: String = Rect::new(41, 41, 10, 4)
        .positions()
        .map(|at| ui.buffer[at].symbol().to_owned())
        .collect();
    assert_eq!(inside.trim(), "", "a lower layer shows through the tile");
    let title: String = (40..52)
        .map(|x| ui.buffer[(x, 40)].symbol().to_owned())
        .collect();
    assert!(title.contains(" 1 "), "{title}");
    let [hit] = &ui.hits[..] else {
        panic!("one element takes the clicks")
    };
    let at = Position::new(3, 2);
    assert_eq!(
        (hit.area, (hit.click)(at)),
        (tile().area(), Msg::Clicked { at })
    );
}
