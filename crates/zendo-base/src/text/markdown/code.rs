//! Code blocks and front matter: their highlighted pieces.
use super::split::Parse;
use super::{Fence, HashMap, Inked, Kind, Logical, Mark, Opener};
use crate::text::highlight::Rows;
use crate::text::{code, highlight};
use std::sync::Arc;

/// The second word of the fence of a whole file: `` ```rs file ``.
pub const FILE_FENCE: &str = "file";

/// The highlighted pieces of each logical line.
pub(super) type Pieces = HashMap<usize, Vec<(Kind, String)>>;

/// The highlighted pieces of each line of code: the fenced blocks, and the front matter as YAML;
/// with the fence `open` at the start of the lines, and the fence that is open at their end.
pub(super) fn code_pieces(
    logicals: &[Logical],
    open: Option<&Fence>,
) -> (Pieces, Option<Arc<Fence>>) {
    let mut out = front_pieces(logicals);
    let mut put = |idx: &mut dyn Iterator<Item = usize>, rows: Option<Rows>| {
        out.extend(idx.zip(rows.into_iter().flatten()))
    };
    let n = logicals.len();
    let text = |k: usize| {
        Some(&logicals[k])
            .filter(|l| !l.verbatim)
            .map(|l| l.text.as_str())
    };
    let mut first = open.cloned();
    let mut at = 0;
    loop {
        // The fence and the first line of its body: open at the start, or opened by a line.
        let (f, body) = match first.take() {
            Some(f) => (f, at),
            None => match (at..n).find(|k| text(*k).is_some_and(|t| Opener::of(t).is_some())) {
                Some(k) => (Fence::opened(&logicals[k].text), k + 1),
                None => return (out, None),
            },
        };
        let closes = |k: &usize| text(*k).is_some_and(|t| f.opener().closes(t));
        let end = (body..n).find(closes).unwrap_or(n);
        let lines: Vec<String> = logicals[body..end].iter().map(|l| l.text.clone()).collect();
        let (rows, next) = f.go_on(&lines);
        put(&mut (body..end), rows);
        if end == n {
            return (out, Some(Arc::new(next)));
        }
        at = end + 1;
    }
}

/// The highlighted pieces of the lines of the front matter, as YAML, for a whole render: the render
/// puts their kinds on the chars of the rows, which wrap by words with no pieces (DOC-3).
pub(super) fn front_pieces(logicals: &[Logical]) -> Pieces {
    let front: Vec<usize> = logicals
        .iter()
        .enumerate()
        .filter(|(_, l)| l.verbatim && l.text.trim() != "---")
        .map(|(i, _)| i)
        .collect();
    if front.is_empty() {
        return HashMap::new();
    }
    let lines: Vec<String> = front.iter().map(|i| logicals[*i].text.clone()).collect();
    front
        .into_iter()
        .zip(highlight::pieces("yaml", &lines).into_iter().flatten())
        .collect()
}

/// The lines `src` of a code file: their rows as in the render of the whole file, with no
/// highlight, which the view takes from its cache (DOC-3, DOC-8, DOC-16); the lines of a comment of
/// documentation as one text of markdown (FILES-119, FILES-125).
pub(super) fn code_lines(src: &[(String, Mark)], width: usize, at: Parse) -> (Inked, Parse) {
    if at.doc.is_some() {
        return super::doc_comment::render(src, width, at);
    }
    let lines: Vec<String> = src.iter().map(|(l, _)| l.clone()).collect();
    (code::rows(&lines, None, width), at)
}
