//! The blocks of a document (DOC-15, DOC-16): the parts that render alone, so that an edit renders
//! again only the blocks that it changed (DOC-7).
use super::logicals::render_logicals;
use super::{
    Cuts, Fence, HashMap, Inked, Mark, Opener, Rendered, bullet, code_lines, code_pieces, heading,
    join,
};
use std::cell;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

thread_local! {
    /// The renders of markdown, of code and of diffs on this thread: a test sees that the view
    /// calls none (VIEW-4).
    static RENDERS: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// The renders of markdown, of code and of diffs on this thread so far, for a test (S81-83). A
/// count is no state of the application: it changes no result.
pub fn renders() -> usize {
    RENDERS.with(cell::Cell::get)
}

/// One more render on this thread, for a test (VIEW-4).
pub fn rendered() {
    RENDERS.with(|n| n.set(n.get() + 1));
}

/// The blocks of `src`, as ranges of its source lines. A block starts after a blank line, and at an
/// item or a heading, which never joins the line before it; outside the front matter. In a code
/// fence a block starts where `Cuts` says, so an open fence is a run of blocks (DOC-15). A list with no blank line is a
/// block for each item (DOC-7, BUDGET-1).
pub fn blocks(src: &[(String, Mark)]) -> Vec<Range<usize>> {
    Splits::new(src, 0, None).collect()
}

/// The blocks of `src` from the line `start`, where a block starts, with a code fence open there
/// or not: the ranges that `blocks` gives from there (DOC-15).
pub struct Splits<'a> {
    src: &'a [(String, Mark)],
    start: usize,
    /// The open fence, and the cuts of its lines in this block.
    fence: Option<(Opener, Cuts)>,
    front: bool,
    /// The line where the table that the block holds ends: no block starts in it (NOTE-47).
    table_end: usize,
    finder: super::table_find::Finder,
}

impl<'a> Splits<'a> {
    pub fn new(src: &'a [(String, Mark)], start: usize, fenced: Option<Opener>) -> Self {
        let front = start == 0 && src.first().is_some_and(|l| l.0.trim() == "---");
        Splits {
            src,
            start,
            fence: fenced.map(|o| (o, Cuts::default())),
            front,
            table_end: 0,
            finder: Default::default(),
        }
    }

    /// The code fence that is open at the start of the next block.
    pub fn fenced(&self) -> Option<Opener> {
        self.fence.map(|(o, _)| o)
    }

