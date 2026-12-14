//! The blocks of a document (DOC-15, DOC-16): the parts that render alone, so that an edit renders
//! again only the blocks that it changed (DOC-7).
use super::{Cuts, Fence, HashMap, Inked, Logical, Mark, Pieces, Rendered, Renderer, bullet, code_lines, code_pieces, count_words, heading, is_rule, join, lines_of, starts, table_at};
use std::ops::Range;
use std::sync::Arc;
use std::mem;
use std::rc::Rc;
#[cfg(test)]
use std::cell;

#[cfg(test)]
thread_local! {
    /// The renders of markdown, of code and of diffs on this thread: a test sees that the view
    /// calls none (VIEW-4).
    static RENDERS: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// The renders of markdown, of code and of diffs on this thread so far, for a test (S81-83).
#[cfg(test)]
pub(crate) fn renders() -> usize {
    RENDERS.with(cell::Cell::get)
}

/// One more render on this thread, for a test (VIEW-4).
#[cfg(test)]
pub(crate) fn rendered() {
    RENDERS.with(|n| n.set(n.get() + 1));
}

/// The blocks of `src`, as ranges of its source lines. A block starts after a blank line, and at an
/// item or a heading, which never joins the line before it; outside the front matter. In a code
/// fence a block starts where `Cuts` says, so an open fence is a run of blocks (DOC-15). A list with no blank line is a
/// block for each item (DOC-7, BUDGET-1).
pub fn blocks(src: &[(String, Mark)]) -> Vec<Range<usize>> {
    Splits::new(src, 0, false).collect()
}

/// The blocks of `src` from the line `start`, where a block starts, with a code fence open there
/// or not: the ranges that `blocks` gives from there (DOC-15).
pub struct Splits<'a> {
    src: &'a [(String, Mark)],
    start: usize,
    /// The cuts of the lines of the open fence in this block.
    fence: Option<Cuts>,
    front: bool,
    /// The line where the table that the block holds ends: no block starts in it (NOTE-47).
    table_end: usize,
    finder: super::table_find::Finder,
}

impl<'a> Splits<'a> {
    pub fn new(src: &'a [(String, Mark)], start: usize, fenced: bool) -> Self {
        let front = start == 0 && src.first().is_some_and(|l| l.0.trim() == "---");
        Splits { src, start, fence: fenced.then(Cuts::default), front, table_end: 0, finder: Default::default() }
    }

    /// Whether a code fence is open at the start of the next block.
    pub fn fenced(&self) -> bool {
        self.fence.is_some()
    }

    /// Whether a block starts at the line `i`, the next line of the block.
    fn splits_at(&mut self, i: usize) -> bool {
        let (src, start) = (self.src, self.start);
        let (raw, t) = (&src[i].0, src[i].0.trim());
        // A caption, and a blank line after it, go with the table under them (NOTE-49).
        let caption = |k: usize| k >= start && k >= self.table_end && super::table_find::caption(&src[k].0).is_some();
        let under = i > start && (caption(i - 1) || (i >= 2 && src[i - 1].0.trim().is_empty() && caption(i - 2)));
        let after_blank = i > start && src[i - 1].0.trim().is_empty() && !t.is_empty();
        match &mut self.fence {
            Some(cuts) => cuts.cut(raw),
            None => {
                let alone = i > start && !t.is_empty() && (bullet(raw.trim_start()).is_some() || heading(raw.trim_start()).is_some());
                (after_blank || alone) && !under && !self.front && i >= self.table_end
            }
        }
    }
}

impl Iterator for Splits<'_> {
    type Item = Range<usize>;

    fn next(&mut self) -> Option<Range<usize>> {
        let start = self.start;
        if start >= self.src.len() {
            return None;
        }
        // The lines of the fence count from the start of the block.
        if let Some(cuts) = &mut self.fence {
            *cuts = Cuts::default();
        }
        let end = (start..self.src.len()).find(|&i| {
            let split = self.splits_at(i);
            if !split {
                let raw = &self.src[i].0;
                if self.front {
                    self.front = i == 0 || raw.trim() != "---";
                } else if self.fence.is_none() && i >= self.table_end && let Some(m) = self.finder.find(self.src, i, false) {
                    self.table_end = i + m.parts.len();
                } else if raw.trim_start().starts_with("```") && i >= self.table_end {
                    self.fence = if self.fence.is_some() { None } else { Some(Cuts::default()) };
                }
            }
            split
        });
        self.start = end.unwrap_or(self.src.len());
        Some(start..self.start)
    }
}

/// The state of the parse at the start of a block (DOC-16): whether `---` opens the front matter
/// here, whether the title is to skip, whether it is skipped already with the blank after it, the
/// code fence that is open here, and whether the render highlights its code. A whole render
/// highlights it; the blocks of the model do not: their geometry needs no highlight, which is
/// decoration in the cache of the view (DOC-3), so a fence of a block holds no state of it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Parse {
    pub(super) front: bool,
    pub(super) skip_title: bool,
    pub(super) title_skipped: bool,
    pub(super) skip_blank: bool,
    pub(super) fence: Option<Arc<Fence>>,
    /// A code file: its lines have no markup; a line of a comment of documentation (FILES-119).
    pub(super) code: bool,
    pub(super) colors: bool,
    pub(super) doc: Option<Arc<super::doc_comment::DocAt>>,
}

