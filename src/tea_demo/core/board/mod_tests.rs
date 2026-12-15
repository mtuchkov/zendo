//! The board alone, with no other component (COMP-4).

use ratatui::layout::{Position, Rect};

use super::test_board::{saved, text};
use super::{Board, Cmd, Msg, Out, Saved, Tile, TileId, areas, fits, scatter, tile, view};
use crate::tea_demo::core::latest::Ticket;
use crate::tea_demo::core::rng::{Rng, Seed};
use crate::tea_demo::core::sizes::sides;
use crate::tea_demo::core::ui::Ui;

const FIELD: Rect = Rect::new(0, 0, 200, 99);

fn ticket_of(cmds: &[Cmd]) -> Ticket {
    match cmds.last() {
        Some(Cmd::NewSeed(ticket)) => *ticket,
        other => panic!("a request for a seed: {other:?}"),
    }
}

fn seeded(seed: u64) -> Board {
    let mut board = Board::default();
    let (cmds, outs) = board.update(Msg::NewSeed, FIELD);
    assert_eq!(outs, vec![Out::SeedAsked]);
    let (_, outs) = board.update(
        Msg::Seeded {
            ticket: ticket_of(&cmds),
            seed: Seed(seed),
        },
        FIELD,
    );
    assert_eq!(outs, vec![Out::Changed]);
    board
}

fn tiles(board: &Board) -> [Tile; 4] {
    board.tiles().cloned().expect("tiles")
}

fn click(id: TileId) -> Msg {
    Msg::Tile {
        id,
        msg: tile::Msg::Clicked {
            at: Position::new(1, 1),
        },
    }
}

#[test]
fn a_new_seed_draws_new_rectangles() {
    // TEA-8, TEA-5, MSG-4: the same seed gives the same tiles.
    let board = seeded(1);
    assert_eq!(board.seed(), Some(Seed(1)));
    assert_ne!(tiles(&board), tiles(&seeded(2)));
    assert_eq!(tiles(&board), tiles(&seeded(1)));
}

#[test]
fn a_click_recolors_and_sinks_the_tile() {
    // TEA-4, COMP-9: the board holds the order of its tiles; the clicked tile is first from the
    // bottom, with another hue, and the others keep their order.
    let mut board = seeded(5);
    let before = tiles(&board);
    let top = before[3].clone();
    assert_eq!(
        board.update(click(top.id()), FIELD),
        (vec![], vec![Out::Changed])
    );
    let after = tiles(&board);
    assert_eq!(after[0].id(), top.id());
    assert_ne!(after[0].hue(), top.hue());
    assert_ne!(after[0].area(), top.area());
    assert_eq!(after[1..], before[..3]);
}

#[test]
fn a_click_on_a_tile_that_is_not_there_changes_nothing() {
    // COMP-9: the board knows which tiles exist.
    let mut board = seeded(5);
    let before = tiles(&board);
    assert_eq!(board.update(click(TileId(9)), FIELD), (vec![], vec![]));
    assert_eq!(tiles(&board), before);
}

#[test]
fn only_a_seed_of_the_user_is_reported() {
    // COMP-3, TEA-12: the parent learns that the user asked; a seed that the parent asks for is
    // no news for it.
    let mut board = Board::default();
    let (cmds, outs) = board.update(Msg::Reseed, FIELD);
    assert!(matches!(cmds[..], [Cmd::NewSeed(_)]), "{cmds:?}");
    assert_eq!(outs, vec![]);
}

#[test]
fn a_second_seed_request_cancels_the_first() {
    // TICKET-6, TEA-8
    let mut board = seeded(1);
    let (first, _) = board.update(Msg::NewSeed, FIELD);
    let (second, _) = board.update(Msg::NewSeed, FIELD);
    let old = ticket_of(&first);
    assert!(
        matches!(second[..], [Cmd::Cancel(cancelled), Cmd::NewSeed(new)] if cancelled == old && new != old),
        "{second:?}"
    );
}

#[test]
fn an_old_seed_is_discarded() {
    // TICKET-5, TICKET-3: an answer that comes after the cancel changes nothing.
    let mut board = seeded(1);
    let (first, _) = board.update(Msg::NewSeed, FIELD);
    board.update(Msg::NewSeed, FIELD);
    let before = tiles(&board);
    assert_eq!(
        board.update(
            Msg::Seeded {
                ticket: ticket_of(&first),
                seed: Seed(9)
            },
            FIELD
        ),
        (vec![], vec![])
    );
    assert_eq!(tiles(&board), before);
}

#[test]
fn a_resize_that_breaks_the_rules_regenerates() {
    // TEA-10: a field that cuts a tile gives the tiles of the same seed again.
    let mut board = seeded(3);
    assert_eq!(
        board.update(Msg::Fit, FIELD),
        (vec![], vec![]),
        "the tiles fit, nothing changes"
    );
    let small = Rect::new(0, 0, 90, 45);
    assert_eq!(board.update(Msg::Fit, small), (vec![], vec![Out::Changed]));
    assert!(
        tiles(&board)
            .iter()
            .all(|t| small.intersection(t.area()) == t.area()
                && t.area().width <= 11
                && t.area().height == 5)
    );
    assert_eq!(board.seed(), Some(Seed(3)));
}

