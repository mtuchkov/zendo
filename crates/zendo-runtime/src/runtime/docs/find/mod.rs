//! The search of the find panel, off the UI thread, with the search engine of ripgrep (ADR 0017):
//! one worker walks the repository when the panel opens and searches the text of the files on the
//! disk for each query. It keeps no copy of the text (FIND-36 to FIND-40). The values that the core
//! and the worker share are in `core::shared::find_grep`.
use crate::atomic;
use crate::core::shared::find_grep::{Ask, Hit};
use crate::text::code_kinds::CodeKinds;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

mod file;
mod pages;
mod read;
mod worker;
pub use worker::{Settings, Walk, Worker};

/// Every file under the roots that git does not ignore, outside hidden folders, sorted by path, with
/// no limit on the number (FIND-67); no backup `name~~` of zendo (WRITE-24).
pub fn walk(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = roots
        .iter()
        .flat_map(|r| {
            ignore::WalkBuilder::new(r)
                .hidden(true)
                .git_ignore(true)
                .require_git(false)
                .build()
                .flatten()
        })
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()) && !atomic::is_backup(e.path()))
        .map(ignore::DirEntry::into_path)
        .collect();
    files.sort();
    files
}

fn is_md(p: &Path) -> bool {
    p.extension().is_some_and(|e| e == "md")
}

/// Whether the search of `ask` reads the file `p`: an ID every file, a tag the markdown files only
/// (a file of code has no tags, FIND-33), the text the markdown and the code files (FIND-49).
fn reads(ask: &Ask, p: &Path, text: &TextFiles) -> bool {
    match ask {
        Ask::Id { .. } => true,
        Ask::Tag(_) => is_md(p),
        _ => is_md(p) || text.code.is_code(p) || text.included.contains(p),
    }
}

/// The files with a match, in parallel: the markdown files, the files of `text` (FIND-49, FIND-51), and
/// for an ID every file; None when `stop` says the search is old.
fn search(
    files: &[PathBuf],
    ask: &Ask,
    text: &TextFiles,
    stop: &(dyn Fn() -> bool + Sync),
) -> Option<Vec<Hit>> {
    let Some(query) = read::Compiled::of(ask) else {
        return Some(Vec::new());
    };
    read::with_readers(ask, &query, stop, |r| {
        r.read(files.iter().filter(|p| reads(ask, p, text)))
    })
}

/// The files whose text the search reads besides the markdown files: the code files, and the files
/// that an include of a mode names (FIND-49, FIND-51).
#[derive(Clone, Debug, Default)]
struct TextFiles {
    code: CodeKinds,
    included: HashSet<PathBuf>,
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
