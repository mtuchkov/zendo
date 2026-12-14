//! The files and the disk: `project-structure.toml`, and the changes that come from outside
//! zendo.
use super::{Effect, Files};
use crate::docs::disk::{Seen, StructureNow};
use crate::docs::structure;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

impl Files {
    /// `project-structure.toml` as the runtime read it; the reason stays when it does not parse.
    pub(super) fn structure_loaded(&mut self, now: StructureNow) -> Option<Effect> {
        let mut said = None;
        match now.structure {
            Some(Ok(s)) => {
                self.structure = Some(s);
                self.structure_error = None;
                if now.issues > 0 {
                    said = Effect::flash(format!(
                        "{}: {} thing(s) zendo does not understand · zendo doctor --fix",
                        structure::FILE,
                        now.issues
                    ));
                }
            }
            Some(Err(e)) => {
                self.structure_error = Some(e.lines().next().unwrap_or("").to_string());
                said = Effect::flash(format!(
                    "{} does not parse · zendo doctor --fix",
                    structure::FILE
                ));
            }
            None => {
                self.structure = None;
                self.structure_error = None;
            }
        }
        self.structure_seen = now.seen;
        said
    }

    /// What a look at the disk found: the facts that the screen shows from it, and what changed
    /// since the last look. Changes made outside zendo come this way: Claude Code, git pull,
    /// another editor. The notes do not count as changed at the first look.
    pub(super) fn seen(&mut self, seen: Seen, session: usize) -> Changed {
        // An answer that is older than one that the model has tells nothing (TICKET-1).
        if seen.number < self.looked {
            return Changed::default();
        }
        self.looked = seen.number;
        let follow = self.follow.is_some_and(|wanted| seen.number >= wanted);
        self.follow = self.follow.filter(|_| !follow);
        let worktree = self.worktrees.contains(&session) != seen.worktrees.contains(&session);
        let absent = self.absent != seen.absent;
        let git = std::mem::replace(&mut self.git, seen.git) != seen.git;
        self.repo = seen.repo;
        self.worktrees = seen.worktrees;
        self.absent = seen.absent;
        self.first_words = seen.prompt;
        self.rule_stamps = seen.stamps;
        self.branches.extend(seen.branches);
        let here = seen
            .open
            .filter(|(path, _)| self.current.as_ref() == Some(path));
        self.missing = here
            .as_ref()
            .filter(|(_, there)| !there)
            .map(|(path, _)| path.clone());
        // The open document came into being in the checkout of the session (FILES-44).
        let came = here.is_some_and(|(_, there)| there)
            && self.peek.on().is_none()
            && self.note().is_none();
        let structure = seen.structure != self.structure_seen;
        self.structure_seen = seen.structure;
        let notes = self.disk.seen(seen.notes, &seen.backups);
        Changed {
            structure,
            notes,
            worktree,
            follow,
            absent,
            git,
            came,
        }
    }

    /// The worktree of agent session `n`, from the repo root, when the last look found it
    /// (SESSIONS-23).
    pub fn worktree_of(&self, n: usize) -> Option<PathBuf> {
        self.worktrees
            .contains(&n)
            .then(|| crate::docs::tree::worktree::rel(n))
    }

    /// The place in the repository of the open document when it is a file of a worktree, from the
    /// root of the repository: its path in the worktree; none for a file of the repository.
    pub fn open_in_repo(&self) -> Option<PathBuf> {
        let rel = self.store.rel(self.current.as_ref()?);
        crate::docs::tree::worktree::split(&rel.to_string_lossy())
            .map(|(_, inner)| PathBuf::from(inner))
    }

    /// The branch of the checkout that holds `path`, as the last look found it (FILES-65).
    pub fn branch_at(&self, path: &Path) -> Option<String> {
        self.branches.get(path).cloned().flatten()
    }

    /// The paths of `wanted` whose branch no look has told yet; the model counts them as asked.
    pub(super) fn unknown_branches(&mut self, wanted: Vec<PathBuf>) -> Vec<PathBuf> {
        let unknown: Vec<PathBuf> = wanted
            .into_iter()
            .filter(|path| !self.branches.contains_key(path))
            .collect();
        self.branches
            .extend(unknown.iter().map(|path| (path.clone(), None)));
        unknown
    }

