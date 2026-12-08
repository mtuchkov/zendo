//! What a pull brought into the stage lands in the notes: zendo writes each changed note itself,
//! in place under the lock of its writer (ADR 0029, WRITE-17, FAIL-2), so that no git writes a
//! note that a write of zendo changes. A note that changed here since the last commit is a
//! conflict: it keeps the text of this machine, and the sync stops (NOTESREP-3).
use super::*;
use std::collections::HashMap;
use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::PermissionsExt;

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
    fn link(&self) -> bool {
        self.old_mode == "120000" || self.new_mode == "120000"
    }

    /// A repository inside, or a backup `name~~` of zendo: the sync does not change it (WRITE-26).
    fn kept(&self) -> bool {
        self.old_mode == "160000" || self.new_mode == "160000" || crate::atomic::is_backup(Path::new(&self.path))
    }
}

/// What became of a change in the notes.
#[derive(Debug, PartialEq)]
pub(super) enum Landed {
    /// The note holds the new text.
    Done,
    /// A write of zendo holds the note longer than the tries of its lock, or its backup waits:
    /// the next interval tries again.
    Busy,
    /// The note changed here too: it keeps its text (NOTESREP-3).
    Conflict,
    Failed(String),
}

/// The changes of the commit `to` since the commit `from`, but the paths that the sync keeps.
pub(super) fn diff(repo: &Path, from: &str, to: &str) -> Result<Vec<Change>, String> {
    let raw = run(repo, &["diff-tree", "-r", "-z", "--no-renames", "--raw", from, to], LIMIT)?;
    Ok(changes(&raw).into_iter().filter(|c| !c.kept()).collect())
}

/// The mode and the id of each file of the commit `id`, by its path.
pub(super) fn tree(repo: &Path, id: &str) -> Result<HashMap<OsString, (String, String)>, String> {
    let raw = run(repo, &["ls-tree", "-r", "-z", "--full-tree", id], LIMIT)?;
    // Each entry is `mode type id`, a tab, the path, a zero byte.
    let entry = |e: &[u8]| {
        let tab = e.iter().position(|b| *b == b'\t')?;
        let head = String::from_utf8_lossy(&e[..tab]).into_owned();
        let mut f = head.split(' ').map(str::to_string);
        let (mode, id) = (f.next()?, f.nth(1)?);
        Some((OsStr::from_bytes(&e[tab + 1..]).to_owned(), (mode, id)))
    };
    Ok(raw.split(|b| *b == 0).filter_map(entry).collect())
}

/// The notes of `repo` get `changes`, each under the lock of the writer: what became of each.
pub(super) fn land(repo: &Path, changes: &[Change], locks: &Path) -> Result<Vec<Landed>, String> {
    let ids: Vec<&str> = changes.iter().flat_map(|c| [c.old.as_str(), c.new.as_str()]).filter(|id| !absent(id)).collect();
    if changes.is_empty() {
        return Ok(Vec::new());
    }
    let blobs = blobs(repo, &ids)?;
    Ok(changes.iter().map(|c| put(repo, locks, c, &blobs).unwrap_or_else(|e| Landed::Failed(format!("{}: {e}", Path::new(&c.path).display())))).collect())
}

/// The note of `change` with the contents of its blobs. A blob that git does not give is a
/// failure, never an empty note.
fn put(repo: &Path, locks: &Path, change: &Change, blobs: &HashMap<String, Vec<u8>>) -> std::io::Result<Landed> {
    let content = |id: &str| match absent(id) {
        true => Ok(None),
        false => blobs.get(id).map(|b| Some(b.as_slice())).ok_or_else(|| std::io::Error::other(format!("git has no object {id}"))),
    };
    settle(repo, locks, change, content(&change.old)?, content(&change.new)?)
}

/// An id of zeros: no file on that side.
fn absent(id: &str) -> bool {
    id.bytes().all(|b| b == b'0')
}

/// The entries of `git diff-tree -r -z --raw`: `:mode mode id id status`, a zero byte, the path,
/// a zero byte.
pub(super) fn changes(raw: &[u8]) -> Vec<Change> {
    let mut parts = raw.split(|b| *b == 0);
    std::iter::from_fn(|| {
        let head = String::from_utf8_lossy(parts.next()?).into_owned();
        let path = OsStr::from_bytes(parts.next()?).to_owned();
        Some((head, path))
    })
    .filter_map(|(head, path)| {
        let mut f = head.strip_prefix(':')?.split(' ').map(str::to_string);
        Some(Change { old_mode: f.next()?, new_mode: f.next()?, old: f.next()?, new: f.next()?, path })
    })
    .collect()
}

