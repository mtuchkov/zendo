//! The query that the list of the find panel shows, and the matches of rank, made once for each
//! query and each walk (find-sort.md, find-regex.md): a list that is made again on a key, a title or
//! a page reads no path and no rule again (FIND-36, FIND-46, FIND-61, FIND-67).
use super::Find;
use super::msg::Out;
use crate::core::shared::find_grep::{self, Ask, Hit};
use crate::core::shared::find_rules::Order;
use crate::text::find_member;
use std::cmp::Reverse;
use std::mem;
use std::path::{Path, PathBuf};

/// A file whose path matches the query of the list: the modes that take it, and whether it may be
/// text by its kind: markdown, code, or included by a rule (FIND-61, FIND-63).
#[derive(Clone, Debug)]
pub struct PathMatch {
    pub modes: [Option<bool>; 3],
    pub kind_text: bool,
}

/// A match in the text: the modes that take its file, and whether its path matches the query.
#[derive(Clone, Debug)]
pub struct TextMatch {
    pub modes: [Option<bool>; 3],
    pub by_path: bool,
}

/// The matches of rank of the query of the list.
#[derive(Default)]
pub(super) struct Ranked {
    /// The paths of the files of the walk in lower case, as the rules match them: made once for
    /// each walk.
    lower: Vec<String>,
    /// The files whose path matches, by their index in the files of the walk, in the order of the
    /// walk.
    paths: Vec<(usize, PathMatch)>,
    /// One for each match in the text, in the order of the matches.
    text: Vec<TextMatch>,
}

/// The query of the list: the last valid one (FIND-46). `blank`: the query is empty.
#[derive(Default)]
pub(super) struct Searched {
    ask: Option<Ask>,
    blank: bool,
}

impl Find {
    /// What the list shows the matches of: the last valid query (FIND-46).
    pub fn searched(&self) -> Option<&Ask> {
        self.searched.ask.as_ref()
    }

    /// The query of the list is empty: the recent files show (FIND-2).
    pub fn blank(&self) -> bool {
        self.searched.blank
    }

    /// The files whose path matches the query of the list, in the order of the walk (FIND-9).
    pub fn path_matches(&self) -> impl Iterator<Item = (&PathBuf, &PathMatch)> {
        let files = self.files().unwrap_or_default();
        self.ranked
            .paths
            .iter()
            .filter_map(|(i, m)| Some((files.get(*i)?, m)))
    }

    /// The matches in the text in the order of rank: the whole ID first, the most hits first, then
    /// by path (FIND-61).
    pub fn text_matches(&self) -> impl Iterator<Item = (&Hit, &TextMatch)> {
        self.text_hits().iter().zip(&self.ranked.text)
    }

    /// The path of `p` that the rules and the query match: a note of the notes repo as `notes/…`
    /// (FIND-18, FIND-56).
    pub(in crate::core) fn shown(&self, p: &Path) -> String {
        find_member::shown_of(&self.roots.0, p)
    }

    /// The path of `p` from the root of the repository, the first root of the walk.
    pub(super) fn rel(&self, p: &Path) -> String {
        let root = self
            .roots
            .0
            .first()
            .map(PathBuf::as_path)
            .unwrap_or(Path::new(""));
        p.strip_prefix(root).unwrap_or(p).display().to_string()
    }

    /// The query `ask` is the query of the list now; `blank`: it is empty.
    pub(super) fn search_for(&mut self, ask: Option<Ask>, blank: bool) {
        self.searched = Searched { ask, blank };
        self.rank_paths();
    }

    /// The files of a walk came with their paths in lower case, which the worker made: the matches
    /// of the query by path follow.
    pub(super) fn walked(&mut self, lower: Vec<String>) {
        self.ranked.lower = lower;
        self.rank_paths();
    }