#[test]
fn tiles_wait_while_the_screen_is_too_small() {
    // TEA-6: nobody sees them, so they stay.
    let mut board = seeded(3);
    let before = tiles(&board);
    assert_eq!(
        board.update(Msg::Fit, Rect::new(0, 0, 60, 40)),
        (vec![], vec![])
    );
    assert_eq!(tiles(&board), before);
}

#[test]
fn a_seed_on_a_small_screen_makes_its_tiles_later() {
    // TEA-5, TEA-7: a board without tiles has nothing to save; the tiles come when the field grows.
    let mut board = Board::default();
    let small = Rect::new(0, 0, 60, 40);
    let (cmds, _) = board.update(Msg::NewSeed, small);
    let (_, outs) = board.update(
        Msg::Seeded {
            ticket: ticket_of(&cmds),
            seed: Seed(4),
        },
        small,
    );
    assert_eq!(outs, vec![]);
    assert!(board.snapshot().is_none());
    assert_eq!(board.update(Msg::Fit, FIELD), (vec![], vec![Out::Changed]));
    assert_eq!(tiles(&board), tiles(&seeded(4)));
}

#[test]
fn the_saved_state_round_trips() {
    // TEA-7: the text of a board gives the same board again.
    let mut board = Board::default();
    assert_eq!(
        board.update(Msg::Restore(saved(u64::MAX)), FIELD),
        (vec![], vec![])
    );
    let written = board.snapshot().expect("a board with tiles").text();
    assert_eq!(written, text(&saved(u64::MAX)));
    assert_eq!(Saved::parse(&written), Ok(saved(u64::MAX)));
}

#[test]
fn a_text_that_breaks_a_rule_of_the_board_is_not_a_state() {
    // TEA-12, COMP-9: four tiles, each name once, each name and color in its range.
    let good = text(&saved(1));
    assert!(Saved::parse("seed = 3").is_err());
    assert!(
        Saved::parse(&good.replace("id = 3", "id = 2")).is_err(),
        "a name twice"
    );
    assert!(
        Saved::parse(&good.replace("id = 3", "id = 4")).is_err(),
        "a fifth name"
    );
    assert!(
        Saved::parse(&good.replace("hue = 3", "hue = 8")).is_err(),
        "a color that is not in the palette"
    );
}

#[test]
fn a_restore_makes_the_waiting_seed_old() {
    // TICKET-2, TICKET-6: the saved state comes with a ticket of its own; the request that waited
    // is cancelled, and its answer changes nothing.
    let mut board = Board::default();
    let (cmds, _) = board.update(Msg::NewSeed, FIELD);
    let asked = ticket_of(&cmds);
    assert_eq!(
        board.update(Msg::Restore(saved(4)), FIELD),
        (vec![Cmd::Cancel(asked)], vec![])
    );
    assert!(!board.is_seeding());
    assert_eq!(
        board.update(
            Msg::Seeded {
                ticket: asked,
                seed: Seed(9)
            },
            FIELD
        ),
        (vec![], vec![])
    );
    assert_eq!(board.seed(), Some(Seed(4)));
    assert_eq!(tiles(&board), saved(4).tiles);
}

#[test]
fn a_restore_that_breaks_the_rules_of_the_field_regenerates() {
    // TEA-10: the saved tiles are from a larger field, so the board shows the tiles of the seed
    // for this field. It reports no change: the saved state is as it was.
    let mut board = Board::default();
    let small = Rect::new(0, 0, 90, 45);
    assert_eq!(
        board.update(Msg::Restore(saved(4)), small),
        (vec![], vec![])
    );
    assert!(tiles(&board).iter().all(|t| fits(t.area(), small)));
    assert_eq!(board.seed(), Some(Seed(4)));
}

#[test]
fn scattered_tiles_fit_the_field() {
    // TEA-5
    let mut rng = Rng::new(Seed(3));
    let range = sides(FIELD).unwrap();
    assert!((0..500).all(|_| fits(scatter(&mut rng, FIELD, &range), FIELD)));
}

#[test]
fn the_board_draws_with_its_own_messages() {
    // COMP-4, COMP-5, MOUSE-3: the view of the board needs no parent. Its hits are messages of
    // the board, in the order of drawing, and the click of a tile has the name of the tile.
    let mut board = Board::default();
    board.update(Msg::Restore(saved(1)), FIELD);
    let layout = areas(FIELD);
    let mut ui = Ui::new(FIELD);
    view(&board, &layout, &mut ui);
    let [button, .., top] = &ui.hits[..] else {
        panic!("the button and the tiles")
    };
    assert_eq!(ui.hits.len(), 5);
    assert_eq!(
        (button.area, (button.click)(Position::ORIGIN)),
        (layout.button, Msg::NewSeed)
    );
    let at = Position::new(2, 1);
    assert_eq!(
        (top.area, (top.click)(at)),
        (
            Rect::new(56, 20, 12, 6),
            Msg::Tile {
                id: TileId(3),
                msg: tile::Msg::Clicked { at }
            }
        )
    );
}

#[test]
fn a_board_without_tiles_draws_only_its_button() {
    // TEA-8, VIEW-3: before the first seed comes, the field shows the button alone.
    let mut ui = Ui::new(FIELD);
    view(&Board::default(), &areas(FIELD), &mut ui);
    assert_eq!(ui.hits.len(), 1);
}
