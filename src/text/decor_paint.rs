//! The view puts the kinds of code from its cache on the rows of the model (DOC-3, DOC-6, VIEW-7):
//! a row of code whose line the cache has gets the kinds of its chars. A line whose chunk changed
//! keeps the last kinds of its place until the new ones come, on its chars as they are now
//! (VIEW-7); a line that the cache never had stays plain. The rows keep their text and their wrap.
use super::*;
use crate::text::editor::TAB_WIDTH;
use crate::text::ink::Row;

/// The rows of a block, the start of each in the block (its source line and char), and whether
/// each is code.
pub type BlockRows<'r> = (&'r [Row], &'r [Option<(usize, usize)>], &'r [bool]);

/// The kinds of the lines of code of a window of a document that the cache has.
pub struct Lit<'a> {
    /// A code file: its rows have no indent, and a tab shows as spaces.
    code: bool,
    /// The kinds of each line, and whether they are of the lines as they are now, not the last
    /// kinds of their place.
    lines: BTreeMap<usize, (&'a Kinds, bool)>,
}

impl<'a> Lit<'a> {
    /// The kinds that `decor` has of the lines of code of the rows `rows` of `kept`.
    pub fn of(kept: &Kept, decor: &'a Decor, rows: Range<usize>) -> Lit<'a> {
        let mut lines = BTreeMap::new();
        for run in kept.code_runs(rows).into_iter().filter(|run| !decor.off(&run.lang, run.every)) {
            let hashes = kept.run_hashes(&run, run.want.end - 1);
            let chunks = decor.chunks(&run.lang, run.every, &hashes);
            // A line whose chunk the cache has not has the last kinds of the same line of the
            // document, if it had any (VIEW-7, DOC-6).
            let now = |i: usize| chunks.get(i / CHUNK).copied().flatten().and_then(|chunk| chunk.get(i % CHUNK)).map(|k| (k, true));
            let last = |i: usize| decor.last(&run.lang, run.every, kept.id(), &kept.source()[run.first + i].0).map(|k| (k, false));
            let line = |i: usize| now(i).or_else(|| last(i)).map(|k| (run.first + i, k));
            lines.extend(run.want.clone().filter_map(line));
        }
        Lit { code: kept.is_code(), lines }
    }

    /// The row `row` of the chars `from..to` of the source line `line`, `src`, with the kinds of
    /// its code; none when the cache has none for the line, or the line has a mark of a diff.
    pub fn paint(&self, row: &Row, (line, from, to): (usize, usize, usize), src: &(String, Mark)) -> Option<Row> {
        let (kinds, now) = self.lines.get(&line).filter(|_| src.1 == Mark::None)?;
        let mut each: Vec<Kind> = kinds.iter().flat_map(|(n, kind)| std::iter::repeat_n(*kind, *n)).collect();
        let chars: Vec<char> = src.0.chars().collect();
        if *now && each.len() != chars.len() {
            return None;
        }
        // The last kinds of an edited line cover its chars as they are now, plain past their end.
        each.resize(chars.len(), Kind::Plain);
        // The indent of the panel before the first row of a line of a fence is no char of it.
        let lead = if !self.code && from == 0 { 2 } else { 0 };
        let wide = |c: &char| if self.code && *c == '\t' { TAB_WIDTH } else { 1 };
        let to = to.min(chars.len()).max(from);
        let row_kinds: Vec<Kind> = std::iter::repeat_n(Kind::Plain, lead).chain(chars[from..to].iter().zip(&each[from..to]).flat_map(|(c, k)| std::iter::repeat_n(*k, wide(c)))).collect();
        Some(row.clone().with_kinds(&row_kinds))
    }

    /// The rows `part` of a block whose first source line is `line`, of its rows with the start of
    /// each in the block and whether each is code, and of its source lines `src`: each row of code
    /// with the kinds that the cache has, the others as they are (DOC-6).
    pub fn rows(&self, (rows, starts, code): BlockRows, part: Range<usize>, (line, src): (usize, &[(String, Mark)])) -> Vec<Row> {
        let painted = |k: usize| {
            let (l, from) = starts.get(k).copied().flatten().filter(|_| code.get(k) == Some(&true))?;
            let text = src.get(l)?;
            // The row ends where the next row of the line starts, else at the end of the line.
            let to = starts.get(k + 1).copied().flatten().filter(|(l2, c2)| *l2 == l && *c2 > from).map_or(usize::MAX, |(_, c2)| c2);
            self.paint(&rows[k], (line + l, from, to), text)
        };
        part.map(|k| painted(k).unwrap_or_else(|| rows[k].clone())).collect()
    }
}
