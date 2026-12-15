//! The board: four tiles on a field, and the button that asks for a new seed (chapter 7 of the
//! zendo book). It is the parent of the tiles: it gives each tile its messages, and it alone
//! knows their number and their order (COMP-7, COMP-9).

mod layout;
mod saved;
/// Saved states for the tests of the board and of its parent.
#[cfg(test)]
pub mod test_board;
pub mod tile;
mod view;

pub use layout::{Areas, areas};
pub use saved::{Saved, Snapshot};
pub use tile::TileId;
pub use view::view;

use ratatui::layout::Rect;

use crate::tea_demo::core::latest::{Latest, Ticket};
use crate::tea_demo::core::rng::{Rng, Seed};
use crate::tea_demo::core::sizes::{Sides, sides};
use std::array::from_fn;
use tile::{Hue, Tile};

const TILES: usize = 4;

/// From the bottom to the top.
type Tiles = [Tile; TILES];

#[derive(Debug, PartialEq, Eq)]
pub enum Msg {
    /// A message of one tile, with its address (COMP-5).
    Tile { id: TileId, msg: tile::Msg },
    /// The user asked for a new seed.
    NewSeed,
    /// The answer to a request for a seed.
    Seeded { ticket: Ticket, seed: Seed },
    /// The parent asks for a seed that the user did not ask for.
    Reseed,
    /// The saved state is the state of the board now.
    Restore(Saved),
    /// The field has a new size.
    Fit,
}

