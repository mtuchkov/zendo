//! The files and the disk: `project-structure.toml` and the tree view that follows it, the fit of
//! the tree to the screen, and the changes that come from outside zendo.
use super::{Effect, Files};
use crate::docs::disk::{Seen, StructureNow};
use crate::docs::structure;
use crate::docs::tree::View;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

impl Files {
    /// The saved tree view, else the structure when the repo has one, else docs.
    pub fn apply_tree_view(&mut self, saved: &str, all: bool) {
        let has = self.tree.structure.as_ref().is_some_and(|s| s.main().next().is_some());
        self.tree.view = match View::from_name(saved) {
            Some(View::Structure) if !has => View::Docs,
            Some(v) => v,
            None if all => View::Text,
            None if has => View::Structure,
            None => View::Docs,
        };
    }

    /// `project-structure.toml` as the runtime read it; the reason stays when it does not parse.
    /// `saved` and `all` are the tree view that the state keeps.
    pub fn structure_loaded(&mut self, now: StructureNow, saved: &str, all: bool) -> Option<Effect> {
        let mut said = None;
        match now.structure {
            Some(Ok(s)) => {
                self.tree.structure = Some(s);
                self.structure_error = None;
                if now.issues > 0 {
                    said = Effect::flash(format!("{}: {} thing(s) zendo does not understand · zendo doctor --fix", structure::FILE, now.issues));
                }
            }
            Some(Err(e)) => {
                self.structure_error = Some(e.lines().next().unwrap_or("").to_string());
                said = Effect::flash(format!("{} does not parse · zendo doctor --fix", structure::FILE));
            }
            None => {
                self.tree.structure = None;
                self.structure_error = None;
            }
        }
        self.structure_seen = now.seen;
        self.apply_tree_view(saved, all);
        said
    }

    /// The next tick looks at the disk, without the wait of a second.
    pub fn look_again(&mut self) {
        self.disk_checked = None;
    }

    /// At most once a second, the model asks for a look at the disk.
    pub(crate) fn look_due(&mut self, now: Instant) -> bool {
        if self.disk_checked.is_some_and(|t| now.saturating_duration_since(t) < Duration::from_secs(1)) {
            return false;
        }
        self.disk_checked = Some(now);
        true
    }

    /// What a look at the disk found: the facts that the screen shows from it, and what changed
    /// since the last look. Changes made outside zendo come this way: Claude Code, git pull,
    /// another editor. The notes do not count as changed at the first look.
    pub(crate) fn seen(&mut self, seen: Seen, session: usize) -> Changed {
        let worktree = self.worktrees.contains(&session) != seen.worktrees.contains(&session);
        let absent = self.absent != seen.absent;
        self.repo = seen.repo;
        self.worktrees = seen.worktrees;
        self.absent = seen.absent;
        self.first_words = seen.prompt;
        self.branches.extend(seen.branches);
        let here = seen.open.filter(|(path, _)| self.current.as_ref() == Some(path));
        self.missing = here.as_ref().filter(|(_, there)| !there).map(|(path, _)| path.clone());
        // The open document came into being in the checkout of the session (FILES-44).
        if here.is_some_and(|(_, there)| there) && self.peek.on.is_none() && self.note().is_none() {
            self.reload();
        }
        let structure = seen.structure != self.structure_seen;
        self.structure_seen = seen.structure;
        let first = self.disk.1.is_none() && self.disk.0 == 0;
        let notes = seen.notes != self.disk && !first;
        self.disk = seen.notes;
        Changed { structure, notes, worktree, follow: std::mem::take(&mut self.follow), absent }
    }

    /// The worktree of agent session `n`, from the repo root, when the last look found it
    /// (SESSIONS-23).
    pub fn worktree_of(&self, n: usize) -> Option<PathBuf> {
        self.worktrees.contains(&n).then(|| crate::docs::tree::worktree::rel(n))
    }

    /// The branch of the checkout that holds `path`, as the last look found it (FILES-65).
    pub fn branch_at(&self, path: &Path) -> Option<String> {
        self.branches.get(path).cloned().flatten()
    }

    /// The paths of `wanted` whose branch no look has told yet; the model counts them as asked.
    pub(crate) fn unknown_branches(&mut self, wanted: Vec<PathBuf>) -> Vec<PathBuf> {
        let unknown: Vec<PathBuf> = wanted.into_iter().filter(|path| !self.branches.contains_key(path)).collect();
        self.branches.extend(unknown.iter().map(|path| (path.clone(), None)));
        unknown
    }

    /// The file or folder `path` is there, as the last look found it. A path that no look told
    /// about counts as there: the next look tells.
    pub fn is_there(&self, path: &Path) -> bool {
        !self.absent.contains(path)
    }

    /// The paths that the screen names and that the last look did not find.
    pub fn absent(&self) -> &std::collections::BTreeSet<PathBuf> {
        &self.absent
    }

    /// The active agent session is a different one: the answer of the next look makes the screen
    /// follow it, with the checkouts and the files as they are now (FILES-38, FILES-51).
    pub(crate) fn follow_at_look(&mut self) {
        self.follow = true;
    }

    /// The looks ask about `paths` from now on. True when a path is new: a look has to go now.
    pub(crate) fn watch(&mut self, paths: &[PathBuf]) -> bool {
        let new = paths.iter().any(|path| !self.asked.contains(path));
        if new {
            self.asked = paths.iter().cloned().collect();
        }
        new
    }

    /// The text that starts each new thread: the prompt file of the repository as the last look
    /// found it, else the prompt of zendo.
    pub fn prompt_text(&self) -> &str {
        self.first_words.as_deref().unwrap_or(crate::setup::state::DEFAULT_PROMPT)
    }

    /// The project structure file is there, as the last look found it.
    pub fn has_structure_file(&self) -> bool {
        self.structure_seen.is_some()
    }

    /// The root is a git repository.
    pub fn in_repo(&self) -> bool {
        self.repo
    }

    /// The file of the open document is not there, as the last look found it (FILES-40).
    pub fn open_missing(&self) -> bool {
        self.missing.is_some() && self.missing == self.current
    }

    /// The folder of the notes and the open document, for a look.
    pub(crate) fn look_at(&self) -> (PathBuf, Option<PathBuf>) {
        (self.store.dir.clone(), self.current.clone())
    }
}

/// What differs from the look before.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Changed {
    /// `project-structure.toml` changed.
    pub structure: bool,
    /// The notes folder or the open document changed.
    pub notes: bool,
    /// The worktree of the active agent session came or went.
    pub worktree: bool,
    /// The active agent session is a different one since the look before: the screen follows it.
    pub follow: bool,
    /// A path that the screen names came or went.
    pub absent: bool,
}
