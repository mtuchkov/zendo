//! The blocks of a document that the model keeps with their rows (DOC-2, DOC-7): an edit renders
//! again from the block that it changed, and stops at the first block that is the same as before
//! (DOC-15, DOC-16, DOC-18), or at the end of the screen and the margin, after which the blocks
//! are not current (DOC-10, DOC-17); a resize wraps each block again, up to the limit. In a code
//! file a block is a line (DOC-8). No block holds a highlight of code: the view takes it from its
//! cache (DOC-3).
use super::change::Change;
use super::spare::{Spare, Spared, hash_of};
use super::split::{Parse, render_from};
use super::*;
use crate::text::ink::Row;
use lines::Lines;
pub use sums::Remade;
use sums::{Pass, Sums};
use tags::BlockTags;
use walk::Stop;
use words::Light;
pub use live::Live;
pub use view::{BlockState, BlockView};

#[path = "kept_walk.rs"]
mod walk;

#[path = "kept_words.rs"]
mod words;

#[path = "kept_window.rs"]
mod window;

#[path = "kept_view.rs"]
mod view;

#[path = "kept_sums.rs"]
mod sums;

#[path = "kept_tags.rs"]
mod tags;

#[path = "kept_render.rs"]
mod render;

#[path = "kept_skim.rs"]
mod skim;

#[path = "kept_lines.rs"]
mod lines;

#[path = "kept_live.rs"]
mod live;

#[path = "kept_code.rs"]
mod code;

/// One block with its rows: the geometry, with no style of the theme (DOC-3).
#[derive(Clone, Debug)]
struct Block {
    src: Lines,
    at: Parse,
    end: Parse,
    /// Whether a code fence is open for the split at the start of the block and at its end.
    fenced: bool,
    fenced_end: bool,
    /// Not rendered: a row for each source line, its text (DOC-17).
    raw: bool,
    /// Not rendered, with the states at its start and at its end of a new parse and its words: a
    /// skim of a gap gave them (D16-8).
    skimmed: bool,
    width: usize,
    /// Its rows with the inks of their pieces and the kinds of their code, with no theme (MODEL-7);
    /// none in a block that is not rendered, whose rows are its source lines (`height`).
    text: Vec<Row>,
    rows: Vec<usize>,
    words: Vec<usize>,
    /// The words of all its rows.
    word_sum: usize,
    /// The source line in the block and the char where each row starts, for write mode.
    starts: Vec<Option<(usize, usize)>>,
    /// Whether each row is code.
    code: Vec<bool>,
    /// The words of its source under the state of the parse that comes before it, while it is not
    /// current (DOC-17).
    light: Option<Light>,
    /// The tags of its lines (BUDGET-1).
    tags: Option<Box<BlockTags>>,
}

impl Block {
    /// Whether the state at the start of the block is the one at the end of `before`: both are
    /// rendered, at any width, since the state does not depend on the width (DOC-17).
    fn follows(&self, before: &Block) -> bool {
        self.known() && before.known() && self.at == before.end && self.fenced == before.fenced_end
    }

    /// Whether the block, at the line `line` of `src`, is the part `part` with the state `at` and
    /// the split state `fenced` at its start, at any width (DOC-16).
    fn same(&self, (src, line): (&[(String, Mark)], usize), part: &[(String, Mark)], at: &Parse, fenced: bool) -> bool {
        self.known() && self.lines(src, line) == part && self.at == *at && self.fenced == fenced
    }

    /// The lines `src` not rendered: a row for each line, its text, which the source holds, with no
    /// row kept, and the words of its text (DOC-17, DOC-26).
    fn raw(src: &[(String, Mark)], at: &Parse, width: usize) -> Block {
        let n = src.len();
        let starts = (0..n).map(|i| Some((i, 0))).collect();
        // A code file has no words (DOC-8).
        let words: Vec<usize> = src.iter().map(|(l, _)| if at.is_code() { 0 } else { count_words(l) }).collect();
        let word_sum = words.iter().sum();
        let tags = BlockTags::of(src);
        Block { src: Lines::At(n), at: at.clone(), end: at.clone(), fenced: false, fenced_end: false, raw: true, skimmed: false, width, text: Vec::new(), rows: (0..n).collect(), words, word_sum, starts, code: vec![at.is_code(); n], light: None, tags }
    }

