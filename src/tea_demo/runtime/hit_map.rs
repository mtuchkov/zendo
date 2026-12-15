//! The hit map: for each cell of the last frame, the element that was drawn last into it
//! (MOUSE-4). A click becomes the message of that element (MOUSE-1).

use ratatui::layout::{Position, Rect};

use crate::tea_demo::core::{Hit, Msg};

pub struct HitMap {
    area: Rect,
    cells: Vec<Option<usize>>,
    hits: Vec<Hit<Msg>>,
}

impl HitMap {
    pub fn new(area: Rect, hits: Vec<Hit<Msg>>) -> Self {
        let mut map = Self {
            area,
            cells: vec![None; usize::from(area.width) * usize::from(area.height)],
            hits: Vec::new(),
        };
        for (index, hit) in hits.iter().enumerate() {
            for cell in hit.area.intersection(area).positions() {
                let at = map.index(cell);
                map.cells[at] = Some(index);
            }
        }
        map.hits = hits;
        map
    }

    fn index(&self, at: Position) -> usize {
        usize::from(at.y - self.area.y) * usize::from(self.area.width)
            + usize::from(at.x - self.area.x)
    }

    /// The message of the element at `at`, with the position inside the element (MOUSE-6), or
    /// `None` where the frame has no element.
    pub fn click(&self, at: Position) -> Option<Msg> {
        if !self.area.contains(at) {
            return None;
        }
        let hit = &self.hits[self.cells[self.index(at)]?];
        Some((hit.click)(Position::new(
            at.x - hit.area.x,
            at.y - hit.area.y,
        )))
    }
}

impl Default for HitMap {
    fn default() -> Self {
        Self::new(Rect::ZERO, Vec::new())
    }
}

#[cfg(test)]
#[path = "hit_map_tests.rs"]
mod tests;
