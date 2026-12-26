//! The view puts the kinds of code from its cache on the rows of the model (DOC-3, DOC-6, VIEW-7):
//! a row of code whose line the cache has gets the kinds of its chars. A line whose chunk changed
//! keeps the last kinds of its place until the new ones come, on its chars as they are now
//! (VIEW-7); a line that the cache never had stays plain. The rows keep their text and their wrap.
use super::{BTreeMap, CHUNK, Decor, Kept, Kind, Kinds, Mark, Range};
use crate::text::editor::TAB_WIDTH;
use crate::text::ink::Row;
use std::iter;

/// The rows of a block, the start of each in the block (its source line and char), and whether
/// each is code.
pub type BlockRows<'r> = (&'r [Row], &'r [Option<(usize, usize)>], &'r [bool]);

/// The kinds of the lines of code of a window of a document that the cache has.
pub struct Lit<'a> {
    /// A code file: its rows have no indent, and a tab shows as spaces.
    pub(super) code: bool,
    /// The kinds of each line, and whether they are of the lines as they are now, not the last
    /// kinds of their place.
    pub(super) lines: BTreeMap<usize, (&'a Kinds, bool)>,
    /// The lines of the front matter, whose rows after the first start with an indent.
    pub(super) front: Range<usize>,
}

/// A run of code of a document for the view: its language, whether every language is on, the
/// identity of its document, and its first line there.
pub(super) type Place<'p> = (&'p str, bool, u64, usize);

impl Decor {
    /// The kinds of the lines `want` of the run at `place`, whose chunks have the hashes `hashes`
    /// and whose line `i` has the text `text(i)`, by the line of the document. A line whose chunk
    /// the cache has not has the last kinds of the same line of the document, if it had any; a line
    /// that an edit changed has the last kinds of its place (VIEW-7, DOC-6).
    pub(super) fn lines_of<'t>(
        &self,
        (lang, every, doc, first): Place,
        hashes: &[u64],
        want: Range<usize>,
        text: impl Fn(usize) -> &'t str,
    ) -> Vec<(usize, (&Kinds, bool))> {
        let chunks = self.chunks(lang, every, hashes);
        let now = |i: usize| {
            chunks
                .get(i / CHUNK)
                .copied()
                .flatten()
                .and_then(|chunk| chunk.get(i % CHUNK))
                .map(|k| (k, true))
        };
        let last = |i: usize| self.last(lang, every, doc, text(i)).map(|k| (k, false));
        let at = |i: usize| {
            self.last_at(lang, every, doc, (first + i, text(i)))
                .map(|k| (k, false))
        };
        want.filter_map(|i| {
            now(i)
                .or_else(|| last(i))
                .or_else(|| at(i))
                .map(|k| (first + i, k))
        })
        .collect()
    }
}

impl<'a> Lit<'a> {
    /// The kinds that `decor` has of the lines of code of the rows `rows` of `kept`.
    pub fn of(kept: &Kept, decor: &'a Decor, rows: Range<usize>) -> Lit<'a> {
        let mut lines = BTreeMap::new();
        for run in kept
            .code_runs(rows)
            .into_iter()
            .filter(|run| !decor.off(&run.lang, run.every))
        {
            let hashes = kept.run_hashes(&run, run.want.end - 1);
            let place = (run.lang.as_str(), run.every, kept.id(), run.first);
            lines.extend(decor.lines_of(place, &hashes, run.want.clone(), |i| {
                kept.source()[run.first + i].0.as_str()
            }));
        }
        // A line of a comment of documentation renders as markdown, with colors of its own
        // (FILES-119).
        lines.retain(|line, _| !kept.shows_comment(*line));
        Lit {
            code: kept.is_code(),
            lines,
            front: kept.front_lines(),
        }
    }

    /// The row `row` of the chars `from..to` of the source line `line`, `text`, with the kinds of
    /// its code; none when the cache has none for the line.
    pub fn paint(
        &self,
        row: &Row,
        (line, from, to): (usize, usize, usize),
        text: &str,
    ) -> Option<Row> {
        let (kinds, now) = self.lines.get(&line)?;
        let mut each: Vec<Kind> = kinds
            .iter()
            .flat_map(|(n, kind)| iter::repeat_n(*kind, *n))
            .collect();
        let chars: Vec<char> = text.chars().collect();
        // A chunk has kinds only for the lines of its hash.
        debug_assert!(
            !now || each.len() == chars.len(),
            "the kinds of a chunk are of its lines"
        );
        // The last kinds of an edited line cover its chars as they are now, plain past their end.
        each.resize(chars.len(), Kind::Plain);
        // The indent of the panel before the first row of a line of a fence is no char of it, nor
        // the indent of a row after the first of a line of the front matter.
        let lead = match (self.front.contains(&line), from == 0) {
            (true, first) => {
                if first {
                    0
                } else {
                    2
                }
            }
            (false, first) => {
                if !self.code && first {
                    2
                } else {
                    0
                }
            }
        };
        let wide = |c: &char| {
            if self.code && *c == '\t' {
                TAB_WIDTH
            } else {
                1
            }
        };
        let to = to.min(chars.len()).max(from);
        let row_kinds: Vec<Kind> = iter::repeat_n(Kind::Plain, lead)
            .chain(
                chars[from..to]
                    .iter()
                    .zip(&each[from..to])
                    .flat_map(|(c, k)| iter::repeat_n(*k, wide(c))),
            )
            .collect();
        Some(row.clone().with_kinds(&row_kinds))
    }

    /// The rows `part` of a block whose first source line is `line`, of its rows with the start of
    /// each in the block and whether each is code, and of its source lines `src`: each row of code
    /// with the kinds that the cache has, the others as they are (DOC-6).
    pub fn rows(
        &self,
        (rows, starts, code): BlockRows,
        part: Range<usize>,
        (line, src): (usize, &[(String, Mark)]),
    ) -> Vec<Row> {
        let painted = |k: usize| {
            // A row of code, or of the front matter, which is no code of the render.
            let (l, from) =
                starts.get(k).copied().flatten().filter(|(l, _)| {
                    code.get(k) == Some(&true) || self.front.contains(&(line + l))
                })?;
            let text = src.get(l)?;
            // The row ends where the next row of the line starts, else at the end of the line.
            let to = starts
                .get(k + 1)
                .copied()
                .flatten()
                .filter(|(l2, c2)| *l2 == l && *c2 > from)
                .map_or(usize::MAX, |(_, c2)| c2);
            self.paint(&rows[k], (line + l, from, to), &text.0)
        };
        part.map(|k| painted(k).unwrap_or_else(|| rows[k].clone()))
            .collect()
    }
}