    /// The hash of its identity: its lines `lines`, its state at its start and its width (DOC-16).
    fn hash(&self, lines: &[(String, Mark)]) -> u64 {
        hash_of(&(lines, &self.at, self.width))
    }
}

impl Spared for Block {
    fn rows(&self) -> usize {
        self.height().max(1)
    }
}

/// The blocks of a document at a width.
#[derive(Clone, Debug)]
pub struct Kept {
    /// The state of the parse at the start of the document. In a code file, each line is a block,
    /// wrapped with no markup (DOC-8).
    first: Parse,
    /// The language of a code file and the hash of each chunk of its lines, made again for the
    /// chunks that a change touched, and the identity of the document, for the highlight (DOC-3).
    lang: String,
    hashes: Vec<u64>,
    id: u64,
    width: usize,
    blocks: Vec<Block>,
    /// The lines of the document, once: a block in it keeps only their count (D21-2).
    src: Vec<(String, Mark)>,
    /// The source line, the row and the words before each block, and the ends of the last one.
    offsets: Vec<Sums>,
    /// What the update or the render of a window changed so far (D17-5).
    pass: Pass,
    renders: usize,
    /// The blocks that are not current whose words were counted so far: a test counts the work.
    counted: usize,
    /// The first block whose state at its start is not current (DOC-17).
    stale: Option<usize>,
    /// The first block of another width before it: its state is current, its rows are not.
    wrapped: Option<usize>,
    /// The first block that the last update or render of a window changed: the rows before it are
    /// the same (DOC-25).
    changed: usize,
    /// The top of the rows that the next update makes current: the blocks above it that are not
    /// current are skimmed (D16-8).
    skim_row: Option<usize>,
    /// The blocks of earlier texts (DOC-26).
    spare: Spare<Block>,
    /// The tags of the document, and whether a block with tags or a fence came or went since.
    tags: Vec<String>,
    tags_stale: bool,
}

impl Kept {
    pub fn new(skip_title: bool) -> Self {
        let first = Parse::start(skip_title).light();
        Kept { first, lang: String::new(), hashes: Vec::new(), id: 0, width: 0, blocks: Vec::new(), src: Vec::new(), offsets: vec![(0, 0, 0)], pass: Pass::default(), renders: 0, counted: 0, stale: None, wrapped: None, changed: 0, skim_row: None, spare: Spare::default(), tags: Vec::new(), tags_stale: false }
    }

    /// The document `src` at `width`, rendered from the first block that changed up to the first
    /// block that is the same as before; with a `limit` of rows from the top, the walk stops there
    /// too, and the blocks after it are not current: the old blocks keep their rows, and the other
    /// lines are not rendered (DOC-10, DOC-15 to DOC-18). A resize keeps the state at the start of
    /// each block, which does not depend on the width, and the rows of the old width, not current,
    /// until a window renders them (DOC-17, DOC-25); with no limit it renders each of them.
    pub fn update(&mut self, src: &[(String, Mark)], width: usize, limit: Option<usize>) {
        let change = Change::of(&self.src, src, |a, b| a == b);
        let lines = src[change.same()..change.new_end].to_vec();
        self.apply(change, lines, width, limit);
    }

    /// The document of the lines `lines` of an editor, as `update`. With `since`, the lines that
    /// stay the same at the start and at the end since the text of the last update, as the editor
    /// knows them, the update compares and copies no other line (DOC-7, BUDGET-1): only the line
    /// before them and the line after them, which are the old ones unless the range is wrong; then
    /// it compares all lines (D21-1). A debug build, also of the tests of the app, compares all lines
    /// before and after the range too.
    pub fn update_lines(&mut self, lines: &[String], since: Option<(usize, usize)>, width: usize, limit: Option<usize>) {
        let named = since.map(|(same, after)| Change::known(self.src.len(), lines.len(), same, after));
        let change = match named.filter(|c| self.edges_same(c, lines)) {
            Some(change) => change,
            None => Change::of(&self.src, lines, |(a, _), b| a == b),
        };
        #[cfg(debug_assertions)]
        {
            let after = lines.len() - change.new_end;
            assert!(self.src[..change.same()].iter().zip(lines).all(|((a, _), b)| a == b), "the lines before the change are the same");
            assert!(self.src[change.old_end..].iter().zip(&lines[lines.len() - after..]).all(|((a, _), b)| a == b), "the lines after the change are the same");
        }
        let new = lines[change.same()..change.new_end].iter().map(|l| (l.clone(), Mark::None)).collect();
        self.apply(change, new, width, limit);
    }

