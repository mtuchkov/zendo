//! The target of a link on the disk (docs/zendo/panes/links.md, ADR 0031): the parser gives the
//! candidates at the cursor, and the first whose target exists opens: a file, a note, a heading of
//! a markdown file, a web address. The runtime calls this; the core reads no file.
use crate::text::link_ref::{Found, Target};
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

/// The first candidate whose target exists: a path in the first folder that has it, a note, a
/// heading, a web address. Where none exists, the target of the first explicit link is missing
/// (LINK-3, LINK-7, LINK-11, JUMP-3).
pub fn resolve(found: &[Found], b: &Bases) -> Option<Opening> {
    let hit = found.iter().find_map(|f| match &f.target {
        Target::Url(u) => Some(Opening::Url(u.clone())),
        Target::Note(n) => note_file(b.notes, n).map(|p| Opening::File(p, None)),
        Target::Path { path, line, .. } => find_file(path, b.dirs, b.home).map(|p| Opening::File(p, *line)),
        Target::Heading { path, slug } => {
            let p = if path.is_empty() { b.doc.map(Path::to_path_buf) } else { find_file(path, b.dirs, b.home) }?;
            heading_line(&p, slug).map(|l| Opening::File(p, Some(l)))
        }
    });
    hit.or_else(|| found.iter().find(|f| f.explicit).map(|f| Opening::Missing(label(&f.target))))
}

/// The line, from 1, of the heading of the markdown `file` with the slug, as GitHub finds it: a
/// second heading of the same name has `-1`, `%20` is a space; a `#` line in a code block or in the
/// front matter is none (JUMP-3).
fn heading_line(file: &Path, slug: &str) -> Option<u32> {
    if file.extension().is_none_or(|e| e != "md") {
        return None;
    }
    let want = slug.replace("%20", "-");
    let text = std::fs::read_to_string(file).ok()?;
    let mut seen = std::collections::HashMap::<String, usize>::new();
    let line = headings(&text).find_map(|(i, h)| {
        let base = crate::text::link_ref::slug(h);
        let n = seen.entry(base.clone()).or_default();
        let s = if *n == 0 { base } else { format!("{base}-{n}") };
        *n += 1;
        (s == want).then_some(i)
    })?;
    Some(line as u32 + 1)
}

/// The headings of a markdown text, by line index, without the `#` marks around them; not in a
/// code block or in the front matter.
fn headings(text: &str) -> impl Iterator<Item = (usize, &str)> {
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

/// The file of a path: from home, absolute, or in the first base that has it. A path through `..`
/// is the file that the disk resolves, also through a linked folder (`real`).
fn find_file(path: &str, bases: &[PathBuf], home: Option<&Path>) -> Option<PathBuf> {
    let p = match path.strip_prefix("~/") {
        Some(rest) => vec![home?.join(rest)],
        None if Path::new(path).is_absolute() => vec![PathBuf::from(path)],
        None => bases.iter().map(|b| b.join(path)).collect(),
    };
    let found = p.into_iter().find(|p| p.is_file())?;
    Some(if found.components().any(|c| c == std::path::Component::ParentDir) { real(&found, bases) } else { found })
}

/// The real file of `path`, in the spelling of the last base that holds it, as the root of the
/// repository, else its real path: the core takes `name/..` out of a path by its letters, which
/// through a linked folder names another file (LINK-2).
fn real(path: &Path, bases: &[PathBuf]) -> PathBuf {
    let Ok(file) = std::fs::canonicalize(path) else { return path.to_path_buf() };
    let held = |base: &PathBuf| std::fs::canonicalize(base).ok().and_then(|real| file.strip_prefix(real).ok().map(|rest| base.join(rest)));
    bases.iter().rev().find_map(held).unwrap_or(file)
}

/// The note whose file name ends with `name` (NOTE-11), the first by name. A backup `name~~` of
/// zendo is no note (WRITE-24, S73-4).
fn note_file(notes: &Path, name: &str) -> Option<PathBuf> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(notes).ok()?.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| !crate::atomic::is_backup(p)).collect();
    all.sort();
    all.into_iter().find(|p| p.is_file() && p.file_stem().is_some_and(|s| s.to_string_lossy().ends_with(name)))
}

fn label(t: &Target) -> String {
    match t {
        Target::Url(u) => u.clone(),
        Target::Note(n) => format!("[[{n}]]"),
        Target::Path { path, .. } => path.clone(),
        Target::Heading { path, slug } => format!("{path}#{slug}"),
    }
}

#[cfg(test)]
#[path = "link_find_tests.rs"]
mod tests;
