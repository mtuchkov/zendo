//! The blocks of a document (DOC-15, DOC-16): the parts that render alone, so that an edit renders
//! again only the blocks that it changed (DOC-7).
use super::*;
use std::ops::Range;

/// The blocks of `src`, as ranges of its source lines. A block starts after a blank line, and at an
/// item or a heading, which never joins the line before it; outside a code fence and outside the
/// front matter. A list with no blank line is a block for each item (DOC-7, BUDGET-1).
pub fn blocks(src: &[(String, Mark)]) -> Vec<Range<usize>> {
    let (mut out, mut start, mut fence) = (Vec::new(), 0, false);
    let mut front = src.first().is_some_and(|l| l.0.trim() == "---");
    for (i, (raw, _)) in src.iter().enumerate() {
        let t = raw.trim();
        let after_blank = i > start && src[i - 1].0.trim().is_empty();
        let alone = i > start && (bullet(raw.trim_start()).is_some() || heading(raw.trim_start()).is_some());
        if (after_blank || alone) && !t.is_empty() && !fence && !front {
            out.push(start..i);
            start = i;
        }
        if front {
            front = i == 0 || t != "---";
        } else if raw.trim_start().starts_with("```") {
            fence = !fence;
        }
    }
    if start < src.len() {
        out.push(start..src.len());
    }
    out
}

/// The state of the parse at the start of a block (DOC-16): whether `---` opens the front matter
/// here, whether the title is to skip, and whether it is skipped already with the blank after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Parse {
    pub(super) front: bool,
    pub(super) skip_title: bool,
    pub(super) title_skipped: bool,
    pub(super) skip_blank: bool,
}

impl Parse {
    /// The start of a document.
    pub fn start(skip_title: bool) -> Self {
        Parse { front: true, skip_title, title_skipped: !skip_title, skip_blank: false }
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
        let (r, end) = (&done.0, done.1);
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
    let logicals = join(src, at.front);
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
    let mut r = Renderer { width: width.max(10), t, skip_title: at.skip_title, out: Vec::new(), fence: false, title_skipped: at.title_skipped, skip_blank: at.skip_blank, code: code_pieces(&logicals), code_rows: Vec::new() };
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
        if let Some((end, table)) = table_at(&logicals, i, r.width, t, raw_line) {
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
    let end = Parse { front: false, skip_title: at.skip_title, title_skipped: r.title_skipped, skip_blank: r.skip_blank };
    (Rendered { lines: out, rows, words, starts, code }, end)
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