/// The content of each blob of `ids`, read with one `git cat-file --batch`.
fn blobs(repo: &Path, ids: &[&str]) -> Result<HashMap<String, Vec<u8>>, String> {
    let input: Vec<u8> = ids.iter().flat_map(|id| format!("{id}\n").into_bytes()).collect();
    let out = fed(repo, &["cat-file", "--batch"], Some(input), LIMIT)?;
    Ok(batch(&out))
}

/// The objects of the output of `git cat-file --batch`: `id type size`, a newline, the content, a
/// newline; `id missing` for an object that git does not have.
pub(super) fn batch(out: &[u8]) -> HashMap<String, Vec<u8>> {
    let mut rest = out;
    std::iter::from_fn(|| {
        let end = rest.iter().position(|b| *b == b'\n')?;
        let head = String::from_utf8_lossy(&rest[..end]).into_owned();
        rest = &rest[end + 1..];
        let mut f = head.split(' ');
        let (id, size) = (f.next()?.to_string(), f.nth(1).and_then(|s| s.parse::<usize>().ok()));
        let bytes = size.map(|n| rest.get(..n).unwrap_or(rest).to_vec());
        rest = rest.get(size.map_or(0, |n| n + 1)..).unwrap_or_default();
        Some((id, bytes))
    })
    .filter_map(|(id, bytes)| Some((id, bytes?)))
    .collect()
}

/// The note `change.path` gets `new` when it holds `old`, under the lock of the writer.
fn settle(repo: &Path, locks: &Path, change: &Change, old: Option<&[u8]>, new: Option<&[u8]>) -> std::io::Result<Landed> {
    let path = repo.join(&change.path);
    if change.link() || std::fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink()) {
        return settle_link(&path, old, new);
    }
    // The folder before the lock: the lock file is named by the real path of the note.
    if let (Some(_), Some(folder)) = (new, path.parent()) {
        std::fs::create_dir_all(folder)?;
    }
    let locked = match crate::atomic::lock(locks, &path) {
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return Ok(Landed::Busy),
        locked => locked?,
    };
    let now = match locked.read() {
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => return Ok(Landed::Busy),
        now => now?,
    };
    if let Some(landed) = compare(now.as_deref(), old, new) {
        return Ok(landed);
    }
    match new {
        Some(bytes) => locked.write(now.as_deref(), bytes).and_then(|()| mode(&path, &change.new_mode)),
        None => std::fs::remove_file(&path).map(|()| drop_empty(repo, &path)),
    }
    .map(|()| Landed::Done)
}

/// A note that holds the new text is done, and a note that holds neither text changed here; a
/// note with the old text gets the new one (none).
fn compare(now: Option<&[u8]>, old: Option<&[u8]>, new: Option<&[u8]>) -> Option<Landed> {
    if now == new {
        Some(Landed::Done)
    } else if now != old {
        Some(Landed::Conflict)
    } else {
        None
    }
}

/// A link of the notes repo: the same rule, with the target of the link as its content.
fn settle_link(path: &Path, old: Option<&[u8]>, new: Option<&[u8]>) -> std::io::Result<Landed> {
    let now = std::fs::read_link(path).ok().map(|t| t.into_os_string().into_vec());
    if let Some(landed) = compare(now.as_deref(), old, new) {
        return Ok(landed);
    }
    if now.is_some() {
        std::fs::remove_file(path)?;
    }
    new.map_or(Ok(()), |target| std::os::unix::fs::symlink(OsStr::from_bytes(target), path)).map(|()| Landed::Done)
}

/// The note can run when git says so (`100755`), and not when git does not.
fn mode(path: &Path, git_mode: &str) -> std::io::Result<()> {
    let mode = std::fs::metadata(path)?.permissions().mode();
    let want = if git_mode == "100755" { mode | ((mode & 0o444) >> 2) } else { mode & !0o111 };
    if want == mode { Ok(()) } else { std::fs::set_permissions(path, std::fs::Permissions::from_mode(want)) }
}

/// The folders of a deleted note that are empty now go, as git does, up to the notes repo.
fn drop_empty(repo: &Path, path: &Path) {
    let _ = path.ancestors().skip(1).take_while(|folder| *folder != repo && folder.starts_with(repo)).try_for_each(std::fs::remove_dir);
}

#[cfg(test)]
#[path = "land_tests.rs"]
mod tests;
