//! What a pull brought into the stage lands in the notes: zendo writes each changed note itself,
//! in place under the lock of its writer (ADR 0029, WRITE-17, FAIL-2), so that no git writes a
//! note that a write of zendo changes. A note that changed here since the last commit is a
//! conflict: it keeps the text of this machine, and the sync stops (NOTESREP-3).
use super::{Duration, OsStr, Path, fed, run};
use crate::atomic;
use crate::atomic::Locked;
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::fs::Permissions;
use std::io::ErrorKind;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs as unix_fs;
use std::os::unix::fs::PermissionsExt;
use std::{fs as std_fs, io, iter, process};

const LIMIT: Duration = Duration::from_secs(30);

/// A changed path between two commits, as `git diff-tree --raw` gives it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Change {
    pub(super) old_mode: String,
    pub(super) new_mode: String,
    pub(super) old: String,
    pub(super) new: String,
    pub(super) path: OsString,
}

impl Change {
    /// A repository inside, or a backup `name~~` of zendo: the sync does not change it (WRITE-26).
    fn kept(&self) -> bool {
        self.old_mode == "160000"
            || self.new_mode == "160000"
            || atomic::is_backup(Path::new(&self.path))
    }
}

/// What became of a change in the notes.
#[derive(Debug, PartialEq)]
pub(super) enum Landed {
    /// The note holds the new text.
    Done,
    /// The note holds the old text: the land writes the new one.
    Ready,
    /// The land wrote the new text.
    Wrote,
    /// A write of zendo holds the note longer than the tries of its lock: the next interval tries
    /// again.
    Busy,
    /// The note changed here too: it keeps its text (NOTESREP-3).
    Conflict,
    Failed(String),
}

/// The changes of the commit `to` since the commit `from`, but the paths that the sync keeps.
pub(super) fn diff(repo: &Path, from: &str, to: &str) -> Result<Vec<Change>, String> {
    Ok(diff_all(repo, from, to)?
        .into_iter()
        .filter(|c| !c.kept())
        .collect())
}

/// Every change of the commit `to` since the commit `from`.
pub(super) fn diff_all(repo: &Path, from: &str, to: &str) -> Result<Vec<Change>, String> {
    run(
        repo,
        &["diff-tree", "-r", "-z", "--no-renames", "--raw", from, to],
        LIMIT,
    )
    .map(|raw| changes(&raw))
}

/// The notes of `repo` get `changes`, all or none (B4B-50). First each note is checked under the
/// lock of the writer; when one is held, changed here, or fails, no note is written. `mark` runs
/// with no note before the first write, and with each note after its write ended (B4B-100): the
/// mark of the pull names exactly the notes that hold the pulled text. A note of `written`, which
/// this pull wrote before it stopped, holds a change of this machine on top of the pulled text
/// when it changed since, also back to its old text (B4B-71, B4B-104). What became of each.
pub(super) fn land(
    repo: &Path,
    changes: &[Change],
    locks: &Path,
    written: &HashSet<OsString>,
    mark: &dyn Fn(Option<&OsString>) -> Result<(), String>,
) -> Result<Vec<Landed>, String> {
    if changes.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<&str> = changes
        .iter()
        .flat_map(|c| [c.old.as_str(), c.new.as_str()])
        .filter(|id| !absent(id))
        .collect();
    let blobs = blobs(repo, &ids)?;
    let check = |c: &Change| {
        put(repo, locks, c, &blobs, (false, written.contains(&c.path)))
            .unwrap_or_else(|e| Landed::Failed(format!("{}: {e}", Path::new(&c.path).display())))
    };
    let checked: Vec<Landed> = changes.iter().map(check).collect();
    let stop = checked
        .iter()
        .any(|l| !matches!(l, Landed::Done | Landed::Ready));
    if stop || !checked.contains(&Landed::Ready) {
        return Ok(checked);
    }
    mark(None)?;
    let write = |c: &Change| {
        let landed = put(repo, locks, c, &blobs, (true, written.contains(&c.path)))
            .unwrap_or_else(|e| Landed::Failed(format!("{}: {e}", Path::new(&c.path).display())));
        if landed == Landed::Wrote {
            mark(Some(&c.path))?;
        }
        Ok(landed)
    };
    changes.iter().map(write).collect()
}

