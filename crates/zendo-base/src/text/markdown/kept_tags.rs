//! The tags of a document from its blocks (BUDGET-1): each block keeps the tags of its lines and its
//! fence lines, so that a key scans only the lines that it changed; the tags of the document are put
//! together again, by the rule of the fences of read mode (NOTE-54), only when a block with tags or
//! with a fence comes or goes.
use super::{Block, Kept, Mark, Opener};
use crate::text::note_names::{add_tag, line_tags};
use std::mem;

/// A line of a block that the tags of the document see: a line that can open or close a code
/// fence, with its text, or the tags of a line.
#[derive(Clone, Debug, PartialEq, Eq)]
enum TagLine {
    Fence(String),
    Tags(Vec<String>),
}

/// The tags and the fence lines of the lines of a block, in order, as `tags_in` reads them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct BlockTags {
    lines: Vec<TagLine>,
}

impl BlockTags {
    /// The tags and the fence lines of the lines `src`; none when they have neither.
    pub(super) fn of(src: &[(String, Mark)]) -> Option<Box<BlockTags>> {
        let lines: Vec<TagLine> = src
            .iter()
            .filter_map(|(line, _)| match line_tags(line) {
                None => Some(TagLine::Fence(line.clone())),
                Some(found) => (!found.is_empty()).then_some(TagLine::Tags(found)),
            })
            .collect();
        (!lines.is_empty()).then(|| Box::new(BlockTags { lines }))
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
        let mut open = None;
        let mut tags = Vec::new();
        let lines = blocks
            .iter()
            .filter_map(|b| b.tags.as_deref())
            .flat_map(|t| &t.lines);
        for line in lines {
            match line {
                TagLine::Fence(text) => open = Opener::after(open, text),
                TagLine::Tags(found) if open.is_none() => {
                    found.iter().for_each(|tag| add_tag(&mut tags, tag.clone()))
                }
                TagLine::Tags(_) => {}
            }
        }
        self.tags = tags;
    }
}
