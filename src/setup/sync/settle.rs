//! The notes get what a pull brought (`land`), from the commit that they hold (`base`) to `HEAD`.
//! A note that a write holds, that changed here too, or whose write failed waits in
//! `.git/zendo/waiting` with the text that it had, and the next interval tries it again: the
//! commits leave it out until it lands, and a note that changed here too stops the sync
//! (NOTESREP-3).
use super::land::{Change, Landed, diff, land, tree};
use super::*;
use std::os::unix::ffi::OsStrExt;

const LIMIT: Duration = Duration::from_secs(10);

impl Stage {
    /// The notes get what the commits since `base` changed and the notes that wait, and `base`
    /// becomes `HEAD`. The first time, the notes hold `HEAD` (or nothing, before the first
    /// commit). A note that changed here too is a conflict; a failure is the first failure.
    pub(super) fn settle(&self, locks: &Path) -> Result<(), State> {
        let failed = State::Failed;
        let head = head(&self.repo);
        let Some(base) = self.base() else {
            let id = head.map_or_else(|| empty_tree(&self.repo), Ok).map_err(failed)?;
            return self.mark(&id).map_err(failed);
        };
        let Some(head) = head else { return Ok(()) };
        let waiting = self.waiting();
        if head == base && waiting.is_empty() {
            return Ok(());
        }
        let changes = self.changes(&base, &head, waiting).map_err(failed)?;
        let landed = land(&self.repo, &changes, locks).map_err(failed)?;
        let left: Vec<(&Change, &Landed)> = changes.iter().zip(&landed).filter(|(_, l)| **l != Landed::Done).collect();
        self.keep(left.iter().map(|(c, _)| *c)).map_err(failed)?;
        self.mark(&head).map_err(failed)?;
        verdict(&left)
    }

    /// The changes since `base`, and each note that waits with the text that it had and the text
    /// of `HEAD`.
    fn changes(&self, base: &str, head: &str, waiting: Vec<Change>) -> Result<Vec<Change>, String> {
        // A base that git does not have any more (a gc after a reset) brings nothing.
        let known = base != head && git(&self.repo, &["cat-file", "-e", base], LIMIT).is_ok();
        let mut changes = if known { diff(&self.repo, base, head)? } else { Vec::new() };
        if waiting.is_empty() {
            return Ok(changes);
        }
        let files = tree(&self.repo, head)?;
        for wait in waiting {
            let (new_mode, new) = files.get(&wait.path).cloned().unwrap_or_else(|| ("000000".into(), "0".into()));
            match changes.iter_mut().find(|c| c.path == wait.path) {
                Some(change) => (change.old_mode, change.old) = (wait.old_mode, wait.old),
                None => changes.push(Change { new_mode, new, ..wait }),
            }
        }
        Ok(changes)
    }

    /// The notes that wait for what a pull brought, with the text that they had.
    pub(super) fn waiting(&self) -> Vec<Change> {
        let raw = std::fs::read(self.home.join("waiting")).unwrap_or_default();
        let mut parts = raw.split(|b| *b == 0);
        std::iter::from_fn(|| Some((parts.next()?, parts.next()?)))
            .filter_map(|(head, path)| {
                let (old_mode, old) = std::str::from_utf8(head).ok()?.split_once(' ')?;
                let path = OsStr::from_bytes(path).to_owned();
                Some(Change { old_mode: old_mode.into(), old: old.into(), new_mode: String::new(), new: String::new(), path })
            })
            .collect()
    }

    /// `left` waits: `mode id`, a zero byte, the path, a zero byte, for each note.
    fn keep<'a>(&self, left: impl Iterator<Item = &'a Change>) -> Result<(), String> {
        let bytes: Vec<u8> = left.flat_map(|c| [format!("{} {}", c.old_mode, c.old).as_bytes(), b"\0", c.path.as_bytes(), b"\0"].concat()).collect();
        let file = self.home.join("waiting");
        let done = if bytes.is_empty() { std::fs::remove_file(&file).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) }) } else { crate::atomic::write(&file, bytes) };
        done.map_err(|e| format!("{}: {e}", file.display()))
    }
}

/// A note that changed here too stops the sync with its name (NOTESREP-3); else the first failure;
/// a note that a write holds waits with no failure.
fn verdict(left: &[(&Change, &Landed)]) -> Result<(), State> {
    let both: Vec<String> = left.iter().filter(|(_, l)| **l == Landed::Conflict).map(|(c, _)| Path::new(&c.path).display().to_string()).collect();
    if !both.is_empty() {
        return Err(State::Conflict(format!("{} changed here and on another machine: commit the text that stays in the notes repo", both.join(", "))));
    }
    left.iter().find_map(|(_, l)| match l {
        Landed::Failed(e) => Some(Err(State::Failed(e.clone()))),
        _ => None,
    })
    .unwrap_or(Ok(()))
}

#[cfg(test)]
#[path = "settle_tests.rs"]
mod tests;