/// The note of `change` with the contents of its blobs. A blob that git does not give is a
/// failure, never an empty note.
fn put(
    repo: &Path,
    locks: &Path,
    change: &Change,
    blobs: &HashMap<String, Vec<u8>>,
    write: (bool, bool),
) -> io::Result<Landed> {
    let side = |mode: &str, id: &str| match absent(id) {
        true => Ok(None),
        false => blobs
            .get(id)
            .map(|b| Some(Entry::of(mode, b)))
            .ok_or_else(|| io::Error::other(format!("git has no object {id}"))),
    };
    settle(
        repo,
        locks,
        change,
        (
            side(&change.old_mode, &change.old)?,
            side(&change.new_mode, &change.new)?,
        ),
        write,
    )
}

/// An id of zeros: no file on that side.
fn absent(id: &str) -> bool {
    id.bytes().all(|b| b == b'0')
}

/// The entries of `git diff-tree -r -z --raw`: `:mode mode id id status`, a zero byte, the path,
/// a zero byte.
pub(super) fn changes(raw: &[u8]) -> Vec<Change> {
    let mut parts = raw.split(|b| *b == 0);
    iter::from_fn(|| {
        let head = String::from_utf8_lossy(parts.next()?).into_owned();
        let path = OsStr::from_bytes(parts.next()?).to_owned();
        Some((head, path))
    })
    .filter_map(|(head, path)| {
        let mut f = head.strip_prefix(':')?.split(' ').map(str::to_string);
        Some(Change {
            old_mode: f.next()?,
            new_mode: f.next()?,
            old: f.next()?,
            new: f.next()?,
            path,
        })
    })
    .collect()
}

/// The content of each blob of `ids`, read with one `git cat-file --batch`.
fn blobs(repo: &Path, ids: &[&str]) -> Result<HashMap<String, Vec<u8>>, String> {
    let input: Vec<u8> = ids
        .iter()
        .flat_map(|id| format!("{id}\n").into_bytes())
        .collect();
    let out = fed(repo, &["cat-file", "--batch"], Some(input), LIMIT)?;
    Ok(batch(&out))
}

/// The objects of the output of `git cat-file --batch`: `id type size`, a newline, the content, a
/// newline; `id missing` for an object that git does not have.
pub(super) fn batch(out: &[u8]) -> HashMap<String, Vec<u8>> {
    let mut rest = out;
    iter::from_fn(|| {
        let end = rest.iter().position(|b| *b == b'\n')?;
        let head = String::from_utf8_lossy(&rest[..end]).into_owned();
        rest = &rest[end + 1..];
        let mut f = head.split(' ');
        let (id, size) = (
            f.next()?.to_string(),
            f.nth(1).and_then(|s| s.parse::<usize>().ok()),
        );
        let bytes = size.map(|n| rest.get(..n).unwrap_or(rest).to_vec());
        rest = rest.get(size.map_or(0, |n| n + 1)..).unwrap_or_default();
        Some((id, bytes))
    })
    .filter_map(|(id, bytes)| Some((id, bytes?)))
    .collect()
}

/// A note on the disk or in git: a file with its bytes, or a link with its target. A change of
/// the kind lands as the new kind (B4B-51).
#[derive(Debug, PartialEq)]
enum Entry {
    File(Vec<u8>),
    Link(Vec<u8>),
}

impl Entry {
    fn of(mode: &str, bytes: &[u8]) -> Self {
        if mode == "120000" {
            Entry::Link(bytes.to_vec())
        } else {
            Entry::File(bytes.to_vec())
        }
    }
}

