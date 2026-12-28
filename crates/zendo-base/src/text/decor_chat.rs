//! The code of the fences of a message of the chat (DOC-3, ASYNC-4, BUDGET-1): the layout of a
//! message has no colors of code, as the geometry of a document has none. The frame asks the
//! runtime for the highlight of the fences of the messages near the screen, and the view paints
//! their rows from the cache. A message that grows keeps the chunks of its fences that did not
//! change, so the runtime parses only the chunk that a new line changed.
use super::{Arc, Ask, BTreeMap, CHUNK, Chunks, Decor, Lit, Mark, Range, Text};
use crate::text::ink::Row;
use crate::text::markdown::{Inked, Opener, fence_info};
use std::mem;

/// A fence with a language of a message: its first line in the message, its lines, and their text.
#[derive(Clone, Debug, PartialEq)]
struct Fenced {
    lang: String,
    every: bool,
    first: usize,
    len: usize,
    text: Text,
}

/// A row of code of a fence with a language: the row in the message, its fence, its line in the
/// fence, and the char of the line where the row starts.
type CodeRow = (usize, usize, usize, usize);

/// The code of the fences of a message of the chat, which the view paints from the cache.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Code {
    fences: Vec<Fenced>,
    /// The rows of code of the fences, in the order of the rows.
    rows: Vec<CodeRow>,
}

/// The fences with a language of the lines `src`: the line after the head of each and its lines.
/// A fence that no line closes, as one that the agent still writes, goes to the end.
/// The fences open and close by the rule of the render (NOTE-54).
fn fences(src: &[(String, Mark)]) -> Vec<(String, bool, Range<usize>)> {
    let mut open = None;
    // Each line that opens or closes a fence, and the fence that is open after it.
    let marks: Vec<(usize, Option<Opener>)> = src
        .iter()
        .enumerate()
        .filter_map(|(i, (line, _))| {
            let after = Opener::after(open, line);
            (after != mem::replace(&mut open, after)).then_some((i, after))
        })
        .collect();
    let heads = marks.iter().enumerate().filter(|(_, m)| m.1.is_some());
    heads
        .filter_map(|(k, &(head, _))| {
            let end = marks.get(k + 1).map_or(src.len(), |m| m.0);
            let (lang, every) = fence_info(&src[head].0);
            (!lang.is_empty()).then_some((lang, every, head + 1..end))
        })
        .collect()
}

impl Code {
    /// The code of the message `src` whose rows with no colors of code are `inked`.
    pub fn of(src: &[(String, Mark)], inked: &Inked) -> Code {
        let fences: Vec<Fenced> = fences(src)
            .into_iter()
            .map(|(lang, every, lines)| {
                let text = Arc::new(Chunks::of(
                    &src[lines.clone()],
                    lines.len().saturating_sub(1),
                ));
                Fenced {
                    lang,
                    every,
                    first: lines.start,
                    len: lines.len(),
                    text,
                }
            })
            .collect();
        let fence_of = |line: usize| {
            fences
                .iter()
                .position(|f| (f.first..f.first + f.len).contains(&line))
        };
        let code = |r: usize| inked.code.get(r).copied().unwrap_or(false);
        let row = |r: usize| {
            inked
                .starts
                .get(r)
                .copied()
                .flatten()
                .filter(|_| code(r))
                .and_then(|(line, ch)| fence_of(line).map(|f| (r, f, line - fences[f].first, ch)))
        };
        let rows = (0..inked.lines.len()).filter_map(row).collect();
        Code { fences, rows }
    }

    /// Whether the message has no code that a highlight colors.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The rows of code in the rows `rows`, each fence with the first and the end of its lines in them.
    fn lines_in(&self, rows: Range<usize>) -> BTreeMap<usize, Range<usize>> {
        let mut out: BTreeMap<usize, Range<usize>> = BTreeMap::new();
        let from = self.rows.partition_point(|r| r.0 < rows.start);
        for &(_, f, line, _) in self.rows[from..].iter().take_while(|r| r.0 < rows.end) {
            let lines = out.entry(f).or_insert(line..line + 1);
            *lines = lines.start.min(line)..lines.end.max(line + 1);
        }
        out
    }

    /// The asks for the highlight of the code of the rows `rows` of the message, whose last kinds
    /// are of the document `doc` (DOC-3, ASYNC-4).
    pub fn asks(&self, doc: u64, rows: Range<usize>) -> Vec<Ask> {
        let ask = |(f, lines): (usize, Range<usize>)| {
            let fence = &self.fences[f];
            let end = ((lines.end - 1).min(fence.len.saturating_sub(1)) / CHUNK + 1)
                .min(fence.text.hashes.len());
            let want = (lines.start / CHUNK).min(end.saturating_sub(1));
            Ask {
                lang: fence.lang.clone(),
                every: fence.every,
                doc,
                first: fence.first,
                text: Arc::clone(&fence.text),
                end,
                want,
            }
        };
        self.lines_in(rows)
            .into_iter()
            .filter(|(f, _)| !self.fences[*f].text.hashes.is_empty())
            .map(ask)
            .collect()
    }

    /// The kinds that `decor` has of the lines of code of the rows `rows`, as the message `doc`
    /// shows them.
    pub fn lit<'a>(&self, decor: &'a Decor, doc: u64, rows: Range<usize>) -> Lit<'a> {
        let mut lines = BTreeMap::new();
        for (f, want) in self.lines_in(rows) {
            let fence = &self.fences[f];
            if decor.off(&fence.lang, fence.every) {
                continue;
            }
            let end = ((want.end - 1) / CHUNK + 1).min(fence.text.hashes.len());
            let place = (fence.lang.as_str(), fence.every, doc, fence.first);
            lines.extend(decor.lines_of(place, &fence.text.hashes[..end], want, |i| {
                fence.text.line(i).unwrap_or_default()
            }));
        }
        Lit {
            code: false,
            lines,
            front: 0..0,
        }
    }

    /// The row `k` of the message, `row`, with the kinds of its code in `lit`; none when it is no
    /// row of code, or the cache has none for its line.
    pub fn paint(&self, lit: &Lit, k: usize, row: &Row) -> Option<Row> {
        let at = self.rows.binary_search_by_key(&k, |r| r.0).ok()?;
        let (_, f, line, from) = self.rows[at];
        // The row ends where the next row of the line starts, else at the end of the line.
        let to = self
            .rows
            .get(at + 1)
            .filter(|next| (next.1, next.2) == (f, line) && next.3 > from)
            .map_or(usize::MAX, |next| next.3);
        let fence = &self.fences[f];
        lit.paint(row, (fence.first + line, from, to), fence.text.line(line)?)
    }
}

#[cfg(test)]
#[path = "decor_chat_tests.rs"]
mod tests;