    /// The files whose path matches the query of the list, with their modes: once for each query,
    /// walk, and read of the syntaxes or the rules, in rank; dir has its pages (FIND-62).
    pub(super) fn rank_paths(&mut self) {
        let query = self
            .searched()
            .filter(|_| self.order == Order::Rank)
            .and_then(Ask::path_query);
        let files = self.files().unwrap_or_default();
        let found = query.map(|q| {
            self.ranked
                .lower
                .iter()
                .enumerate()
                .filter(|(_, low)| q.matches_lower(low))
                .map(|(i, _)| i)
                .collect::<Vec<_>>()
        });
        let paths = found
            .unwrap_or_default()
            .into_iter()
            .filter_map(|i| Some((i, self.path_match(files.get(i)?))))
            .collect();
        self.ranked.paths = paths;
    }

    fn path_match(&self, p: &Path) -> PathMatch {
        let shown = self.shown(p);
        let kind_text =
            find_member::is_md(p) || self.code().is_code(p) || self.rules().included(&shown);
        PathMatch {
            modes: self.modes_of(p, &shown),
            kind_text,
        }
    }

    /// The matches in the text came: they sort in the order of rank once, each with its modes
    /// (FIND-61).
    pub(super) fn rank_hits(&mut self, mut hits: Vec<Hit>) {
        hits.sort_by(|a, b| {
            (!a.exact, Reverse(a.count), &a.path).cmp(&(!b.exact, Reverse(b.count), &b.path))
        });
        let query = self.searched().and_then(Ask::path_query);
        let text = hits.iter().map(|h| {
            let shown = self.shown(&h.path);
            TextMatch {
                modes: self.modes_of(&h.path, &shown),
                by_path: query.as_ref().is_some_and(|q| q.matches(&shown)),
            }
        });
        self.ranked.text = text.collect();
        self.hits = hits;
    }

    /// The modes Notes, Docs and Code that take the file `p`, with the path `shown`, each with
    /// whether it takes its text too (FIND-49, FIND-51 to FIND-53).
    pub(in crate::core) fn modes_of(&self, p: &Path, shown: &str) -> [Option<bool>; 3] {
        find_member::modes_of(self.rules(), self.code(), &self.roots.1, p, shown)
    }

    /// The panel opens or closes: the files of the walk, their titles, the matches and the pages
    /// go, the worker forgets them too (ADR 0038).
    pub(super) fn forget_walk(&mut self) {
        (self.files, self.ranked) = (None, Ranked::default());
        self.forget_hits();
        self.forget_meta();
        self.forget_pages();
    }

    /// The matches in the text go: a new query, or a switch of the order.
    pub(super) fn forget_hits(&mut self) {
        self.hits.clear();
        self.ranked.text.clear();
    }

    /// What the worker sent: the rules, the files and the kinds of this open of the panel, the hits
    /// of the last query; the list follows.
    pub(super) fn found(&mut self, out: find_grep::Out, open: bool) -> Vec<Out> {
        match out {
            find_grep::Out::Rules { open: n, rules } if open && n == self.opened => {
                // The order of the settings of this open, unless the user switched it (FIND-60).
                let order = if self.switched {
                    self.order
                } else {
                    rules.order()
                };
                let page = order == Order::Dir && rules.page() != self.rules.page();
                let again = order != self.order || page;
                (self.order, self.rules) = (order, *rules);
                // The search runs again in the new order or with the new page, from the first row.
                if again {
                    return self.again();
                }
                self.kinds_changed();
            }
            find_grep::Out::Files {
                open: n,
                files,
                lower,
            } if open && n == self.opened => {
                self.files = Some(files);
                self.walked(lower);
            }
            find_grep::Out::Code { open: n, code } if open && n == self.opened => {
                self.code = code;
                self.kinds_changed();
            }
            find_grep::Out::Hits { seq, hits } if seq == self.seq => {
                self.rank_hits(hits);
                self.running = false;
            }
            find_grep::Out::Page {
                seq,
                fill,
                from,
                to,
                paths,
                hits,
                end,
            } if seq == self.seq && self.awaited(fill, from) => {
                self.page_came((paths, hits, end), to)
            }
            _ => return Vec::new(),
        }
        vec![Out::List]
    }

    /// The rules or the kinds of the files changed: the modes of the matches of rank follow.
    fn kinds_changed(&mut self) {
        self.rank_paths();
        if self.order == Order::Rank {
            let hits = mem::take(&mut self.hits);
            self.rank_hits(hits);
        }
    }
}
