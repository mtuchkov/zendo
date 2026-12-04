//! The styled blocks of write mode of one document (DOC-7, DOC-26, BUDGET-1): a render keeps the
//! blocks that it used, and the blocks of earlier texts within a limit of rows, the ones used
//! longest ago out first; so an edit or a move of the cursor line renders again only the blocks
//! that changed, and a structure that comes back finds its blocks with no render.
use super::split::{Parse, render_live_blocks};
use super::themed::render_block;
use super::*;
use crate::core::ui::theme::Theme;
use std::rc::Rc;

/// The rows of the blocks of earlier renders that a store keeps, beyond the blocks of its last
/// render (DOC-26): a few hundred screens, some MB.
pub const SPARE_ROWS: usize = 16_384;

/// A rendered block, and the render that used it last.
type Entry = (Rc<(Rendered, Parse)>, u64);

/// The rendered blocks of write mode of one document, under the hash of their text, the state of
/// the parse at their start, their source line, the width and the theme.
#[derive(Default)]
pub struct BlockStore {
    blocks: HashMap<u64, Entry>,
    /// The rows of all blocks, and of the blocks that the current render used.
    rows: usize,
    used: usize,
    /// The number of the current render.
    now: u64,
    made: usize,
}

/// The rows that a block counts for the limit.
fn rows_of(block: &(Rendered, Parse)) -> usize {
    block.0.lines.len().max(1)
}

impl BlockStore {
    /// Write mode of `src` with the line `raw` as source: the blocks of earlier renders that are
    /// the same come from the store.
    pub fn render(&mut self, src: &[(String, Mark)], raw: Option<usize>, width: usize, t: &Theme) -> Rendered {
        self.start();
        let r = render_live_blocks(src, raw, |part, at, raw| self.block(part, &at, raw, width, t));
        self.trim();
        r
    }

    /// A new render starts: the blocks that it takes are the ones of the last render.
    pub fn start(&mut self) {
        (self.now, self.used) = (self.now + 1, 0);
    }

    /// The block `part` with the state `at` at its start and its line `raw` as source: from the
    /// store, else rendered and kept.
    pub fn block(&mut self, part: &[(String, Mark)], at: &Parse, raw: Option<usize>, width: usize, t: &Theme) -> Rc<(Rendered, Parse)> {
        // A line of code shows its source on each row: the line of the cursor renders the same.
        let raw = raw.filter(|_| !at.is_code());
        let key = crate::core::ui::stamp((part, at, raw, width, t));
        if let Some((block, used)) = self.blocks.get_mut(&key) {
            if *used != self.now {
                (*used, self.used) = (self.now, self.used + rows_of(block));
            }
            return Rc::clone(block);
        }
        self.made += 1;
        let block = Rc::new(render_block(part, width, t, at.clone(), raw));
        let rows = rows_of(&block);
        (self.rows, self.used) = (self.rows + rows, self.used + rows);
        self.blocks.insert(key, (Rc::clone(&block), self.now));
        block
    }

    /// Keep the blocks of the last render and, of the others, the ones used last, within
    /// `SPARE_ROWS` (DOC-26). Over the limit, the store drops down to half of it, so that the
    /// next renders do not sort the store again.
    pub fn trim(&mut self) {
        if self.rows <= self.used + SPARE_ROWS {
            return;
        }
        let mut old: Vec<(u64, u64, usize)> = self.blocks.iter().filter(|(_, (_, used))| *used != self.now).map(|(key, (block, used))| (*used, *key, rows_of(block))).collect();
        old.sort_unstable();
        let keep = self.used + SPARE_ROWS / 2;
        for (_, key, rows) in old {
            if self.rows <= keep {
                break;
            }
            self.blocks.remove(&key);
            self.rows -= rows;
        }
    }

    /// The blocks that the store rendered so far: a test counts the work of a render (DOC-7).
    pub fn made(&self) -> usize {
        self.made
    }

    /// The blocks that the store holds.
    pub fn len(&self) -> usize {
        self.blocks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// The rows of the blocks that the store holds, and of the ones that its last render used.
    pub fn rows(&self) -> (usize, usize) {
        (self.rows, self.used)
    }
}
