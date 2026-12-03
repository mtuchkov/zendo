//! Code blocks and front matter: their highlighted pieces.
use super::*;
use crate::text::highlight::Rows;
use super::split::Parse;
use std::sync::Arc;

/// The second word of the fence of a whole file: `` ```rs file ``.
pub const FILE_FENCE: &str = "file";

/// The highlighted pieces of each logical line.
pub(super) type Pieces = HashMap<usize, Vec<(Kind, String)>>;

/// The highlighted pieces of each line of code: the fenced blocks, and the front matter as YAML;
/// with the fence `open` at the start of the lines, and the fence that is open at their end.
pub(super) fn code_pieces(logicals: &[Logical], open: Option<&Fence>) -> (Pieces, Option<Arc<Fence>>) {
    let mut out = front_pieces(logicals);
    let mut put = |idx: &mut dyn Iterator<Item = usize>, rows: Option<Rows>| out.extend(idx.zip(rows.into_iter().flatten()));
    let n = logicals.len();
    let is_fence = |k: &usize| !logicals[*k].verbatim && logicals[*k].text.trim_start().starts_with("```");
    let mut first = open.cloned();
    let mut at = 0;
    loop {
        // The fence and the first line of its body: open at the start, or opened by a line.
        let (f, body) = match first.take() {
            Some(f) => (f, at),
            None => match (at..n).find(is_fence) {
                Some(k) => (Fence::opened(&logicals[k].text), k + 1),
                None => return (out, None),
            },
        };
        let end = (body..n).find(is_fence).unwrap_or(n);
        let lines: Vec<String> = logicals[body..end].iter().map(|l| l.text.clone()).collect();
        let (rows, next) = f.go_on(&lines);
        put(&mut (body..end), rows);
        if end == n {
            return (out, Some(Arc::new(next)));
        }
        at = end + 1;
    }
}

/// The highlighted pieces of the lines of the front matter, as YAML: a long line wraps by them.
pub(super) fn front_pieces(logicals: &[Logical]) -> Pieces {
    let front: Vec<usize> = logicals.iter().enumerate().filter(|(_, l)| l.verbatim && l.text.trim() != "---").map(|(i, _)| i).collect();
    if front.is_empty() {
        return HashMap::new();
    }
    let lines: Vec<String> = front.iter().map(|i| logicals[*i].text.clone()).collect();
    front.into_iter().zip(crate::text::highlight::pieces("yaml", &lines).into_iter().flatten()).collect()
}

/// The lines `src` of a code file from the state of the highlight at their start: their rows as in
/// the render of the whole file, and the state at their end (DOC-8, DOC-16). The highlight of the
/// lines comes from the cache of the pieces, which the threads share.
pub(super) fn code_lines(src: &[(String, Mark)], width: usize, t: &Theme, at: Parse) -> (Rendered, Parse) {
    let lines: Vec<String> = src.iter().map(|(l, _)| l.clone()).collect();
    let (rows, next) = at.fence.as_deref().map_or((None, None), |f| {
        let (rows, next) = f.piece(&lines);
        (rows, Some(Arc::new(next)))
    });
    (crate::text::code::render_rows(&lines, rows.as_ref(), width, t), Parse { fence: next, ..at })
}
