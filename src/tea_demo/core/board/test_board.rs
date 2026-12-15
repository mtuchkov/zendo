//! Saved states for tests: four tiles in a row, each with its own color.

use ratatui::layout::Rect;

use super::tile::{Hue, Tile};
use super::{Saved, Snapshot, TileId};
use crate::tea_demo::core::rng::Seed;

pub fn saved(seed: u64) -> Saved {
    let tile = |i: u8| {
        Tile::new(
            TileId(i),
            Rect::new(20 + u16::from(i) * 12, 20, 12, 6),
            Hue::new(i).unwrap(),
            Seed(seed),
        )
    };
    Saved {
        seed: Seed(seed),
        tiles: [tile(0), tile(1), tile(2), tile(3)],
    }
}

/// `state` with the tile `id` at a new place.
pub fn moved(mut state: Saved, id: u8, area: Rect) -> Saved {
    let seed = state.seed;
    let tile = state
        .tiles
        .iter_mut()
        .find(|t| t.id() == TileId(id))
        .expect("a tile of the state");
    *tile = Tile::new(TileId(id), area, tile.hue(), seed);
    state
}

/// The text of a state, as the state file holds it.
pub fn text(state: &Saved) -> String {
    Snapshot {
        seed: state.seed,
        tiles: &state.tiles,
    }
    .text()
}

/// The names of the tiles of a text, from the bottom up.
pub fn order(text: &str) -> Vec<u8> {
    Saved::parse(text)
        .expect("a valid state")
        .tiles
        .iter()
        .map(|t| t.id().0)
        .collect()
}
