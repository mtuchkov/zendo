//! The render of one block from the state of the parse at its start, and the blocks of earlier texts
//! that come back with no render (DOC-16, DOC-26).
use super::{Block, BlockTags, Kept, Lines, Mark, Parse, hash_of, render_from};

impl Kept {
    /// The block `part` with the state `at` at its start: from the blocks of earlier texts, else
    /// rendered (DOC-26).
    pub(super) fn block(&mut self, part: &[(String, Mark)], at: Parse) -> Block {
        self.spared(part, &at)
            .unwrap_or_else(|| self.render(part, at))
    }

    /// The block `part` with the state `at` at its start from the blocks of earlier texts (DOC-26).
    pub(super) fn spared(&mut self, part: &[(String, Mark)], at: &Parse) -> Option<Block> {
        let width = self.width;
        self.spare.take(hash_of(&(part, at, width)), |b| {
            b.width == width && b.at == *at && b.lines(&[], 0) == part
        })
    }

    /// Keep the rendered block `block`, at the line `line` of `src`, for a structure that comes back
    /// (DOC-26): with a copy of its lines.
    pub(super) fn put_spare(&mut self, mut block: Block, src: &[(String, Mark)], line: usize) {
        if !block.raw {
            block.own(src, line);
            self.spare.put(block.hash(block.lines(&[], 0)), block);
        }
    }

    fn render(&mut self, part: &[(String, Mark)], at: Parse) -> Block {
        self.renders += 1;
        let (r, end) = render_from(part, self.width, at.clone(), None, true);
        let text = r.lines;
        let word_sum = r.words.iter().sum();
        let tags = BlockTags::of(part);
        Block {
            src: Lines::At(part.len()),
            at,
            end,
            fenced: false,
            fenced_end: false,
            raw: false,
            skimmed: false,
            width: self.width,
            text,
            rows: r.rows,
            words: r.words,
            word_sum,
            starts: r.starts,
            code: r.code,
            light: None,
            tags,
        }
    }

    /// The blocks rendered so far: a test counts the work of an edit.
    pub fn renders(&self) -> usize {
        self.renders
    }
}

#[cfg(test)]
#[path = "kept_render_tests.rs"]
mod tests;
