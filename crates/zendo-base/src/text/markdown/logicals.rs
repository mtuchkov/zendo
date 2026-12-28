//! The rows of the logical lines of a block (DOC-15, DOC-17): the render that lays them out with
//! `Renderer`, a table that fits as a table, and the words, the starts and the code of each row.
use super::fence::is_fence;
use super::split::Parse;
use super::{
    Inked, Logical, Mark, Opener, Pieces, Rendered, Renderer, count_words, is_rule, lines_of,
    starts, table_at,
};
use std::{iter, mem};

/// The rows of the logical lines `logicals` of `src` at `width`, which the callers keep at 10 at
/// least but the cells of a table, from the state `at`, with the colors `code` of their code; the
/// state at their end with no fence, and the fence that is open there.
pub(super) fn render_logicals(
    logicals: &[Logical],
    src: &[(String, Mark)],
    width: usize,
    at: &Parse,
    (raw_line, live): (Option<usize>, bool),
    code: Pieces,
) -> (Inked, Parse, Option<Opener>) {
    let firsts: Vec<usize> = logicals
        .iter()
        .scan(0, |n, l| Some(mem::replace(n, *n + l.n)))
        .collect();
    // The cursor line in write mode, as an index of the logical lines.
    let raw_line = raw_line.and_then(|r| {
        logicals
            .iter()
            .scan(0, |seen, l| Some(mem::replace(seen, *seen + l.n) + l.n))
            .position(|seen| seen > r)
    });
    let r = Renderer {
        width,
        skip_title: at.skip_title,
        out: Vec::new(),
        fence: at.fence.as_ref().map(|f| f.opener()),
        title_skipped: at.title_skipped,
        skip_blank: at.skip_blank,
        code,
        code_rows: Vec::new(),
        front_rows: Vec::new(),
    };
    let mut pass = Pass {
        logicals,
        src,
        firsts,
        raw_line,
        live,
        r,
        rows: Vec::with_capacity(src.len()),
        starts: Vec::new(),
        prose: Vec::new(),
        table_words: Vec::new(),
        skip_until: 0,
    };
    logicals
        .iter()
        .enumerate()
        .for_each(|(i, logical)| pass.step(i, logical));
    pass.end(at)
}

/// One render of logical lines: the renderer, and what it gathers for each source line and row.
struct Pass<'a> {
    logicals: &'a [Logical],
    src: &'a [(String, Mark)],
    /// The first source line of each logical line.
    firsts: Vec<usize>,
    /// The cursor line in write mode, as an index of the logical lines.
    raw_line: Option<usize>,
    live: bool,
    r: Renderer,
    rows: Vec<usize>,
    starts: Vec<Option<(usize, usize)>>,
    /// For each row so far, whether it is prose.
    prose: Vec<bool>,
    /// The words of the lines of a table, counted in their source: the same at each width (DOC-17).
    table_words: Vec<(usize, usize)>,
    /// The logical line after the last table that the pass drew: the lines before it are in it.
    skip_until: usize,
}

impl Pass<'_> {
    /// The rows of the logical line `i`, but of a line of a table that the pass drew already.
    fn step(&mut self, i: usize, logical: &Logical) {
        if i < self.skip_until {
            return;
        }
        let prose = !self.drawn(i, logical) && self.line(i, logical);
        self.prose.resize(self.r.out.len(), prose);
    }

    /// Whether the logical line `i` starts a table that fits, which the pass then draws. The state
    /// after a table is the one after its lines as text, at any width (DOC-17).
    fn drawn(&mut self, i: usize, logical: &Logical) -> bool {
        let raw = self.raw_line.and_then(|l| l.checked_sub(i));
        let Some(table) = logical.table.filter(|n| *n > 0).and_then(|n| {
            table_at(
                &lines_of(self.logicals, i..i + n),
                self.r.fence.is_some(),
                self.r.width,
                raw,
                false,
            )
        }) else {
            return false;
        };
        let placed = (&mut self.rows, &mut self.starts, &mut self.table_words);
        self.skip_until = i + table.put(
            &mut self.r.out,
            placed,
            &self.logicals[i..],
            &self.firsts[i..],
        );
        (self.r.title_skipped, self.r.skip_blank) = (true, false);
        true
    }

    /// The rows of the logical line `i` as text, and whether they are prose. A table that does not
    /// fit shows its lines as text, their words on its first row.
    fn line(&mut self, i: usize, logical: &Logical) -> bool {
        let raw = &logical.text;
        let prose = logical.table.is_none()
            && !logical.verbatim
            && self.r.fence.is_none()
            && !is_fence(raw)
            && !is_rule(raw.trim());
        if let Some(n) = logical.table {
            let first = if n > 0 {
                self.r.out.len()
            } else {
                self.table_words.last().map_or(self.r.out.len(), |w| w.0)
            };
            self.table_words.push((first, count_words(raw)));
        }
        self.rows
            .extend(iter::repeat_n(self.r.out.len(), logical.n));
        let from = self.r.out.len();
        self.r.line(i, logical);
        if self.live {
            starts::add(
                &mut self.r,
                &mut self.starts,
                from,
                self.src,
                (self.firsts[i], logical.n),
                self.raw_line == Some(i),
            );
        } else {
            starts::code(&self.r, &mut self.starts, from, self.firsts[i]);
        }
        prose
    }

    /// The render: the words of each row of prose, with the words of each table on its first row;
    /// the state at the end with no fence, and the fence that is open there.
    fn end(mut self, at: &Parse) -> (Inked, Parse, Option<Opener>) {
        let out = self.r.out;
        self.prose.resize(out.len(), false);
        let mut words: Vec<usize> = out
            .iter()
            .zip(&self.prose)
            .map(|(l, p)| if *p { count_words(&l.text) } else { 0 })
            .collect();
        self.table_words.into_iter().for_each(|(row, n)| {
            words
                .iter_mut()
                .take(row + 1)
                .last()
                .into_iter()
                .for_each(|w| *w += n)
        });
        self.starts.resize(out.len(), None);
        let mut code = vec![false; out.len()];
        self.r
            .code_rows
            .iter()
            .for_each(|(row, _)| code[*row] = true);
        let end = Parse {
            front: false,
            skip_title: at.skip_title,
            title_skipped: self.r.title_skipped,
            skip_blank: self.r.skip_blank,
            fence: None,
            code: false,
            colors: at.colors,
            doc: None,
        };
        let (rows, starts) = (self.rows, self.starts);
        (
            Rendered {
                lines: out,
                rows,
                words,
                starts,
                code,
            },
            end,
            self.r.fence,
        )
    }
}