    /// The file or folder `path` is there, as the last look found it. A path that no look told
    /// about counts as there: the next look tells.
    pub fn is_there(&self, path: &Path) -> bool {
        !self.absent.contains(path)
    }

    /// When the head of git moved last, as the last look found it.
    pub fn head_moved(&self) -> Option<SystemTime> {
        self.git
    }

    /// The stamps of the files of the rules of git, as the last look found them (TABS-22).
    pub fn rule_stamps(&self) -> &[(PathBuf, Option<(SystemTime, u64)>)] {
        &self.rule_stamps
    }

    /// The paths that the screen names and that the last look did not find.
    pub fn absent(&self) -> &std::collections::BTreeSet<PathBuf> {
        &self.absent
    }

    /// The screen has not followed the active agent session yet: it waits for the answer of a
    /// look (FILES-38, TABS-3).
    pub fn follows(&self) -> bool {
        self.follow.is_some()
    }

    /// The active agent session is a different one: the answer of the next look makes the screen
    /// follow it, with the checkouts and the files as they are now (FILES-38, FILES-51).
    pub(super) fn follow_at_look(&mut self) {
        self.follow = Some(self.looks + 1);
    }

    /// The number of a new look that the model asks for now.
    pub(super) fn next_look(&mut self) -> u64 {
        self.looks += 1;
        self.looks
    }

    /// The number of the last look that the model asked for: the source of the disk looks with
    /// it.
    pub(crate) fn last_look(&self) -> u64 {
        self.looks
    }

    /// The looks ask about `paths` from now on. True when a path is new: a look has to go now.
    pub(super) fn watch(&mut self, paths: &[PathBuf]) -> bool {
        let new = paths.iter().any(|path| !self.asked.contains(path));
        if new {
            self.asked = paths.iter().cloned().collect();
        }
        new
    }

    /// The text that starts each new thread: the prompt file of the repository as the last look
    /// found it, else the prompt of zendo.
    pub fn prompt_text(&self) -> &str {
        self.first_words
            .as_deref()
            .unwrap_or(crate::setup::state::DEFAULT_PROMPT)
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

/// What the looks of the disk told of the notes and of the open document, and the files whose read
/// a second zendo held at the last load (S71-23).
#[derive(Debug, Default)]
pub(crate) struct Watch {
    /// The number of the notes, and the newest change of a note or of the open document.
    notes: (usize, Option<SystemTime>),
    busy: Vec<PathBuf>,
    /// A look saw a change while a load waited: one more load after it (S75-1).
    again: bool,
}

impl Watch {
    /// The notes changed since the look before; the first look only takes their state. A backup
    /// that comes or goes is no change (WRITE-24); a file whose read was busy and that has no
    /// backup now is: the write of a second zendo ended, and the load missed it (S71-27).
    fn seen(
        &mut self,
        notes: (usize, Option<SystemTime>),
        backups: &BTreeMap<PathBuf, crate::docs::disk::Stamp>,
    ) -> bool {
        let first = self.notes.1.is_none() && self.notes.0 == 0;
        let ended = self.busy.iter().any(|file| !backups.contains_key(file));
        let changed = !first && (notes != self.notes || ended);
        self.notes = notes;
        changed
    }

    /// One more load after the one that waits.
    pub(super) fn again(&mut self) {
        self.again = true;
    }

    /// The load that waited has its answer: one more goes, if a look asked for it.
    pub(super) fn take_again(&mut self) -> bool {
        std::mem::take(&mut self.again)
    }

    /// The files whose read was busy at the load that the core took last.
    pub(super) fn busy(&mut self, busy: Vec<PathBuf>) {
        self.busy = busy;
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
    /// The head of git moved: a commit, a checkout.
    pub git: bool,
    /// The open document came into being in the checkout of the session: the library reads the
    /// documents again (FILES-44).
    pub came: bool,
}
