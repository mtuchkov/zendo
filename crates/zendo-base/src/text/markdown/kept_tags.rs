//! The tags of a document from its blocks (BUDGET-1): each block keeps the tags of its lines, for
//! a start outside a code fence and inside one, so that a key scans only the lines that it
//! changed; the tags of the document are put together again only when a block with tags or with a
//! fence comes or goes.
use super::{Block, Kept, Mark};
use crate::text::note_names::{add_tag, line_tags};
use std::mem;

/// The tags of the lines of a block, as `tags_in` finds them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct BlockTags {
    /// The tags of the block when it starts outside a code fence, and when it starts inside one.
    lists: [Vec<String>; 2],
    /// Whether the block opens or closes a fence: an odd number of fence lines.
    flip: bool,
}

impl BlockTags {
    /// The tags of the lines `src`; none when they have no tag and no fence that the lines after
    /// them see.
    pub(super) fn of(src: &[(String, Mark)]) -> Option<Box<BlockTags>> {
        let mut t = BlockTags {
            lists: [Vec::new(), Vec::new()],
            flip: false,
        };
        for (line, _) in src {
            match line_tags(line) {
                None => t.flip = !t.flip,
                Some(found) => found
                    .into_iter()
                    .for_each(|tag| add_tag(&mut t.lists[usize::from(t.flip)], tag)),
            }
        }
        (t.flip || t.lists.iter().any(|l| !l.is_empty())).then(|| Box::new(t))
    }
}

impl Kept {
    /// The tags of the document, in the order in which they first come (`tags_in`).
    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    /// The block `b` comes into the document or goes: when it has tags or a fence, the tags of the
    /// document are put together again.
    pub(super) fn note_tags(&mut self, b: &Block) {
        self.tags_stale |= b.tags.is_some();
    }

    /// A walk put the blocks `made` in the place of the blocks whose tags were `gone`: when their
    /// tags, in their order, are not the same, the tags of the document are put together again. A
    /// block that a resize wraps again keeps its lines, and so its tags.
    pub(super) fn tags_moved(&mut self, gone: &[BlockTags], made: &[Block]) {
        self.tags_stale |= !made
            .iter()
            .filter_map(|b| b.tags.as_deref())
            .eq(gone.iter());
    }

    /// The tags of the blocks `blocks`, when a block with tags or a fence came or went.
    pub(super) fn tags_from(&mut self, blocks: &[Block]) {
        if !mem::take(&mut self.tags_stale) {
            return;
        }
        let mut fence = false;
        let mut tags = Vec::new();
        for t in blocks.iter().filter_map(|b| b.tags.as_deref()) {
            t.lists[usize::from(fence)]
                .iter()
                .for_each(|tag| add_tag(&mut tags, tag.clone()));
            fence ^= t.flip;
        }
        self.tags = tags;
    }
}
