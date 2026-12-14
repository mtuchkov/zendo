//! The worktree changed view shows what git tells: the files that differ from the base, or the
//! error of git (ADR 0009). The scan itself runs away from the UI loop (see `scan.rs`).
use super::worktree::{Change, ChangeKind};
use super::{Path, PathBuf, Scan, Tree, Want};
use std::collections::BTreeMap;

/// The moves that zendo keeps, the last ones: enough for the moves of a session.
const OWN_MOVES: usize = 200;

/// The state of git for the worktree changed view.
#[derive(Default)]
pub(super) struct Changes {
    /// The worktree whose changes or error the view shows.
    pub(super) shown: Option<PathBuf>,
    /// The error of git for that worktree.
    error: Option<String>,
    /// The base that git counted the changes of each checkout from last (FILES-96, FILES-97).
    pub(super) known: BTreeMap<PathBuf, String>,
    /// The base that the user chose for each checkout, from the repo root: `.worktrees/<id>`, or
    /// the empty path for the main checkout (FILES-93).
    pub(super) bases: BTreeMap<PathBuf, String>,
    /// The kind of the change of each file of the view, from the repo root (FILES-83).
    kinds: BTreeMap<PathBuf, ChangeKind>,
    /// The moves that zendo made, from the repo root: they pair a deleted and a new file that git
    /// does not pair (FILES-87).
    own: Vec<(PathBuf, PathBuf)>,
    /// The new places of the moves of zendo since the last answer of git: a scan that started
    /// before a move does not list it yet.
    fresh: Vec<PathBuf>,
}

impl Tree {
    /// Forget git: the view is another one now, or the session has no worktree.
    pub(super) fn drop_changes(&mut self) {
        self.git = Changes {
            own: std::mem::take(&mut self.git.own),
            bases: std::mem::take(&mut self.git.bases),
            known: std::mem::take(&mut self.git.known),
            ..Changes::default()
        };
    }

    /// zendo moved `old` to `new`, both from the repo root (FILES-87).
    /// A move of a file that zendo moved before goes on from its first place; a move back to that
    /// place is no move.
    pub fn moved_here(&mut self, old: PathBuf, new: PathBuf) {
        let first = match self.git.own.iter().position(|(_, to)| *to == old) {
            Some(i) => self.git.own.remove(i).0,
            None => old,
        };
        if first != new {
            self.git.fresh.push(new.clone());
            self.git.own.push((first, new));
        }
        let extra = self.git.own.len().saturating_sub(OWN_MOVES);
        self.git.own.drain(..extra);
    }

    /// The moves that zendo made, from the repo root, for the state (FILES-87).
    pub fn own_moves(&self) -> &[(PathBuf, PathBuf)] {
        &self.git.own
    }

    /// The moves that zendo made before, from the state.
    pub fn set_own_moves(&mut self, moves: Vec<(PathBuf, PathBuf)>) {
        self.git.own = moves;
    }

    /// The kind of the change of the file `rel` in the worktree changed view (FILES-83).
    pub fn change(&self, rel: &Path) -> Option<&ChangeKind> {
        self.git.kinds.get(rel)
    }

    /// The kind of the change of each file of the worktree changed view (FILES-83).
    pub fn changes(&self) -> &BTreeMap<PathBuf, ChangeKind> {
        &self.git.kinds
    }

    /// The answer of git for the worktree `wt`: its changed and deleted files, or its error.
    pub(super) fn take_changes(&mut self, wt: PathBuf, answer: Result<Vec<Change>, String>) {
        self.listing.files_mut().clear();
        self.deleted.clear();
        self.git.error = answer.as_ref().err().cloned();
        let answered = answer.is_ok();
        let at = |p: &Path| wt.join(p);
        let kinds: BTreeMap<PathBuf, ChangeKind> = answer
            .unwrap_or_default()
            .into_iter()
            .map(|Change { rel, kind }| {
                let kind = match kind {
                    ChangeKind::MovedTo(p) => ChangeKind::MovedTo(at(&p)),
                    ChangeKind::MovedFrom(p) => ChangeKind::MovedFrom(at(&p)),
                    kind => kind,
                };
                (at(&rel), kind)
            })
            .collect();
        if answered {
            // The moves since the last answer for this folder are fresh no more; the others stay.
            let (seen, other): (Vec<PathBuf>, Vec<PathBuf>) = std::mem::take(&mut self.git.fresh)
                .into_iter()
                .partition(|p| within(p, &wt));
            self.git.fresh = other;
            prune(&mut self.git.own, &seen, &wt, &kinds);
        }
        self.git.kinds = pair_own(kinds, &self.git.own);
        for (rel, kind) in &self.git.kinds {
            if matches!(kind, ChangeKind::Deleted | ChangeKind::MovedTo(_)) {
                self.deleted.insert(rel.clone());
            }
            self.listing.files_mut().push(rel.clone());
        }
        self.git.shown = Some(wt);
    }

    /// While a scan runs, its answer selects `rel` too: the rows of now may not hold it yet.
    pub(super) fn reveal_later(&mut self, rel: &Path) {
        if self.pending.is_some() {
            self.reveal = Some(rel.to_path_buf());
        }
    }

    /// Git reads the changes of the worktree now.
    pub fn scanning(&self) -> bool {
        matches!(
            &self.pending,
            Some(Scan {
                want: Want::Changes { .. },
                ..
            })
        )
    }

    /// The error of git in the worktree changed view.
    pub fn error(&self) -> Option<&str> {
        self.git.error.as_deref()
    }
}

/// The path `p` is in the folder `wt` of an answer of git: the main checkout (`wt` empty) does not
/// hold the worktrees, which its git does not list.
fn within(p: &Path, wt: &Path) -> bool {
    p.starts_with(wt) && !(wt.as_os_str().is_empty() && p.starts_with(".worktrees"))
}

/// A move of zendo in the worktree `wt` whose places git no longer lists is over (FILES-87). A move
/// since the last answer stays for one more, and the main checkout (`wt` empty) leaves the moves of
/// the worktrees, which its git does not list.
fn prune(
    own: &mut Vec<(PathBuf, PathBuf)>,
    fresh: &[PathBuf],
    wt: &Path,
    kinds: &BTreeMap<PathBuf, ChangeKind>,
) {
    let elsewhere = |p: &PathBuf| !within(p, wt);
    let listed = |old: &PathBuf, new: &PathBuf| kinds.contains_key(old) || kinds.contains_key(new);
    own.retain(|(old, new)| {
        elsewhere(old) || elsewhere(new) || fresh.contains(new) || listed(old, new)
    });
}

/// A deleted file and a new file that zendo moved one into the other are a move (FILES-87).
fn pair_own(
    mut kinds: BTreeMap<PathBuf, ChangeKind>,
    own: &[(PathBuf, PathBuf)],
) -> BTreeMap<PathBuf, ChangeKind> {
    for (old, new) in own {
        if kinds.get(old) == Some(&ChangeKind::Deleted)
            && kinds.get(new) == Some(&ChangeKind::Added)
        {
            kinds.insert(old.clone(), ChangeKind::MovedTo(new.clone()));
            kinds.insert(new.clone(), ChangeKind::MovedFrom(old.clone()));
        }
    }
    kinds
}
