//! A rectangle: the smallest component of the demo (chapter 7 of the zendo book). It moves away
//! from a click and takes a new color. It does not know the other rectangles, how many they are,
//! or their order: it asks its parent to put it at the bottom with `Out::Sink` (COMP-2, COMP-3).

mod view;

pub use view::view;

use ratatui::layout::{Position, Rect};

use crate::tea_demo::core::rng::{Rng, Seed};

const HUES: u8 = 8;
/// The free cells between the point of a click and the tile that moved away from it.
const GAP: i32 = 5;

/// The name that the parent gives a tile. Which names exist is a rule of the parent (COMP-9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileId(pub u8);

/// An index into the palette of the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hue(u8);

impl Hue {
    pub fn new(hue: u8) -> Option<Self> {
        (hue < HUES).then_some(Self(hue))
    }

    pub fn random(rng: &mut Rng) -> Self {
        Self(u8::try_from(rng.below(u64::from(HUES))).expect("below HUES"))
    }

    pub fn get(self) -> u8 {
        self.0
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Msg {
    /// `at` is the position inside the tile: the core gets no screen coordinates (MOUSE-7).
    Clicked { at: Position },
}

/// What the parent learns (COMP-3).
#[derive(Debug, PartialEq, Eq)]
pub enum Out {
    /// The tile answered a click: it goes to the bottom of the tiles (TEA-4).
    Sink,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tile {
    id: TileId,
    area: Rect,
    hue: Hue,
    /// The colors of this tile come from its own numbers, so that a tile needs no neighbor.
    rng: Rng,
}

impl Tile {
    /// The numbers of the tile follow from the seed of the board and the id (MSG-4).
    pub fn new(id: TileId, area: Rect, hue: Hue, seed: Seed) -> Self {
        let rng = Rng::new(Seed(seed.0.wrapping_add(u64::from(id.0) + 1)));
        Self { id, area, hue, rng }
    }

    pub fn id(&self) -> TileId {
        self.id
    }

    pub fn area(&self) -> Rect {
        self.area
    }

    pub fn hue(&self) -> Hue {
        self.hue
    }

    /// TEA-3, TEA-4, TEA-9: the tile moves away from the click if it has room, and always takes
    /// a different color.
    pub fn update(&mut self, msg: Msg, field: Rect) -> Vec<Out> {
        let Msg::Clicked { at } = msg;
        let click = Position::new(self.area.x + at.x, self.area.y + at.y);
        if let Some(area) = nudge(self.area, click, field) {
            self.area = area;
        }
        let step = 1 + u8::try_from(self.rng.below(u64::from(HUES - 1))).expect("below HUES");
        self.hue = Hue((self.hue.0 + step) % HUES);
        vec![Out::Sink]
    }
}

/// The place of `tile` after a click at `click`: the smallest shift along one axis that leaves
/// `GAP` free cells between the click and the tile, inside `field`. A tie goes up, right, down,
/// left, in this order. `None` when no direction has room.
fn nudge(tile: Rect, click: Position, field: Rect) -> Option<Rect> {
    let (x, y) = (i32::from(tile.x), i32::from(tile.y));
    let (w, h) = (i32::from(tile.width), i32::from(tile.height));
    let (cx, cy) = (i32::from(click.x), i32::from(click.y));
    let up = (x, cy - GAP - h);
    let right = (cx + GAP + 1, y);
    let down = (x, cy + GAP + 1);
    let left = (cx - GAP - w, y);
    [up, right, down, left]
        .into_iter()
        .filter_map(|(nx, ny)| {
            let moved = Rect::new(
                u16::try_from(nx).ok()?,
                u16::try_from(ny).ok()?,
                tile.width,
                tile.height,
            );
            (field.intersection(moved) == moved).then_some((moved, (nx - x).abs() + (ny - y).abs()))
        })
        .min_by_key(|&(_, shift)| shift)
        .map(|(moved, _)| moved)
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