impl Parse {
    /// The start of a document.
    pub fn start(skip_title: bool) -> Self {
        Parse { front: true, skip_title, title_skipped: !skip_title, skip_blank: false, fence: None, code: false, colors: true, doc: None }
    }

    /// The start of a code file, whose lines the model keeps with no highlight (DOC-3, DOC-8).
    pub fn code_file() -> Self {
        Parse { front: false, skip_title: false, title_skipped: true, skip_blank: false, fence: None, code: true, colors: false, doc: None }
    }

    /// The state with no colors of code: what the words and the geometry of a block depend on
    /// (DOC-3, DOC-17).
    pub(super) fn light(&self) -> Parse {
        Parse { fence: self.fence.as_ref().map(|_| Arc::new(Fence::plain())), colors: false, ..self.clone() }
    }

    /// Whether the block is of a code file, whose rows start in its source with no indent.
    pub fn is_code(&self) -> bool {
        self.code
    }
}

/// Write mode of `src` block by block, with the line `raw` as source: `block` renders one block
/// from the state at its start (the view keeps them in its cache), and the blocks put together are
/// `render_live` of the whole (DOC-7): a move of the cursor to another line renders two blocks.
pub fn render_live_blocks(src: &[(String, Mark)], raw: Option<usize>, mut block: impl FnMut(&[(String, Mark)], Parse, Option<usize>) -> Rc<(Rendered, Parse)>) -> Rendered {
    let mut out = Rendered { lines: Vec::new(), rows: Vec::new(), words: Vec::new(), starts: Vec::new(), code: Vec::new() };
    let mut at = Parse::start(true);
    for range in blocks(src) {
        let raw_in = raw.filter(|r| range.contains(r)).map(|r| r - range.start);
        let done = block(&src[range.clone()], at, raw_in);
        let (r, end) = (&done.0, done.1.clone());
        let first = out.lines.len();
        out.rows.extend(r.rows.iter().map(|row| row + first));
        out.lines.extend(r.lines.iter().cloned());
        out.words.extend(r.words.iter().copied());
        out.starts.extend(r.starts.iter().map(|s| s.map(|(line, ch)| (line + range.start, ch))));
        out.code.extend(r.code.iter().copied());
        at = end;
    }
    out
}

/// The render of `src` with no theme block by block, each from the state at its start: what
/// `inked` gives for the whole document.
pub fn inked_blocks(src: &[(String, Mark)], width: usize, skip_title: bool) -> Inked {
    let mut out = Inked { lines: Vec::new(), rows: Vec::new(), words: Vec::new(), starts: Vec::new(), code: Vec::new() };
    let mut at = Parse::start(skip_title);
    for range in blocks(src) {
        let (r, end) = render_from(&src[range.clone()], width, at, None, false);
        at = end;
        let first = out.lines.len();
        out.rows.extend(r.rows.iter().map(|row| row + first));
        out.lines.extend(r.lines);
        out.words.extend(r.words);
        out.starts.extend(r.starts.into_iter().map(|s| s.map(|(line, ch)| (line + range.start, ch))));
        out.code.extend(r.code);
    }
    out
}

/// The render of `src` from the state of the parse at its start, and the state at its end
/// (DOC-16): a block renders as it does in the whole document. The rows have no theme (MODEL-7).
pub(super) fn render_from(src: &[(String, Mark)], width: usize, at: Parse, raw_line: Option<usize>, live: bool) -> (Inked, Parse) {
    #[cfg(test)]
    rendered();
    if at.code {
        return code_lines(src, width, at);
    }
    let logicals = join(src, at.front, at.fence.is_some());
    if !at.colors {
        // The front matter wraps by its words as the whole render does, and takes the kinds of its
        // highlight from the cache of the view, as code does (DOC-3, ASYNC-4).
        let (r, end, open) = render_logicals(&logicals, src, width.max(10), &at, (raw_line, live), HashMap::new());
        return (r, Parse { fence: open.then(|| Arc::new(Fence::plain())), ..end });
    }
    let (code, fence) = code_pieces(&logicals, at.fence.as_deref());
    let (r, end, _) = render_logicals(&logicals, src, width.max(10), &at, (raw_line, live), code);
    (r, Parse { fence, ..end })
}

/// The words of the rows of `src` from the state `at`, as `render_from` counts them, with no
/// colors of code; and the state at its end, whose fence has no colors either (DOC-17): the words of
/// a block that is not current, under a new state.
pub(super) fn words_from(src: &[(String, Mark)], width: usize, at: &Parse) -> (usize, Parse) {
    if at.code {
        return (0, at.after_code());
    }
    let logicals = join(src, at.front, at.fence.is_some());
    let (r, end, open) = render_logicals(&logicals, src, width.max(10), at, (None, false), HashMap::new());
    (r.words.iter().sum(), Parse { fence: open.then(|| Arc::new(Fence::plain())), ..end })
}