impl Msg {
    /// The type of the message, for the records of the time budget (BUDGET-3).
    pub fn kind(&self) -> &'static str {
        match self {
            Msg::Tile { .. } => "Board::Tile",
            Msg::NewSeed => "Board::NewSeed",
            Msg::Seeded { .. } => "Board::Seeded",
            Msg::Reseed => "Board::Reseed",
            Msg::Restore(_) => "Board::Restore",
            Msg::Fit => "Board::Fit",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Cmd {
    NewSeed(Ticket),
    Cancel(Ticket),
}

/// What the parent learns (COMP-3).
#[derive(Debug, PartialEq, Eq)]
pub enum Out {
    /// The tiles changed, so the saved state is old.
    Changed,
    /// The user asked for a new seed.
    SeedAsked,
}

/// A seed and the tiles that it gave. The clicks of the user edit the tiles, so they live with
/// their seed: the types hold no tiles without a seed (MODEL-6, TICKET-12).
#[derive(Debug)]
struct Seeded {
    seed: Seed,
    /// `None` while the field is too small for the tiles of the seed.
    tiles: Option<Tiles>,
}

#[derive(Debug)]
pub struct Board {
    /// `None` until the saved state or the first seed comes. Each seed comes as the answer to a
    /// ticket, so an old answer never takes the place of a newer seed (TICKET-2).
    seeded: Latest<Option<Seeded>>,
}

impl Default for Board {
    fn default() -> Self {
        Self {
            seeded: Latest::new(None),
        }
    }
}

impl Board {
    pub fn seed(&self) -> Option<Seed> {
        self.seeded.value().as_ref().map(|seeded| seeded.seed)
    }

    pub fn is_seeding(&self) -> bool {
        self.seeded.is_waiting()
    }

    fn tiles(&self) -> Option<&Tiles> {
        self.seeded.value().as_ref()?.tiles.as_ref()
    }

    /// The state to save, while the board has tiles (TEA-7).
    pub fn snapshot(&self) -> Option<Snapshot<'_>> {
        Some(Snapshot {
            seed: self.seed()?,
            tiles: self.tiles()?,
        })
    }

    /// `field` comes from the layout of the parent (LAYOUT-2).
    pub fn update(&mut self, msg: Msg, field: Rect) -> (Vec<Cmd>, Vec<Out>) {
        match msg {
            Msg::Tile { id, msg } => (Vec::new(), self.update_tile(id, msg, field)),
            Msg::NewSeed => (self.ask(), vec![Out::SeedAsked]),
            Msg::Reseed => (self.ask(), Vec::new()),
            Msg::Seeded { ticket, seed } => {
                let fresh = self.seeded.resolve(
                    ticket,
                    Some(Seeded {
                        seed,
                        tiles: generate(seed, field),
                    }),
                );
                (Vec::new(), if fresh { self.changed() } else { Vec::new() })
            }
            Msg::Restore(saved) => self.restore(saved, field),
            Msg::Fit => (Vec::new(), self.fit(field)),
        }
    }

    /// Asks for a new seed; a request that still waits is cancelled (TICKET-6).
    fn ask(&mut self) -> Vec<Cmd> {
        let (ticket, old) = self.seeded.start();
        old.map(Cmd::Cancel)
            .into_iter()
            .chain([Cmd::NewSeed(ticket)])
            .collect()
    }

    /// The saved state is a second source of the seed. It takes a ticket of its own and answers
    /// it at once: a request that still waits is then old, as after each newer request, and
    /// `resolve` stays the only writer of the seed (TICKET-2, TICKET-6).
    ///
    /// If the saved tiles break the rules of this field, the board shows the tiles of the seed
    /// (TEA-10). That is how this screen shows the saved state, and no change of it: the board
    /// reports nothing, so a second demo on a screen of a different shape gets no file to answer.
    fn restore(&mut self, saved: Saved, field: Rect) -> (Vec<Cmd>, Vec<Out>) {
        let (ticket, old) = self.seeded.start();
        self.seeded.resolve(
            ticket,
            Some(Seeded {
                seed: saved.seed,
                tiles: Some(saved.tiles),
            }),
        );
        self.fit(field);
        (old.map(Cmd::Cancel).into_iter().collect(), Vec::new())
    }

    /// New tiles from the same seed when a tile breaks the rules of the field (TEA-10). While
    /// the field is too small, the tiles wait, because nobody sees them (TEA-6).
    fn fit(&mut self, field: Rect) -> Vec<Out> {
        let Some(seeded) = self.seeded.edit() else {
            return Vec::new();
        };
        let waits = sides(field).is_none();
        if waits
            || seeded
                .tiles
                .as_ref()
                .is_some_and(|tiles| tiles.iter().all(|t| fits(t.area(), field)))
        {
            return Vec::new();
        }
        seeded.tiles = generate(seeded.seed, field);
        self.changed()
    }

    /// One change to report for tiles that are new.
    fn changed(&self) -> Vec<Out> {
        self.tiles().map(|_| Out::Changed).into_iter().collect()
    }

    /// The tile answers the click, and the board puts it where it asks to be (TEA-4).
    fn update_tile(&mut self, id: TileId, msg: tile::Msg, field: Rect) -> Vec<Out> {
        let Some(tiles) = self
            .seeded
            .edit()
            .as_mut()
            .and_then(|seeded| seeded.tiles.as_mut())
        else {
            return Vec::new();
        };
        let Some(index) = tiles.iter().position(|t| t.id() == id) else {
            return Vec::new();
        };
        for out in tiles[index].update(msg, field) {
            match out {
                tile::Out::Sink => tiles[..=index].rotate_right(1),
            }
        }
        vec![Out::Changed]
    }
}

/// The tiles of `seed`. A field that is too small gives no tiles now; `fit` makes them when the
/// field grows.
fn generate(seed: Seed, field: Rect) -> Option<Tiles> {
    let rng = &mut Rng::new(seed);
    sides(field).map(|sides| {
        from_fn(|index| {
            let id = TileId(u8::try_from(index).expect("below TILES"));
            Tile::new(id, scatter(rng, field, &sides), Hue::random(rng), seed)
        })
    })
}

/// A tile is inside the field, and its sides are allowed for this field (TEA-5, TEA-10).
fn fits(area: Rect, field: Rect) -> bool {
    let size_ok = sides(field)
        .is_some_and(|s| s.width.contains(&area.width) && s.height.contains(&area.height));
    field.intersection(area) == area && size_ok
}

/// A size and a place for a new tile, from the numbers of the seed.
fn scatter(rng: &mut Rng, field: Rect, sides: &Sides) -> Rect {
    let width = rng.within(sides.width.clone());
    let height = rng.within(sides.height.clone());
    let x = field.x + rng.within(0..=field.width - width);
    let y = field.y + rng.within(0..=field.height - height);
    Rect::new(x, y, width, height)
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
