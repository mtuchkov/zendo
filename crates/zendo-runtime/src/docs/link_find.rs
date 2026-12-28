//! The target of a link (docs/zendo/panes/links.md, ADR 0031): where its targets are, and the
//! headings of a markdown text. The parser gives the candidates at the cursor, and the runtime
//! opens the first whose target exists (`runtime::docs::link_resolve`); the core reads no file.
use crate::text::markdown::Opener;
use std::path::{Path, PathBuf};

/// Where the targets of a text are: the folders of a relative path in order, the notes, the home
/// folder, and the document of the text (LINK-7).
pub struct Bases<'a> {
    pub dirs: &'a [PathBuf],
    pub notes: &'a Path,
    pub home: Option<&'a Path>,
    pub doc: Option<&'a Path>,
}

/// The headings of a markdown text, by line index, without the `#` marks around them; not in a
/// code block or in the front matter.
pub fn headings(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let front = if text.starts_with("---\n") {
        text.lines()
            .skip(1)
            .position(|l| l == "---")
            .map_or(0, |e| e + 2)
    } else {
        0
    };
    // The code blocks open and close by the rule of read mode (NOTE-54).
    let mut open: Option<Opener> = None;
    text.lines()
        .enumerate()
        .skip(front)
        .filter_map(move |(i, l)| {
            let code = open.is_some();
            open = Opener::after(open, l);
            let t = l.trim_start();
            let h = t.trim_start_matches('#');
            (!code && open.is_none() && h.len() < t.len() && h.starts_with(' '))
                .then(|| (i, h.trim().trim_end_matches('#')))
        })
}

#[cfg(test)]
#[path = "link_find_tests.rs"]
mod tests;