    /// Whether the old line before the change `c` and the old line after it are the lines of
    /// `lines` at their places: a change that an editor names leaves out no changed line next to it.
    fn edges_same(&self, c: &Change, lines: &[String]) -> bool {
        let before = c.same().checked_sub(1).is_none_or(|i| self.src[i].0 == lines[i]);
        before && self.src.get(c.old_end).zip(lines.get(c.new_end)).is_none_or(|((a, _), b)| a == b)
    }

    /// The change `change` with its new lines `lines`, at `width` up to `limit`.
    fn apply(&mut self, change: Change, lines: Vec<(String, Mark)>, width: usize, limit: Option<usize>) {
        change::read(lines.len());
        self.own_changed(&change);
        self.src.splice(change.same()..change.old_end, lines);
        self.rehash(&change);
        let src = std::mem::take(&mut self.src);
        let mut out = std::mem::take(&mut self.blocks);
        self.begin(out.len(), width != self.width);
        self.skim_before(&change);
        (self.width, self.changed) = (width, 0);
        let first = self.first_block(out.len(), &change, limit);
        // An edit below a block that is not current, beyond the limit, renders nothing (DOC-17).
        self.stale = match self.stale.filter(|s| *s < first) {
            Some(s) => {
                self.resume(&src, &change, &mut out, first, Some(0));
                Some(s)
            }
            None => self.resume(&src, &change, &mut out, first, limit),
        };
        self.render_stale(&src, &mut out, limit);
        if limit.is_none() {
            self.rewrap(&src, &mut out, 0, usize::MAX);
        }
        self.finish(&src, out);
        self.src = src;
    }

    /// The blocks `out` are the blocks of the document now: the words of the blocks that are not
    /// current are counted, and the sums and the tags are made again from the first block that
    /// changed (DOC-17, D17-5).
    fn finish(&mut self, src: &[(String, Mark)], mut out: Vec<Block>) {
        self.count_tail(src, &mut out);
        let made = self.sums(&out);
        Self::share(&mut out, made);
        self.spare.trim(self.totals().0);
        self.tags_from(&out);
        self.blocks = out;
    }

    /// The walk from the block `from` of `out`, and the first block that is not current after it.
    fn resume(&mut self, src: &[(String, Mark)], change: &Change, out: &mut Vec<Block>, from: usize, limit: Option<usize>) -> Option<usize> {
        let stale = self.stale;
        self.changed = self.changed.min(from);
        let first = self.walk_from(from);
        let (k, old) = match self.walk(src, change, out, from, limit) {
            Stop::Limit(k) => return Some(k),
            Stop::End => return None,
            Stop::Same(k, old) => (k, old),
        };
        // The blocks after it are the ones of before, at the places of before when no walk moved
        // them yet; the first one that is not current is the one of before, when the walk did not
        // reach it: the blocks before it follow each other.
        if first {
            self.kept_from(k, old);
        }
        let s = stale?;
        let next = if s >= old { s - old + k } else { k };
        (next.max(k + 1)..out.len()).find(|&j| !out[j].follows(&out[j - 1]))
    }

    /// The block where the walk starts: the one with the line before the change, or the first
    /// block that is not current, when it is above the limit (DOC-17).
    fn first_block(&self, old: usize, change: &Change, limit: Option<usize>) -> usize {
        let line = change.same().saturating_sub(1);
        let first = self.offsets[1..].partition_point(|(end, _, _)| *end <= line);
        let first = if first < old { first } else { 0 };
        match self.stale {
            Some(s) if s < first && limit.is_none_or(|l| self.offsets[s].1 < l) => s,
            _ => first,
        }
    }

    /// The first row of the first block that is not current: of another width, or with a state
    /// at its start that is not current (DOC-17).
    pub fn stale(&self) -> Option<usize> {
        self.wrapped.or(self.stale).map(|s| self.offsets[s].1)
    }
}

#[cfg(test)]
#[path = "kept_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "kept_code_tests.rs"]
mod code_tests;

#[cfg(test)]
#[path = "kept_window_tests.rs"]
mod window_tests;