/// The rows of `src` as `render` gives them, with no colors of code: the count of the rows of a
/// message of the chat that no draw shows yet (VIEW-6, BUDGET-1). A message has no front matter: a
/// first `---` is a rule, as `inked_light` lays it.
pub fn count_rows(src: &[(String, Mark)], width: usize) -> usize {
    let at = Parse { front: false, ..Parse::start(false) };
    render_logicals(&join(src, false, false), src, width.max(10), &at, (None, false), HashMap::new()).0.lines.len()
}

/// The words of `src` from the state `at` of the model, as `render_from` counts them, and the state
/// at its end, with no rows kept and no style (D16-8): `known` gives the words and the state at its
/// end when a count under the same state gave them. The model highlights no code (DOC-3).
pub(super) fn skim_from(src: &[(String, Mark)], width: usize, at: &Parse, known: Option<(usize, Parse)>) -> (usize, Parse) {
    if at.code {
        return (0, at.after_code());
    }
    known.unwrap_or_else(|| words_from(src, width, &at.light()))
}

/// The rows of the logical lines `logicals` of `src` at `width`, which the callers keep at 10 at
/// least but the cells of a table, from the state `at`, with the colors `code` of their code; the
/// state at their end with no fence, and whether a fence is open there.
pub(super) fn render_logicals(logicals: &[Logical], src: &[(String, Mark)], width: usize, at: &Parse, (raw_line, live): (Option<usize>, bool), code: Pieces) -> (Inked, Parse, bool) {
    let firsts: Vec<usize> = logicals.iter().scan(0, |n, l| Some(mem::replace(n, *n + l.n))).collect();
    let mut starts = Vec::new();
    // The cursor line in write mode, as an index of the logical lines.
    let raw_line = raw_line.and_then(|r| logicals.iter().scan(0, |seen, l| Some(mem::replace(seen, *seen + l.n) + l.n)).position(|seen| seen > r));
    let mut r = Renderer { width, skip_title: at.skip_title, out: Vec::new(), fence: at.fence.is_some(), title_skipped: at.title_skipped, skip_blank: at.skip_blank, code, code_rows: Vec::new(), front_rows: Vec::new() };
    let mut rows = Vec::with_capacity(src.len());
    let mut skip_until = 0;
    // The rows of the logical line before: prose or not.
    let mut prose: Vec<bool> = Vec::new();
    let mut open: Option<bool> = None;
    // The words of the lines of a table, counted in their source: the same at each width (DOC-17).
    let mut table_words = Vec::new();
    for (i, logical) in logicals.iter().enumerate() {
        if let Some(p) = open.take() {
            prose.resize(r.out.len(), p);
        }
        if i < skip_until {
            continue;
        }
        let raw = &logical.text;
        open = Some(!logical.verbatim && !r.fence && !raw.trim_start().starts_with("```") && !is_rule(raw.trim()));
        if let Some(table) = logical.table.filter(|n| *n > 0).and_then(|n| table_at(&lines_of(logicals, i..i + n), r.fence, r.width, raw_line.and_then(|l| l.checked_sub(i)), false)) {
            (skip_until, open) = (i + table.put(&mut r.out, (&mut rows, &mut starts, &mut table_words), &logicals[i..], &firsts[i..]), Some(false));
            // The state after a table is the one after its lines as text, at any width (DOC-17).
            (r.title_skipped, r.skip_blank) = (true, false);
            continue;
        }
        // A table that does not fit shows its lines as text, their words on its first row.
        if let Some(n) = logical.table {
            let first = if n > 0 { r.out.len() } else { table_words.last().map_or(r.out.len(), |w: &(usize, usize)| w.0) };
            (open, _) = (Some(false), table_words.push((first, count_words(raw))));
        }
        for _ in 0..logical.n {
            rows.push(r.out.len());
        }
        let from = r.out.len();
        r.line(i, logical);
        if live {
            starts::add(&mut r, &mut starts, from, src, (firsts[i], logical.n), raw_line == Some(i));
        } else {
            starts::code(&r, &mut starts, from, firsts[i]);
        }
    }
    if let Some(p) = open.take() {
        prose.resize(r.out.len(), p);
    }
    let out = r.out;
    prose.resize(out.len(), false);
    let mut words: Vec<usize> = out.iter().zip(&prose).map(|(l, p)| if *p { count_words(&l.text) } else { 0 }).collect();
    table_words.into_iter().for_each(|(row, n): (usize, usize)| words.iter_mut().take(row + 1).last().into_iter().for_each(|w| *w += n));
    starts.resize(out.len(), None);
    let mut code = vec![false; out.len()];
    r.code_rows.iter().for_each(|(row, _)| code[*row] = true);
    let end = Parse { front: false, skip_title: at.skip_title, title_skipped: r.title_skipped, skip_blank: r.skip_blank, fence: None, code: false, colors: at.colors, doc: None };
    (Rendered { lines: out, rows, words, starts, code }, end, r.fence)
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
