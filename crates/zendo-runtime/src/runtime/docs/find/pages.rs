//! The search of the order dir: the files in the order of the paths, a page at a time, on the
//! worker of the find panel (FIND-62, FIND-66, FIND-74, FIND-75; ADR 0038).
use super::read::{self, Compiled};
use super::{TextFiles, reads};
use crate::core::shared::find_grep::{Ask, Hit};
use crate::core::shared::find_rules::FindRules;
use crate::runtime::platform::tree_walk;
use crate::text::find_member::shown_of;
use crate::text::find_member::{self, PathQuery};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The files that the search reads together. A page stops within them; the next page reads the
/// files after the stop again.
const CHUNK: usize = 256;

/// The files of the walk in the order of dir: by their path from the root component by component, a
/// note of the notes repo as `notes/…`, then by the whole path (FIND-18, FIND-62). It keeps the
/// indexes of the files of the walk, not their paths (FIND-67).
#[derive(Default)]
pub(super) struct Ordered {
    order: Vec<usize>,
}

impl Ordered {
    pub(super) fn of(files: &[PathBuf], shown: impl Fn(&Path) -> String) -> Self {
        let mut order: Vec<usize> = (0..files.len()).collect();
        order.sort_by_cached_key(|&i| (PathBuf::from(shown(&files[i])), i));
        Self { order }
    }
}

/// What the search needs to know of a file besides its path: the files of the walk, the roots that
/// name them, the rules of `[find]`, the files whose text it reads, and the notes folders (FIND-49,
/// FIND-51, FIND-56).
pub(super) struct Kinds<'a> {
    pub files: &'a [PathBuf],
    pub roots: &'a [PathBuf],
    pub rules: &'a FindRules,
    pub text: &'a TextFiles,
    pub notes: &'a [PathBuf],
}

/// One page: the files whose path matches, the files with matches in the text, whether the search
/// reached the end of the files, and the place after its last file, where the next page starts.
#[derive(Debug, Default)]
pub struct Page {
    pub paths: Vec<PathBuf>,
    pub hits: Vec<Hit>,
    pub end: bool,
    pub to: usize,
}

/// A search of dir: its number and its query. The panel keeps the place where its last page
/// stopped and sends it with the next one. The hits of a chunk serve only the page that read it: the
/// next page reads the files after the stop again, so no line of a file stays from one page to the
/// next (FIND-38).
pub(super) struct Pager {
    pub seq: u64,
    ask: Ask,
    path: Option<PathQuery>,
    /// The query of the text, compiled once for all the pages; None: no file has a match.
    query: Option<Compiled>,
}

/// Where a page is: the next file, the end of the files that the page read, and the hits of those
/// files.
#[derive(Default)]
struct Place {
    at: usize,
    read: usize,
    ahead: HashMap<PathBuf, Hit>,
}

impl Pager {
    /// The query of the path and the text test of the modes come from the ask (FIND-62).
    pub(super) fn new(seq: u64, ask: Ask) -> Self {
        let (path, query) = (ask.path_query(), Compiled::of(&ask));
        Self {
            seq,
            ask,
            path,
            query,
        }
    }

    /// Go through the files from the place `from` until the mode `view` has `want` more files or the
    /// end comes; None when `stop` says that the search is old or the mode left (FIND-40, FIND-62,
    /// FIND-74, FIND-75).
    pub(super) fn next(
        &self,
        files: &Ordered,
        kinds: &Kinds,
        (from, view, want): (usize, usize, usize),
        stop: &(dyn Fn() -> bool + Sync),
    ) -> Option<Page> {
        let look = Look {
            ask: &self.ask,
            path: self.path.as_ref(),
        };
        let mut place = Place {
            at: from,
            read: from,
            ahead: HashMap::new(),
        };
        match &self.query {
            Some(query) => read::with_readers(&self.ask, query, stop, |r| {
                look.fill(&mut place, (files, kinds), (view, want), |chunk| {
                    r.read(chunk)
                })
            }),
            None => look.fill(&mut place, (files, kinds), (view, want), |_| {
                Some(Vec::new())
            }),
        }
    }
}

/// What a page looks for in a file: the ask, and the query of the path.
struct Look<'a> {
    ask: &'a Ask,
    path: Option<&'a PathQuery>,
}

impl Look<'_> {
    /// The page from the place; `read` searches the text of a chunk of files.
    fn fill<'f>(
        &self,
        place: &mut Place,
        (files, kinds): (&Ordered, &Kinds<'f>),
        (view, want): (usize, usize),
        read: impl Fn(&mut dyn Iterator<Item = &'f PathBuf>) -> Option<Vec<Hit>>,
    ) -> Option<Page> {
        let mut page = Page::default();
        let mut got = 0;
        while got < want && place.at < files.order.len() {
            if place.at == place.read {
                let to = (place.at + CHUNK).min(files.order.len());
                let mut chunk = files.order[place.at..to]
                    .iter()
                    .map(|&i| &kinds.files[i])
                    .filter(|p| reads(self.ask, p, kinds.text));
                place.ahead = read(&mut chunk)?
                    .into_iter()
                    .map(|h| (h.path.clone(), h))
                    .collect();
                place.read = to;
            }
            let p = &kinds.files[files.order[place.at]];
            place.at += 1;
            got += self
                .take(kinds, (p, place.ahead.remove(p)), &mut page)
                .map_or(0, |modes| {
                    usize::from(view == find_member::ALL || modes.contains(&view))
                });
        }
        (page.end, page.to) = (place.at >= files.order.len(), place.at);
        Some(page)
    }

    /// Take the file `p` with its hit into the page, when a list has it: the modes whose lists have
    /// it.
    fn take(
        &self,
        kinds: &Kinds,
        (p, hit): (&PathBuf, Option<Hit>),
        page: &mut Page,
    ) -> Option<Vec<usize>> {
        let shown = shown_of(kinds.roots, p);
        let by_path = self.path.is_some_and(|q| q.matches(&shown));
        let modes = self.modes(kinds, (p, &shown), by_path, hit.is_some())?;
        if by_path {
            page.paths.push(p.clone());
        }
        page.hits.extend(hit);
        Some(modes)
    }

    /// The modes whose list has the file; none for a file found by its path alone that is not text.
    fn modes(
        &self,
        kinds: &Kinds,
        (p, shown): (&Path, &str),
        by_path: bool,
        by_text: bool,
    ) -> Option<Vec<usize>> {
        if !by_path && !by_text {
            return None;
        }
        let taken = find_member::modes_of(kinds.rules, &kinds.text.code, kinds.notes, p, shown);
        let modes = find_member::row_modes(taken, by_path, by_text, self.ask.text());
        (!modes.is_empty() && (by_text || find_member::is_md(p) || tree_walk::is_text(p)))
            .then_some(modes)
    }
}
