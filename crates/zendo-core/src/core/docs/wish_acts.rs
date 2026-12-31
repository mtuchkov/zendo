//! The acts of the fit, the tabs, the asks of the jobs of the agent and the tree that the root asks
//! of the docs group, which the group decides with its own facts (ADR 0048, rule 2; plan part 8):
//! `Docs::wish` gives them here.
use super::{Docs, Msg, Out, Wish};
use crate::core::shared::At;
use std::path::{Path, PathBuf};

impl Docs {
    /// An act of part 8 that the root asks: the group decides it with its facts. The other acts go
    /// through `Docs::wish`, which gives none of them here.
    pub(super) fn act(&mut self, wish: Wish, at: At) -> Vec<Out> {
        match wish {
            Wish::Fit(fit) => self.fit(fit, at),
            Wish::TabShown { .. } if self.follows() => Vec::new(),
            Wish::TabShown { session, path } if self.large_place_waits() => {
                self.tab_mode(session, &path, at)
            }
            Wish::TabShown { session, path } => self.route(Msg::tab_shown(session, path), at),
            Wish::TabLeft { session, path } if self.tab_writes(session) => {
                self.act(Wish::TabShown { session, path }, at)
            }
            Wish::ScanTree {
                root,
                notes,
                under,
                session,
            } => self.scan_tree((root, notes, under), session, at),
            Wish::Confirm(yes) => {
                let folder = self.tree_view().folder.clone();
                self.route(Msg::library_confirm(yes, folder), at)
            }
            Wish::FloatRect(_) if !self.float_open() => Vec::new(),
            Wish::FloatRect(rect) => {
                let mut outs = self.route(Msg::editor_float_rect(rect), at);
                outs.push(Out::FloatFits);
                outs
            }
            Wish::CloseFloat => self.close_float(at),
            Wish::AskChanges { label, old, new } => {
                let rel = self.library_view().current.map(|p| self.rel_of(p));
                let rel = rel.unwrap_or_default();
                self.route(Msg::work_ask_changes(label, rel, old, new), at)
            }
            Wish::RecapReady(rel) => {
                let mut titles = self.titles().into_iter();
                let title = titles.find(|(path, _)| self.rel_of(path) == rel);
                let title = title.map_or(rel, |(_, title)| title);
                vec![Out::Flash(format!("recap ready: {title}"))]
            }
            Wish::Tabs(act) => self.tabs_act(act, at),
            Wish::TabThere(path) if self.is_there(&path) => Vec::new(),
            Wish::TabThere(_) => self.route(Msg::library_reload(), at),
            _ => Vec::new(),
        }
    }

    /// The open tree scans again: in a repository with its views and the Notes view, else the
    /// notes folder alone.
    fn scan_tree(
        &mut self,
        (root, notes, under): (PathBuf, Option<PathBuf>, PathBuf),
        session: usize,
        at: At,
    ) -> Vec<Out> {
        if !self.library_view().in_repo {
            return self.route(Msg::tree_scan_in(root, under), at);
        }
        let worktree = self.worktree_of(session);
        let mut outs = self.route(Msg::tree_scan(root, notes, worktree, session == 0), at);
        outs.extend(self.route(Msg::library_notes_view(), at));
        outs
    }

    /// The path of `path` from the repository root.
    fn rel_of(&self, path: &Path) -> String {
        let root = self.library_view().root;
        path.strip_prefix(root)
            .unwrap_or(path)
            .display()
            .to_string()
    }

    /// The float closes and tells its facts, the event of the close; with no float, nothing.
    fn close_float(&mut self, at: At) -> Vec<Out> {
        let Some(opened) = self.float_opened().filter(|_| self.float_open()) else {
            return Vec::new();
        };
        let (path, text) = (self.edit_path().cloned(), self.edit_text());
        let mut outs = self.route(Msg::editor_close_float(), at);
        outs.push(Out::FloatClosed { opened, path, text });
        outs
    }
}
