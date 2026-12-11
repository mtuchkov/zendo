//! The target of a link (docs/zendo/panes/links.md, ADR 0031): what a link opens, where its targets
//! are, and the headings of a markdown text. The parser gives the candidates at the cursor, and the
//! runtime opens the first whose target exists (`runtime::link_resolve`); the core reads no file.
use std::path::{Path, PathBuf};

/// What a link opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opening {
    /// A file, with the line of the link.
    File(PathBuf, Option<u32>),
    Url(String),
    /// The target of a markdown or a note link that does not exist (LINK-11).
    Missing(String),
}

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
    let front = if text.starts_with("---\n") { text.lines().skip(1).position(|l| l == "---").map_or(0, |e| e + 2) } else { 0 };
    let mut fence: Option<&str> = None;
    text.lines().enumerate().skip(front).filter_map(move |(i, l)| {
        let t = l.trim_start();
        let mark = ["```", "~~~"].into_iter().find(|m| t.starts_with(m));
        match (fence, mark) {
            (None, Some(m)) => fence = Some(m),
            (Some(f), Some(m)) if f == m => fence = None,
            _ => {}
        }
        let h = t.trim_start_matches('#');
        (fence.is_none() && mark.is_none() && h.len() < t.len() && h.starts_with(' ')).then(|| (i, h.trim().trim_end_matches('#')))
    })
}
