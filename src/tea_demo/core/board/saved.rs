//! The saved part of the model as text: the seed and the tiles from the bottom up (TEA-7). Only
//! the board knows this form; the store keeps the text and its hash, and never looks inside.

use ratatui::layout::Rect;
use serde::{Deserialize, Serialize};

use super::tile::{Hue, Tile};
use super::{TILES, TileId, Tiles};
use crate::tea_demo::core::rng::Seed;

/// A state that a text of the state file gave: it keeps the rules of the board.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    pub(super) seed: Seed,
    pub(super) tiles: Tiles,
}

/// The state of a board that has tiles, ready to become text. It copies no tile.
#[derive(Clone, Copy, Debug)]
pub struct Snapshot<'b> {
    pub(super) seed: Seed,
    pub(super) tiles: &'b Tiles,
}

/// TOML has no unsigned 64-bit integer, so the seed is hex text.
#[derive(Serialize, Deserialize)]
struct File {
    seed: String,
    tile: Vec<Row>,
}

#[derive(Serialize, Deserialize)]
struct Row {
    id: u8,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
    hue: u8,
}

impl Saved {
    pub fn parse(text: &str) -> Result<Self, String> {
        let file: File = toml::from_str(text).map_err(|e| e.message().to_owned())?;
        let seed = u64::from_str_radix(&file.seed, 16).map_err(|e| format!("seed: {e}"))?;
        let seed = Seed(seed);
        let tiles: Vec<Tile> = file
            .tile
            .into_iter()
            .map(|row| tile(row, seed))
            .collect::<Result<_, _>>()?;
        let tiles: Tiles = tiles
            .try_into()
            .map_err(|t: Vec<Tile>| format!("needs {TILES} tiles, has {}", t.len()))?;
        if (1..tiles.len()).any(|i| tiles[..i].iter().any(|t| t.id() == tiles[i].id())) {
            return Err("each tile id comes once".to_owned());
        }
        Ok(Self { seed, tiles })
    }
}

impl Snapshot<'_> {
    pub fn text(&self) -> String {
        let tile = self
            .tiles
            .iter()
            .map(|t| {
                let area = t.area();
                Row {
                    id: t.id().0,
                    x: area.x,
                    y: area.y,
                    width: area.width,
                    height: area.height,
                    hue: t.hue().get(),
                }
            })
            .collect();
        let file = File {
            seed: format!("{:016x}", self.seed.0),
            tile,
        };
        toml::to_string(&file).expect("plain strings and integers always serialize")
    }
}

/// The number of the tiles is a rule of the board, so the board checks their names (COMP-9).
fn tile(row: Row, seed: Seed) -> Result<Tile, String> {
    if usize::from(row.id) >= TILES {
        return Err(format!("tile id {} is not below {TILES}", row.id));
    }
    let hue = Hue::new(row.hue)
        .ok_or_else(|| format!("tile {}: hue {} is not valid", row.id, row.hue))?;
    Ok(Tile::new(
        TileId(row.id),
        Rect::new(row.x, row.y, row.width, row.height),
        hue,
        seed,
    ))
}
