//! The blocks of write mode of one document (DOC-7, BUDGET-1): a render keeps the blocks that it
//! used, so the store holds the blocks of the document as it shows now; an edit or a move of the
//! cursor line renders again only the blocks that changed.
use super::split::{Parse, render_block, render_live_blocks};
use super::*;
use std::rc::Rc;

/// The rendered blocks of write mode of one document, under the hash of their text, the state of
/// the parse at their start, their source line, the width and the theme.
#[derive(Default)]
pub struct BlockStore {
    blocks: HashMap<u64, Rc<(Rendered, Parse)>>,
    made: usize,
}

impl BlockStore {
    /// Write mode of `src` with the line `raw` as source: the blocks of the last render that are
    /// the same come from the store; the store keeps the blocks of this render only.
    pub fn render(&mut self, src: &[(String, Mark)], raw: Option<usize>, width: usize, t: &Theme) -> Rendered {
        let old = std::mem::take(&mut self.blocks);
        let (mut used, mut made) = (HashMap::new(), 0);
        let r = render_live_blocks(src, raw, |part, at, raw| {
            let key = crate::core::ui::stamp((part, &at, raw, width, t));
            let block = old.get(&key).or_else(|| used.get(&key)).cloned().unwrap_or_else(|| {
                made += 1;
                Rc::new(render_block(part, width, t, at, raw))
            });
            used.insert(key, Rc::clone(&block));
            block
        });
        (self.blocks, self.made) = (used, self.made + made);
        r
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
}
