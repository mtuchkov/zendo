//! Code blocks and front matter: their highlighted pieces.
use super::*;
use crate::text::highlight::{Carry, Rows};
use std::sync::Arc;

/// The second word of the fence of a whole file: `` ```rs file ``.
pub const FILE_FENCE: &str = "file";

/// The highlighted pieces of each logical line.
type Pieces = HashMap<usize, Vec<(Kind, String)>>;

/// A code fence that is open at the start of a block (DOC-16): its language, the state of its
/// highlight there, and a stamp of its lines before the block. Two fences are the same with the
/// same language and stamp: then the same lines render the same in both.
#[derive(Clone, Debug)]
pub struct Fence {
    lang: String,
    /// `file`: the fence of a whole file in the note pane, where every language is on.
    file: bool,
    /// None: the fence has no colors.
    carry: Option<Carry>,
    /// The lines of the fence so far; 0 for a fence with no colors, whose lines change nothing
    /// after them.
    stamp: u64,
}

impl PartialEq for Fence {
    fn eq(&self, other: &Self) -> bool {
        (&self.lang, self.file, self.stamp) == (&other.lang, other.file, other.stamp)
    }
}

impl Eq for Fence {}

impl std::hash::Hash for Fence {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        (&self.lang, self.file, self.stamp).hash(h);
    }
}

impl Fence {
    /// The fence that the line `head` opens, before its first line of code.
    fn opened(head: &str) -> Fence {
        let mut info = head.trim_start().trim_start_matches('`').split_whitespace();
        let lang = info.next().unwrap_or("").to_string();
        let file = info.next() == Some(FILE_FENCE);
        let carry = if lang.is_empty() { None } else { crate::text::highlight::start(&lang, file) };
        let stamp = if carry.is_some() { crate::core::ui::stamp(head) } else { 0 };
        Fence { lang, file, carry, stamp }
    }

    /// The pieces of the lines `body` of this fence, and the fence after them.
    fn go_on(&self, body: &[String]) -> (Option<Rows>, Fence) {
        let Some((rows, carry)) = self.carry.as_ref().and_then(|c| c.pieces(body)) else {
            return (None, Fence { carry: None, stamp: 0, ..self.clone() });
        };
        let stamp = crate::core::ui::stamp((self.stamp, body));
        (Some(rows), Fence { carry: Some(carry), stamp, ..self.clone() })
    }

    /// The pieces of a whole fence, from the cache of the highlight.
    fn whole(&self, body: &[String]) -> Option<Rows> {
        let pieces = if self.file { crate::text::highlight::file_pieces } else { crate::text::highlight::pieces };
        self.carry.as_ref().and_then(|_| pieces(&self.lang, body))
    }
}

/// The highlighted pieces of each line of code: the fenced blocks, and the front matter as YAML;
/// with the fence `open` at the start of the lines, and the fence that is open at their end.
pub(super) fn code_pieces(logicals: &[Logical], open: Option<&Fence>) -> (Pieces, Option<Arc<Fence>>) {
    let mut out = HashMap::new();
    let mut put = |idx: &mut dyn Iterator<Item = usize>, rows: Option<Rows>| out.extend(idx.zip(rows.into_iter().flatten()));
    let front: Vec<usize> = logicals.iter().enumerate().filter(|(_, l)| l.verbatim && l.text.trim() != "---").map(|(i, _)| i).collect();
    if !front.is_empty() {
        let lines: Vec<String> = front.iter().map(|i| logicals[*i].text.clone()).collect();
        put(&mut front.into_iter(), crate::text::highlight::pieces("yaml", &lines));
    }
    let n = logicals.len();
    let is_fence = |k: &usize| !logicals[*k].verbatim && logicals[*k].text.trim_start().starts_with("```");
    let mut first = open.cloned();
    let mut at = 0;
    loop {
        // The fence and the first line of its body: open at the start, or opened by a line.
        let (f, whole, body) = match first.take() {
            Some(f) => (f, false, at),
            None => match (at..n).find(is_fence) {
                Some(k) => (Fence::opened(&logicals[k].text), true, k + 1),
                None => return (out, None),
            },
        };
        let end = (body..n).find(is_fence).unwrap_or(n);
        let lines: Vec<String> = logicals[body..end].iter().map(|l| l.text.clone()).collect();
        if end == n {
            let (rows, next) = f.go_on(&lines);
            put(&mut (body..end), rows);
            return (out, Some(Arc::new(next)));
        }
        put(&mut (body..end), if whole { f.whole(&lines) } else { f.go_on(&lines).0 });
        at = end + 1;
    }
}