/// The note `change.path` gets the new side when it holds the old one, under the lock of the
/// writer; with `write` false it is only checked. A note that changed here is a conflict. A note
/// that this pull wrote before (`wrote`)
/// keeps its text, whatever it is now, as a change of this machine.
fn settle(
    repo: &Path,
    locks: &Path,
    change: &Change,
    (old, new): (Option<Entry>, Option<Entry>),
    (write, wrote): (bool, bool),
) -> io::Result<Landed> {
    let path = repo.join(&change.path);
    // The folder before the lock: the lock file is named by the real path of the note.
    if let (true, Some(_), Some(folder)) = (write, &new, path.parent()) {
        std_fs::create_dir_all(folder)?;
    }
    let locked = match atomic::lock(locks, &path) {
        Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(Landed::Busy),
        locked => locked?,
    };
    let now = now(&path, &locked)?;
    if now == new || wrote {
        return Ok(Landed::Done);
    }
    if now != old {
        return Ok(Landed::Conflict);
    }
    if !write {
        return Ok(Landed::Ready);
    }
    match (now, new) {
        (_, None) => std_fs::remove_file(&path).map(|()| drop_empty(repo, &path)),
        (Some(Entry::Link(_)), Some(Entry::File(bytes))) => {
            atomic::replace(&path, &bytes).and_then(|()| mode(&path, &change.new_mode))
        }
        (now, Some(Entry::File(bytes))) => {
            let old = match now {
                Some(Entry::File(old)) => Some(old),
                _ => None,
            };
            locked
                .write(old.as_deref(), &bytes)
                .and_then(|()| mode(&path, &change.new_mode))
        }
        (_, Some(Entry::Link(target))) => link_over(&path, &target),
    }
    .map(|()| Landed::Wrote)
}

/// The note becomes a link to `target`: a new link beside it takes its name, so that a failure
/// leaves the note as it was.
fn link_over(path: &Path, target: &[u8]) -> io::Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let beside = path.with_file_name(format!(".{name}.zendo-{}.link", process::id()));
    let _ = std_fs::remove_file(&beside);
    unix_fs::symlink(OsStr::from_bytes(target), &beside)?;
    std_fs::rename(&beside, path).inspect_err(|_| drop(std_fs::remove_file(&beside)))
}

/// The note can run when git says so (`100755`), and not when git does not.
fn mode(path: &Path, git_mode: &str) -> io::Result<()> {
    let mode = std_fs::metadata(path)?.permissions().mode();
    let want = if git_mode == "100755" {
        mode | ((mode & 0o444) >> 2)
    } else {
        mode & !0o111
    };
    if want == mode {
        Ok(())
    } else {
        std_fs::set_permissions(path, Permissions::from_mode(want))
    }
}

/// The folders of a deleted note that are empty now go, as git does, up to the notes repo.
fn drop_empty(repo: &Path, path: &Path) {
    let _ = path
        .ancestors()
        .skip(1)
        .take_while(|folder| *folder != repo && folder.starts_with(repo))
        .try_for_each(std_fs::remove_dir);
}

/// The note `path` as it is, under its lock `locked`: a link with its target, or a file with its
/// bytes, or none. A backup that waits is a failure that names it: the user chooses a version
/// first (WRITE-23).
fn now(path: &Path, locked: &Locked) -> io::Result<Option<Entry>> {
    match std_fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => Ok(Some(Entry::Link(
            std_fs::read_link(path)?.into_os_string().into_vec(),
        ))),
        _ => Ok(locked.read()?.map(Entry::File)),
    }
}

/// The note `path` of `repo` as it is, read under the lock of the writer: its git mode and its
/// bytes (the target of a link); none when it is not there.
pub(super) fn here(
    repo: &Path,
    locks: &Path,
    path: &OsString,
) -> io::Result<Option<(&'static str, Vec<u8>)>> {
    let path = repo.join(path);
    let locked = atomic::lock(locks, &path)?;
    Ok(now(&path, &locked)?.map(|entry| match entry {
        Entry::Link(target) => ("120000", target),
        Entry::File(bytes) => ("100644", bytes),
    }))
}

/// For each change, whether its note holds the new side now, read under the lock of the writer: a
/// note that changed on both sides and holds the text of the remote is no conflict (B4B-102).
pub(super) fn holding(repo: &Path, changes: &[&Change], locks: &Path) -> Result<Vec<bool>, String> {
    if changes.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<&str> = changes
        .iter()
        .flat_map(|c| [c.old.as_str(), c.new.as_str()])
        .filter(|id| !absent(id))
        .collect();
    let blobs = blobs(repo, &ids)?;
    Ok(changes
        .iter()
        .map(|c| put(repo, locks, c, &blobs, (false, false)).is_ok_and(|l| l == Landed::Done))
        .collect())
}

#[cfg(test)]
#[path = "land_tests.rs"]
mod tests;
