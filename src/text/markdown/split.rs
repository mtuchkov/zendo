//! The blocks of a document (DOC-15, DOC-16): the parts that render alone, so that an edit renders
//! again only the blocks that it changed (DOC-7).
use super::*;
use std::ops::Range;
use std::sync::Arc;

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
}

impl<'a> Splits<'a> {
    pub fn new(src: &'a [(String, Mark)], start: usize, fenced: bool) -> Self {
        let front = start == 0 && src.first().is_some_and(|l| l.0.trim() == "---");
        Splits { src, start, fence: fenced.then(Cuts::default), front }
    }

    /// Whether a code fence is open at the start of the next block.
    pub fn fenced(&self) -> bool {
        self.fence.is_some()
    }

    /// Whether a block starts at the line `i`, the next line of the block.
    fn splits_at(&mut self, i: usize) -> bool {
        let (src, start) = (self.src, self.start);
        let (raw, t) = (&src[i].0, src[i].0.trim());
        let after_blank = i > start && src[i - 1].0.trim().is_empty() && !t.is_empty();
        match &mut self.fence {
            Some(cuts) => cuts.cut(raw),
            None => {
                let alone = i > start && !t.is_empty() && (bullet(raw.trim_start()).is_some() || heading(raw.trim_start()).is_some());
                (after_blank || alone) && !self.front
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
                } else if raw.trim_start().starts_with("```") {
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
/// here, whether the title is to skip, whether it is skipped already with the blank after it, and
/// the code fence that is open here. In a code file, the state of the highlight is the fence of the
/// whole file (DOC-8).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Parse {
    pub(super) front: bool,
    pub(super) skip_title: bool,
    pub(super) title_skipped: bool,
    pub(super) skip_blank: bool,
    pub(super) fence: Option<Arc<Fence>>,
    /// A code file: its lines have no markup.
    pub(super) code: bool,
}

impl Parse {
    /// The start of a document.
    pub fn start(skip_title: bool) -> Self {
        Parse { front: true, skip_title, title_skipped: !skip_title, skip_blank: false, fence: None, code: false }
    }

    /// The start of a code file in the language `lang` (DOC-8).
    pub fn code_file(lang: &str) -> Self {
        Parse { front: false, skip_title: false, title_skipped: true, skip_blank: false, fence: Some(Arc::new(Fence::file(lang))), code: true }
    }

    /// The state with no colors of code: what the words of a block depend on (DOC-17).
    pub(super) fn light(&self) -> Parse {
        Parse { fence: self.fence.as_ref().map(|_| Arc::new(Fence::plain())), ..self.clone() }
    }

    /// Whether the block is of a code file, whose rows start in its source with no indent.
    pub fn is_code(&self) -> bool {
        self.code
    }
}

/// Write mode: the render of the block `src` from the state of the parse at its start, with its
/// line `raw` as source, and the state at its end; with the start of each row in the block.
pub fn render_block(src: &[(String, Mark)], width: usize, t: &Theme, at: Parse, raw: Option<usize>) -> (Rendered, Parse) {
    render_from(src, width, t, at, raw, true)
}

/// Write mode of `src` block by block, with the line `raw` as source: `block` renders one block
/// from the state at its start (the view keeps them in its cache), and the blocks put together are
/// `render_live` of the whole (DOC-7): a move of the cursor to another line renders two blocks.
pub fn render_live_blocks(src: &[(String, Mark)], raw: Option<usize>, mut block: impl FnMut(&[(String, Mark)], Parse, Option<usize>) -> std::rc::Rc<(Rendered, Parse)>) -> Rendered {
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

/// The render of `src` block by block, each from the state at its start: what `render_text`
/// gives for the whole document.
pub fn render_blocks(src: &[(String, Mark)], width: usize, t: &Theme, skip_title: bool) -> Rendered {
    let mut out = Rendered { lines: Vec::new(), rows: Vec::new(), words: Vec::new(), starts: Vec::new(), code: Vec::new() };
    let mut at = Parse::start(skip_title);
    for range in blocks(src) {
        let (r, end) = render_from(&src[range.clone()], width, t, at, None, false);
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
/// (DOC-16): a block renders as it does in the whole document.
pub(super) fn render_from(src: &[(String, Mark)], width: usize, t: &Theme, at: Parse, raw_line: Option<usize>, live: bool) -> (Rendered, Parse) {
    if at.code {
        return code_lines(src, width, t, at);
    }
    let logicals = join(src, at.front, at.fence.is_some());
    let (code, fence) = code_pieces(&logicals, at.fence.as_deref());
    let (r, end, _) = render_logicals(&logicals, src, (width, t), &at, (raw_line, live), code);
    (r, Parse { fence, ..end })
}

/// The words of the rows of `src` from the state `at`, as `render_from` counts them, with no
/// colors of code; and the state at its end, whose fence has no colors either (DOC-17): the words of
/// a block that is not current, under a new state.
pub(super) fn words_from(src: &[(String, Mark)], width: usize, at: &Parse) -> (usize, Parse) {
    if at.code {
        return (0, at.clone());
    }
    let logicals = join(src, at.front, at.fence.is_some());
    let t = &crate::core::ui::theme::THEMES[0];
    let (r, end, open) = render_logicals(&logicals, src, (width, t), at, (None, false), HashMap::new());
    (r.words.iter().sum(), Parse { fence: open.then(|| Arc::new(Fence::plain())), ..end })
}

/// The rows of `src` as `render` gives them, with no colors of code: the count of the rows of a
/// message of the chat that no draw shows yet (VIEW-6, BUDGET-1). The front matter wraps by its
/// pieces, as in the render.
pub fn count_rows(src: &[(String, Mark)], width: usize) -> usize {
    let at = Parse::start(false);
    let t = &crate::core::ui::theme::THEMES[0];
    let logicals = join(src, at.front, false);
    let front = front_pieces(&logicals);
    render_logicals(&logicals, src, (width, t), &at, (None, false), front).0.lines.len()
}

/// The words of `src` from the state `at`, as `render_from` counts them, and the state at its end,
/// with no rows kept and no style (D16-8): `known` gives the words and the state with no colors at
/// its end when a count under the same state gave them. The colors of a fence and of a code file go
/// on through their lines, from the cache of the pieces.
pub(super) fn skim_from(src: &[(String, Mark)], width: usize, at: &Parse, known: Option<(usize, Parse)>) -> (usize, Parse) {
    if at.code {
        let lines: Vec<String> = src.iter().map(|(l, _)| l.clone()).collect();
        let fence = at.fence.as_deref().map(|f| Arc::new(f.piece(&lines).1));
        return (0, Parse { fence, ..at.clone() });
    }
    let (words, end) = known.unwrap_or_else(|| words_from(src, width, &at.light()));
    (words, Parse { fence: fence_after(src, at), ..end })
}

/// The fence that is open after `src` from the state `at`, with the state of its colors, as
/// `render_from` gives it: only the lines of a fence that is still open at the end are highlighted.
fn fence_after(src: &[(String, Mark)], at: &Parse) -> Option<Arc<Fence>> {
    if at.front {
        return code_pieces(&join(src, at.front, at.fence.is_some()), at.fence.as_deref()).1;
    }
    let is_fence = |l: &(String, Mark)| l.0.trim_start().starts_with("```");
    let last = src.iter().rposition(is_fence);
    let open = at.fence.is_some() != (src.iter().filter(|l| is_fence(l)).count() % 2 == 1);
    let body = |from: usize| src[from..].iter().map(|(l, _)| l.clone()).collect::<Vec<_>>();
    match (open, last, at.fence.as_deref()) {
        (false, ..) => None,
        (true, Some(k), _) => Some(Arc::new(Fence::opened(&src[k].0).go_on(&body(k + 1)).1)),
        (true, None, Some(f)) if f.colored() => Some(Arc::new(f.go_on(&body(0)).1)),
        (true, None, _) => at.fence.clone(),
    }
}

/// The rows of the logical lines `logicals` of `src` from the state `at`, with the colors `code` of
/// their code; the state at their end with no fence, and whether a fence is open there.
fn render_logicals(logicals: &[Logical], src: &[(String, Mark)], (width, t): (usize, &Theme), at: &Parse, (raw_line, live): (Option<usize>, bool), code: Pieces) -> (Rendered, Parse, bool) {
    let firsts: Vec<usize> = logicals.iter().scan(0, |n, l| Some(std::mem::replace(n, *n + l.n))).collect();
    let mut starts = Vec::new();
    // The cursor line in write mode, as an index of the logical lines.
    let raw_line = raw_line.and_then(|r| {
        let mut seen = 0;
        logicals.iter().position(|l| {
            seen += l.n;
            seen > r
        })
    });
    let mut r = Renderer { width: width.max(10), t, skip_title: at.skip_title, out: Vec::new(), fence: at.fence.is_some(), title_skipped: at.title_skipped, skip_blank: at.skip_blank, code, code_rows: Vec::new() };
    let mut rows = Vec::with_capacity(src.len());
    let mut skip_until = 0;
    // The rows of the logical line before: prose or not.
    let mut prose: Vec<bool> = Vec::new();
    let mut open: Option<bool> = None;
    for (i, logical) in logicals.iter().enumerate() {
        if let Some(p) = open.take() {
            prose.resize(r.out.len(), p);
        }
        if i < skip_until {
            continue;
        }
        let raw = &logical.text;
        open = Some(!logical.verbatim && !r.fence && !raw.trim_start().starts_with("```") && !is_rule(raw.trim()));
        if let Some((end, table)) = table_at(logicals, i, r.width, t, raw_line) {
            for (k, start) in table.rows.into_iter().enumerate() {
                starts.resize(r.out.len() + start, None);
                starts.push(Some((firsts[i + k], 0)));
                for _ in 0..logicals[i + k].n {
                    rows.push(r.out.len() + start);
                }
            }
            r.out.extend(table.lines);
            skip_until = end;
            continue;
        }
        for _ in 0..logical.n {
            rows.push(r.out.len());
        }
        let from = r.out.len();
        r.line(i, logical);
        if live {
            starts::add(&mut r, &mut starts, from, src, (firsts[i], logical.n), raw_line == Some(i));
        }
    }
    if let Some(p) = open.take() {
        prose.resize(r.out.len(), p);
    }
    let out = r.out;
    prose.resize(out.len(), false);
    let words = out.iter().zip(&prose).map(|(l, p)| if *p { count_words(&l.spans.iter().map(|s| s.content.as_ref()).collect::<String>()) } else { 0 }).collect();
    starts.resize(out.len(), None);
    let mut code = vec![false; out.len()];
    r.code_rows.iter().for_each(|(row, _)| code[*row] = true);
    let end = Parse { front: false, skip_title: at.skip_title, title_skipped: r.title_skipped, skip_blank: r.skip_blank, fence: None, code: false };
    (Rendered { lines: out, rows, words, starts, code }, end, r.fence)
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
