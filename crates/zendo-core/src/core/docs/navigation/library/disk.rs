//! The files and the disk: `project-structure.toml`, and the changes that come from outside
//! zendo.
use super::{Library, Out};
use crate::core::shared::Changed;
use crate::core::shared::disk::{Look, Seen, Stamp, StructureNow};
use crate::core::shared::structure::Structure;
use crate::text::worktree;
use std::collections::BTreeMap;
#[cfg(test)]
use std::collections::BTreeSet;
use std::mem;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

impl Library {
    /// The words of a structure file that does not parse, with its fix (FAIL-4, FAIL-6).
    fn does_not_parse() -> String {
        format!("{} does not parse · zendo doctor --fix", Structure::FILE)
    }

    /// The warning of a structure file that does not parse: it holds until the file parses again
    /// (FAIL-4).
    pub fn structure_warning(&self) -> Option<String> {
        self.structure_error
            .as_ref()
            .map(|_| Self::does_not_parse())
    }

    /// `project-structure.toml` as the runtime read it; the reason stays when it does not parse.
    pub(super) fn structure_loaded(&mut self, now: StructureNow) -> Option<Out> {
        let mut said = None;
        match now.structure {
            Some(Ok(s)) => {
                self.structure = Some(s);
                self.structure_error = None;
                if now.issues > 0 {
                    said = super::out::flash(format!(
                        "{}: {} thing(s) zendo does not understand · zendo doctor --fix",
                        Structure::FILE,
                        now.issues
                    ));
                }
            }
            Some(Err(e)) => {
                self.structure_error = Some(e.lines().next().unwrap_or("").to_string());
                said = super::out::flash(Self::does_not_parse());
            }
            None => {
                self.structure = None;
                self.structure_error = None;
            }
        }
        self.structure_seen = now.seen;
        said
    }

    /// The look `number` is not older than the one that the library took last: an older one tells
    /// nothing, neither the facts nor the backups (TICKET-1).
    pub(super) fn takes(&self, number: u64) -> bool {
        number >= self.looked
    }

    /// What a look at the disk found: the facts that the screen shows from it, and what changed
    /// since the last look. Changes made outside zendo come this way: Claude Code, git pull,
    /// another editor. The notes do not count as changed at the first look.
    pub(super) fn seen(&mut self, seen: Seen, session: usize) -> Changed {
        if !self.takes(seen.number) {
            return Changed::default();
        }
        self.looked = seen.number;
        let follow = self.follow.is_some_and(|wanted| seen.number >= wanted);
        self.follow = self.follow.filter(|_| !follow);
        let worktree = self.worktrees.contains(&session) != seen.worktrees.contains(&session);
        let absent = self.absent != seen.absent;
        let git = mem::replace(&mut self.git, seen.git) != seen.git;
        self.repo = seen.repo;
        self.worktrees = seen.worktrees;
        self.absent = seen.absent;
        self.instructions = (seen.instructions, seen.old_prompt);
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
        self.worktrees.contains(&n).then(|| worktree::rel(n))
    }

    /// The place in the repository of the open document when it is a file of a worktree, from the
    /// root of the repository: its path in the worktree; none for a file of the repository.
    pub fn open_in_repo(&self) -> Option<PathBuf> {
        let rel = self.store.rel(self.current.as_ref()?);
        worktree::split(&rel.to_string_lossy()).map(|(_, inner)| PathBuf::from(inner))
    }

    /// The branch of the checkout that holds `path`, as the last look found it (FILES-65).
    pub fn branch_at(&self, path: &Path) -> Option<String> {
        self.branches.get(path).cloned().flatten()
    }

    /// The paths of `wanted` whose branch no look told yet and no earlier call of this method
    /// asked about; the model counts them as asked.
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

    /// The paths that the screen names and that the last look did not find: the unit tests read
    /// them.
    #[cfg(test)]
    pub fn absent(&self) -> &BTreeSet<PathBuf> {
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

    /// The number of the last look that the library asked for.
    pub fn last_look(&self) -> u64 {
        self.looks
    }

    /// When zendo looks next whether the recap of the worktree is out of date; none: now
    /// (FILES-29).
    pub fn recap_next(&self) -> Option<Instant> {
        let check = self.worktree.recap_check;
        check.map(|at| at + super::RECAP_EVERY)
    }

    /// The number of a new look that the model asks for now.
    pub(super) fn next_look(&mut self) -> u64 {
        self.looks += 1;
        self.looks
    }

    /// The look `look` at the disk goes with the notes folder, the open document and the number of
    /// the next look.
    pub(super) fn look(&mut self, look: Look) -> Out {
        let number = self.next_look();
        let (notes, open) = (self.store.dir.clone(), self.current.clone());
        let look = Look {
            notes,
            open,
            number,
            ..look
        };
        Out::Do(super::Cmd::LookAtDisk(look))
    }

    /// The looks ask about `paths` from now on. True when a path is new: a look has to go now.
    pub(super) fn watch(&mut self, paths: &[PathBuf]) -> bool {
        let new = paths.iter().any(|path| !self.asked.contains(path));
        if new {
            self.asked = paths.iter().cloned().collect();
        }
        new
    }

    /// The start instructions of each agent session of a thread: the file of the repository as the
    /// last look found it; none with no file, a file that does not read, or only blanks in it, as
    /// zendo has no words of its own for them (CLAUDE-9).
    pub fn instructions(&self) -> Option<&str> {
        let text = self
            .instructions
            .0
            .as_ref()
            .and_then(|read| read.as_deref().ok());
        text.filter(|t| !t.trim().is_empty())
    }

    /// Why the file of the start instructions that is there does not read (FAIL-1).
    pub fn instructions_error(&self) -> Option<&str> {
        let read = self.instructions.0.as_ref()?;
        read.as_ref().err().map(String::as_str)
    }

    /// Only the file of the old name of the start instructions is there: zendo does not read it
    /// (CLAUDE-85).
    pub fn only_old_prompt(&self) -> bool {
        self.instructions.0.is_none() && self.instructions.1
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
}

/// What the looks of the disk told of the notes and of the open document, and the files whose read
/// a second zendo held at the last load (S71-23).
#[derive(Debug, Default)]
pub(in crate::core) struct Watch {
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
        backups: &BTreeMap<PathBuf, Stamp>,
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
        mem::take(&mut self.again)
    }

    /// The files whose read was busy at the load that the core took last.
    pub(super) fn busy(&mut self, busy: Vec<PathBuf>) {
        self.busy = busy;
    }
}
