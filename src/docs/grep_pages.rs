//! The search of the order dir: the files in the order of the paths, a page at a time, on the
//! worker of the find panel (FIND-62, FIND-66, FIND-74, FIND-75; ADR 0038).
use super::{Ask, Hit, TextFiles, search};
use crate::docs::find_member::{self, PathQuery};
use crate::docs::find_rules::FindRules;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The files that the search reads together. A page stops within them; the next page reads the
/// files after the stop again.
const CHUNK: usize = 256;

/// What a search of dir asks besides its query: the mode in view (3: All), and the number of its
/// files that make the page.
#[derive(Clone, Debug)]
pub struct DirAsk {
    pub view: usize,
    pub want: usize,
}

/// The files of the walk in the order of dir: by their path from the root component by component, a
/// note of the notes repo as `notes/…`, then by the whole path (FIND-18, FIND-62).
#[derive(Default)]
pub(super) struct Ordered {
    files: Vec<PathBuf>,
    shown: Vec<String>,
}

impl Ordered {
    pub(super) fn of(files: &[PathBuf], shown: impl Fn(&Path) -> String) -> Self {
        let mut all: Vec<(PathBuf, &PathBuf, String)> = files.iter().map(|p| (shown(p), p)).map(|(s, p)| (PathBuf::from(&s), p, s)).collect();
        all.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
        let (files, shown) = all.into_iter().map(|(_, p, s)| (p.clone(), s)).unzip();
        Self { files, shown }
    }
}

/// What the search needs to know of a file besides its path: the rules of `[find]`, the files
/// whose text it reads, and the notes folders (FIND-49, FIND-51).
pub(super) struct Kinds<'a> {
    pub rules: &'a FindRules,
    pub text: &'a TextFiles,
    pub notes: &'a [PathBuf],
}

/// One page: the files whose path matches, the files with matches in the text, and whether the
/// search reached the end of the files.
#[derive(Debug, Default)]
pub struct Page {
    pub paths: Vec<PathBuf>,
    pub hits: Vec<Hit>,
    pub end: bool,
}

/// A search of dir: its number, its query, and the place where its last page stopped. The hits of
/// a chunk serve only the page that read it: the next page reads the files after the stop again,
/// so no line of a file stays from one page to the next (FIND-38).
pub(super) struct Pager {
    pub seq: u64,
    ask: Ask,
    path: Option<PathQuery>,
    /// The next file of a page.
    at: usize,
    /// The end of the files that the search read.
    read: usize,
    ahead: HashMap<PathBuf, Hit>,
}

impl Pager {
    /// The query of the path and the text test of the modes come from the ask (FIND-62).
    pub(super) fn new(seq: u64, ask: Ask) -> Self {
        let path = ask.path_query();
        Self { seq, ask, path, at: 0, read: 0, ahead: HashMap::new() }
    }

    /// Go on through the files until the mode `view` has `want` more files or the end comes; None
    /// when `stop` says that the search is old (FIND-40, FIND-62, FIND-74).
    pub(super) fn next(&mut self, files: &Ordered, kinds: &Kinds, (view, want): (usize, usize), stop: &(dyn Fn() -> bool + Sync)) -> Option<Page> {
        let mut page = Page::default();
        let mut got = 0;
        while got < want && self.at < files.files.len() {
            if self.at == self.read {
                self.read_chunk(files, kinds, stop)?;
            }
            got += self.take(files, kinds, &mut page).map_or(0, |modes| usize::from(view == find_member::ALL || modes.contains(&view)));
        }
        page.end = self.at >= files.files.len();
        (self.read, self.ahead) = (self.at, HashMap::new());
        Some(page)
    }

    /// Search the text of the next chunk of files with the threads of the search (ADR 0017).
    fn read_chunk(&mut self, files: &Ordered, kinds: &Kinds, stop: &(dyn Fn() -> bool + Sync)) -> Option<()> {
        let to = (self.at + CHUNK).min(files.files.len());
        self.ahead = search(&files.files[self.at..to], &self.ask, kinds.text, stop)?.into_iter().map(|h| (h.path.clone(), h)).collect();
        self.read = to;
        Some(())
    }

    /// Take the next file into the page, when a list has it: the modes whose lists have it.
    fn take(&mut self, files: &Ordered, kinds: &Kinds, page: &mut Page) -> Option<Vec<usize>> {
        let (p, shown) = (&files.files[self.at], files.shown[self.at].as_str());
        self.at += 1;
        let by_path = self.path.as_ref().is_some_and(|q| q.matches(shown));
        let hit = self.ahead.remove(p);
        let modes = self.modes(kinds, (p, shown), by_path, hit.is_some())?;
        if by_path {
            page.paths.push(p.clone());
        }
        page.hits.extend(hit);
        Some(modes)
    }

    /// The modes whose list has the file; none for a file found by its path alone that is not text.
    fn modes(&self, kinds: &Kinds, (p, shown): (&Path, &str), by_path: bool, by_text: bool) -> Option<Vec<usize>> {
        if !by_path && !by_text {
            return None;
        }
        let taken = find_member::modes_of(kinds.rules, &kinds.text.code, kinds.notes, p, shown);
        let modes = find_member::row_modes(taken, by_path, by_text, self.ask.text());
        (!modes.is_empty() && (by_text || find_member::is_md(p) || crate::docs::tree::is_text(p))).then_some(modes)
    }
}
