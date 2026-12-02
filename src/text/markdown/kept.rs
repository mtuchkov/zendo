//! The blocks of a document that the model keeps with their rows (DOC-2, DOC-7): an edit renders
//! again only the blocks that it changed, and stops at the first block that is the same as before
//! (DOC-15, DOC-16); a resize wraps each block again. In a code file a block is a line (DOC-8).
use super::split::{Parse, render_from};
use super::*;

/// One block with its rows: the geometry, with no style of the theme (DOC-3).
#[derive(Clone, Debug)]
struct Block {
    src: Vec<(String, Mark)>,
    at: Parse,
    end: Parse,
    text: Vec<String>,
    rows: Vec<usize>,
    words: Vec<usize>,
    /// The source line in the block and the char where each row starts, for write mode.
    starts: Vec<Option<(usize, usize)>>,
    /// Whether each row is code.
    code: Vec<bool>,
}

/// The blocks of a document at a width.
#[derive(Clone, Debug)]
pub struct Kept {
    skip_title: bool,
    /// A code file: each line is a block, wrapped with no markup.
    code: bool,
    width: usize,
    blocks: Vec<Block>,
    renders: usize,
}

impl Kept {
    pub fn new(skip_title: bool) -> Self {
        Kept { skip_title, code: false, width: 0, blocks: Vec::new(), renders: 0 }
    }

    /// The lines of a code file (DOC-8).
    pub fn code() -> Self {
        Kept { code: true, ..Kept::new(false) }
    }

    /// The document `src` at `width`: the blocks that are the same as before stay.
    pub fn update(&mut self, src: &[(String, Mark)], width: usize) {
        if width != self.width {
            (self.width, self.blocks) = (width, Vec::new());
        }
        let parts: Vec<&[(String, Mark)]> = if self.code { src.chunks(1).collect() } else { blocks(src).into_iter().map(|r| &src[r]).collect() };
        let mut old = std::mem::take(&mut self.blocks);
        // The blocks that are the same from the start, and the ones with the same text at the end.
        let same = |b: &Block, part: &[(String, Mark)]| b.src == part;
        let prefix = old.iter().zip(&parts).take_while(|(b, p)| same(b, p)).count();
        let room = old.len().min(parts.len()) - prefix;
        let suffix = old.iter().rev().zip(parts.iter().rev()).take(room).take_while(|(b, p)| same(b, p)).count();
        let tail: Vec<Block> = old.drain(old.len() - suffix..).collect();
        old.truncate(prefix);
        let mut at = old.last().map_or(Parse::start(self.skip_title), |b| b.end.clone());
        let mut kept = old;
        for part in &parts[prefix..parts.len() - suffix] {
            let block = self.render(part, at);
            at = block.end.clone();
            kept.push(block);
        }
        // A block at the end is the same as before only with the same state at its start (DOC-16).
        for (block, part) in tail.into_iter().zip(&parts[parts.len() - suffix..]) {
            let block = if block.at == at { block } else { self.render(part, at) };
            at = block.end.clone();
            kept.push(block);
        }
        self.blocks = kept;
    }

    fn render(&mut self, part: &[(String, Mark)], at: Parse) -> Block {
        self.renders += 1;
        let t = &crate::core::ui::theme::THEMES[0];
        let (r, end) = if self.code {
            // The rows of code need no colors: a file with no language has none to find.
            let lines: Vec<String> = part.iter().map(|(l, _)| l.clone()).collect();
            (crate::text::code::render(&lines, "", self.width, t), at.clone())
        } else {
            render_from(part, self.width, t, at.clone(), None, true)
        };
        let text = r.lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect();
        Block { src: part.to_vec(), at, end, text, rows: r.rows, words: r.words, starts: r.starts, code: r.code }
    }

    /// The blocks rendered so far: a test counts the work of an edit.
    pub fn renders(&self) -> usize {
        self.renders
    }

    /// The rows as plain text.
    pub fn text(&self) -> Vec<String> {
        self.blocks.iter().flat_map(|b| b.text.iter().cloned()).collect()
    }

    /// The row of each source line.
    pub fn rows(&self) -> Vec<usize> {
        let mut first = 0;
        let mut out = Vec::new();
        for b in &self.blocks {
            out.extend(b.rows.iter().map(|r| r + first));
            first += b.text.len();
        }
        out
    }

    /// The source line and the char where each row starts (write mode, NOTE-31).
    pub fn starts(&self) -> Vec<Option<(usize, usize)>> {
        let mut first = 0;
        let mut out = Vec::new();
        for b in &self.blocks {
            out.extend(b.starts.iter().map(|s| s.map(|(line, ch)| (line + first, ch))));
            first += b.src.len();
        }
        out
    }

    /// Whether each row is code (NOTE-28).
    pub fn code_rows(&self) -> Vec<bool> {
        self.blocks.iter().flat_map(|b| b.code.iter().copied()).collect()
    }

    /// The words of each row.
    pub fn words(&self) -> Vec<usize> {
        self.blocks.iter().flat_map(|b| b.words.iter().copied()).collect()
    }
}

#[cfg(test)]
#[path = "kept_tests.rs"]
mod tests;