    /// Whether a block starts at the line `i`, the next line of the block.
    fn splits_at(&mut self, i: usize) -> bool {
        let (src, start) = (self.src, self.start);
        let (raw, t) = (&src[i].0, src[i].0.trim());
        // A caption, and a blank line after it, go with the table under them (NOTE-49).
        let caption = |k: usize| {
            k >= start && k >= self.table_end && super::table_find::caption(&src[k].0).is_some()
        };
        let under = i > start
            && (caption(i - 1) || (i >= 2 && src[i - 1].0.trim().is_empty() && caption(i - 2)));
        let after_blank = i > start && src[i - 1].0.trim().is_empty() && !t.is_empty();
        match &mut self.fence {
            Some((_, cuts)) => cuts.cut(raw),
            None => {
                let alone = i > start
                    && !t.is_empty()
                    && (bullet(raw.trim_start()).is_some() || heading(raw.trim_start()).is_some());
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
        if let Some((_, cuts)) = &mut self.fence {
            *cuts = Cuts::default();
        }
        let end = (start..self.src.len()).find(|&i| {
            let split = self.splits_at(i);
            if !split {
                let raw = &self.src[i].0;
                if self.front {
                    self.front = i == 0 || raw.trim() != "---";
                } else if self.fence.is_none()
                    && i >= self.table_end
                    && let Some(m) = self.finder.find(self.src, i, false)
                {
                    self.table_end = i + m.parts.len();
                } else if i >= self.table_end {
                    // A line that opens a fence starts its cuts; one in it keeps them (NOTE-54).
                    let after = Opener::after(self.fenced(), raw);
                    if after != self.fenced() {
                        self.fence = after.map(|o| (o, Cuts::default()));
                    }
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
    pub(crate) front: bool,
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
        Parse {
            front: true,
            skip_title,
            title_skipped: !skip_title,
            skip_blank: false,
            fence: None,
            code: false,
            colors: true,
            doc: None,
        }
    }

    /// The start of a code file, whose lines the model keeps with no highlight (DOC-3, DOC-8).
    pub fn code_file() -> Self {
        Parse {
            front: false,
            skip_title: false,
            title_skipped: true,
            skip_blank: false,
            fence: None,
            code: true,
            colors: false,
            doc: None,
        }
    }

    /// The state with no colors of code: what the words and the geometry of a block depend on
    /// (DOC-3, DOC-17).
    pub(super) fn light(&self) -> Parse {
        Parse {
            fence: self
                .fence
                .as_ref()
                .map(|f| Arc::new(Fence::plain(f.opener()))),
            colors: false,
            ..self.clone()
        }
    }

    /// Whether the block is of a code file, whose rows start in its source with no indent.
    pub fn is_code(&self) -> bool {
        self.code
    }
}

/// Write mode of `src` block by block, with the line `raw` as source: `block` renders one block
/// from the state at its start (the view keeps them in its cache), and the blocks put together are
/// `render_live` of the whole (DOC-7): a move of the cursor to another line renders two blocks.
pub fn render_live_blocks(
    src: &[(String, Mark)],
    raw: Option<usize>,
    mut block: impl FnMut(&[(String, Mark)], Parse, Option<usize>) -> Rc<(Rendered, Parse)>,
) -> Rendered {
    let mut out = Rendered {
        lines: Vec::new(),
        rows: Vec::new(),
        words: Vec::new(),
        starts: Vec::new(),
        code: Vec::new(),
    };
    let mut at = Parse::start(true);
    for range in blocks(src) {
        let raw_in = raw.filter(|r| range.contains(r)).map(|r| r - range.start);
        let done = block(&src[range.clone()], at, raw_in);
        let (r, end) = (&done.0, done.1.clone());
        let first = out.lines.len();
        out.rows.extend(r.rows.iter().map(|row| row + first));
        out.lines.extend(r.lines.iter().cloned());
        out.words.extend(r.words.iter().copied());
        out.starts.extend(
            r.starts
                .iter()
                .map(|s| s.map(|(line, ch)| (line + range.start, ch))),
        );
        out.code.extend(r.code.iter().copied());
        at = end;
    }
    out
}

/// The render of `src` with no theme block by block, each from the state at its start: what
/// `inked` gives for the whole document.
pub fn inked_blocks(src: &[(String, Mark)], width: usize, skip_title: bool) -> Inked {
    let mut out = Inked {
        lines: Vec::new(),
        rows: Vec::new(),
        words: Vec::new(),
        starts: Vec::new(),
        code: Vec::new(),
    };
    let mut at = Parse::start(skip_title);
    for range in blocks(src) {
        let (r, end) = render_from(&src[range.clone()], width, at, None, false);
        at = end;
        let first = out.lines.len();
        out.rows.extend(r.rows.iter().map(|row| row + first));
        out.lines.extend(r.lines);
        out.words.extend(r.words);
        out.starts.extend(
            r.starts
                .into_iter()
                .map(|s| s.map(|(line, ch)| (line + range.start, ch))),
        );
        out.code.extend(r.code);
    }
    out
}

/// The render of `src` from the state of the parse at its start, and the state at its end
/// (DOC-16): a block renders as it does in the whole document. The rows have no theme (MODEL-7).
pub(crate) fn render_from(
    src: &[(String, Mark)],
    width: usize,
    at: Parse,
    raw_line: Option<usize>,
    live: bool,
) -> (Inked, Parse) {
    rendered();
    if at.code {
        return code_lines(src, width, at);
    }
    let logicals = join(src, at.front, at.fence.as_ref().map(|f| f.opener()));
    if !at.colors {
        // The front matter wraps by its words as the whole render does, and takes the kinds of its
        // highlight from the cache of the view, as code does (DOC-3, ASYNC-4).
        let (r, end, open) = render_logicals(
            &logicals,
            src,
            width.max(10),
            &at,
            (raw_line, live),
            HashMap::new(),
        );
        return (
            r,
            Parse {
                fence: open.map(|o| Arc::new(Fence::plain(o))),
                ..end
            },
        );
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
    let logicals = join(src, at.front, at.fence.as_ref().map(|f| f.opener()));
    let (r, end, open) = render_logicals(
        &logicals,
        src,
        width.max(10),
        at,
        (None, false),
        HashMap::new(),
    );
    (
        r.words.iter().sum(),
        Parse {
            fence: open.map(|o| Arc::new(Fence::plain(o))),
            ..end
        },
    )
}

/// The rows of `src` as `render` gives them, with no colors of code: the count of the rows of a
/// message of the chat that no draw shows yet (VIEW-6, BUDGET-1). A message has no front matter: a
/// first `---` is a rule, as `inked_light` lays it.
pub fn count_rows(src: &[(String, Mark)], width: usize) -> usize {
    let at = Parse {
        front: false,
        ..Parse::start(false)
    };
    render_logicals(
        &join(src, false, None),
        src,
        width.max(10),
        &at,
        (None, false),
        HashMap::new(),
    )
    .0
    .lines
    .len()
}

/// The words of `src` from the state `at` of the model, as `render_from` counts them, and the state
/// at its end, with no rows kept and no style (D16-8): `known` gives the words and the state at its
/// end when a count under the same state gave them. The model highlights no code (DOC-3).
pub(super) fn skim_from(
    src: &[(String, Mark)],
    width: usize,
    at: &Parse,
    known: Option<(usize, Parse)>,
) -> (usize, Parse) {
    if at.code {
        return (0, at.after_code());
    }
    known.unwrap_or_else(|| words_from(src, width, &at.light()))
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
