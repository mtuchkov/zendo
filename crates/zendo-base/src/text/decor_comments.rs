//! The comments of a line of code, as the cache of the highlight has its kinds (LINK-5): the
//! search of a link counts a note link in a code file only in a comment.
use super::{CHUNK, Decor, Kind, Kinds, Range};

impl Decor {
    /// The chars of the comments of the line `line` of a run in the language `lang`, with every
    /// language on or not, whose chunks up to the one of the line have the hashes `hashes`: from
    /// 0, end exclusive, each comment merged. None while the cache has no kinds of the line as it
    /// is now.
    pub fn comments(
        &self,
        (lang, every): (&str, bool),
        hashes: &[u64],
        line: usize,
    ) -> Vec<Range<usize>> {
        let chunks = self.chunks(lang, every, hashes);
        let kinds = chunks
            .get(line / CHUNK)
            .copied()
            .flatten()
            .and_then(|chunk| chunk.get(line % CHUNK));
        kinds.map_or_else(Vec::new, spans)
    }
}

/// The chars of the runs of the kind comment of `kinds`, a run next to another merged.
fn spans(kinds: &Kinds) -> Vec<Range<usize>> {
    let mut at = 0;
    let mut out: Vec<Range<usize>> = Vec::new();
    for (n, kind) in kinds {
        let run = at..at + n;
        at = run.end;
        match out.last_mut() {
            _ if *kind != Kind::Comment => {}
            Some(last) if last.end == run.start => last.end = run.end,
            _ => out.push(run),
        }
    }
    out
}

#[cfg(test)]
#[path = "decor_comments_tests.rs"]
mod tests;
