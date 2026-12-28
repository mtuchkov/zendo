//! The count and the delete of a folder with all that it holds, for the delete of the file tree
//! (FILES-127, FILES-129 to FILES-132). The core decides; here the disk is read and changed.
use crate::atomic;
use crate::core::app::Refusal;
use crate::core::shared::tree::{Scan, Want};
use crate::core::shared::{FolderCount, Trashed};
use crate::docs::tree::notes_of;
use crate::runtime::platform::tree_walk::{self, Walk};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::{fs, io, process};

/// One thing in a folder: a file, a link or a folder, with its file of the disk (`ino`) and the
/// time of the last change of its status (`changed`, seconds and nanoseconds).
struct Entry {
    path: PathBuf,
    dir: bool,
    link: bool,
    len: u64,
    modified: Option<SystemTime>,
    ino: u64,
    changed: (i64, i64),
}

/// What the folder `path` of the repository `root` holds, or why it could not be read: the
/// files that the view of the tree shows count as shown, the rest as hidden (FILES-127). `text`:
/// the view shows the text files of every kind, as the text view and the worktree views; else it
/// shows markdown files.
pub(in crate::runtime) fn count(
    root: &Path,
    path: &Path,
    text: bool,
) -> Result<FolderCount, String> {
    count_on(root, (path, text), DEVICE)
}

/// The disk of a path, from its metadata; a test gives its own to stand for a mounted disk.
type Device = fn(&Path, &fs::Metadata) -> u64;

/// The disk of a path as the system tells it.
const DEVICE: Device = |_, meta| meta.dev();

/// `count`, with the disk of each path from `device`.
fn count_on(
    root: &Path,
    (path, text): (&Path, bool),
    device: Device,
) -> Result<FolderCount, String> {
    let entries = entries(path, device).map_err(|error| match error.kind() {
        io::ErrorKind::CrossesDevices => error.to_string(),
        _ => format!("could not read {}/: {error}", name(path)),
    })?;
    let files = entries.iter().filter(|entry| !entry.dir).count();
    let shown = shown(root, path, text);
    Ok(FolderCount {
        files,
        folders: entries.len() - files,
        hidden: files.saturating_sub(shown),
        print: print(path, &entries),
    })
}

/// The files under the folder `path` that the tree shows: of its view for a folder of the
/// repository `root`, with `text` the text files that are not too large, also markdown ones
/// (FILES-79), else the markdown files; else of the notes outside it, whose rows hold the whole
/// path (FILES-25).
fn shown(root: &Path, path: &Path, text: bool) -> usize {
    let under = path.starts_with(root);
    let scan = Scan {
        root: root.to_path_buf(),
        want: Want::Under {
            under: path.to_path_buf(),
            text,
        },
        notes: (!under).then(|| path.to_path_buf()),
        named: Vec::new(),
    };
    if under {
        let shows = |file: &&PathBuf| !text || tree_walk::is_text(&root.join(file));
        Walk::of(&scan).map_or(0, |walk| walk.all().files.iter().filter(shows).count())
    } else {
        notes_of(&scan).len()
    }
}

/// Deletes the folder `path` with all that it holds, while it holds what the question counted
/// (`asked`): else nothing goes (FILES-130), and nothing goes while a backup in it waits
/// (FILES-129). A link goes as a link, and no removal follows a link (FILES-132). Before the
/// removals zendo must be `alive` (FAIL-9); at the first failure the rest stays, and the refusal
/// says how far it came (FILES-131).
pub(in crate::runtime) fn delete_all(
    path: &Path,
    asked: &FolderCount,
    gate: Gate<'_>,
    trash: Option<IntoTrash<'_>>,
) -> Result<(), Refusal> {
    delete_on(path, asked, (gate, trash), DEVICE)
}

/// What a delete of a folder takes from the rest of the runtime: the folder of the locks of zendo
/// (WRITE-17), whether zendo is alive (FAIL-9), and the move of a folder to another name beside it
/// (`perform_files::set_aside`).
pub(in crate::runtime) type Gate<'a> = (&'a Path, &'a dyn Fn() -> io::Result<()>, Aside<'a>);

/// The move of a folder from one name to another beside it.
pub(in crate::runtime) type Aside<'a> = &'a dyn Fn(&Path, &Path) -> io::Result<()>;

/// The refusal of the delete of the folder `path` while a file of `unsaved`, a file of text that no
/// file holds yet by a name outside the folder, is a file in it through a link (FILES-129).
pub(in crate::runtime) fn unsaved_in(path: &Path, unsaved: &[PathBuf]) -> Option<Refusal> {
    let folder = fs::canonicalize(path).ok()?;
    let inside =
        |file: &&PathBuf| fs::canonicalize(file).is_ok_and(|real| real.starts_with(&folder));
    let files: Vec<String> = unsaved
        .iter()
        .filter(inside)
        .map(|file| name(file))
        .collect();
    let files = files.join(", ");
    (!files.is_empty()).then(|| Refusal::Failed(format!("unsaved text in {files}: save it first")))
}

/// The place in the trash that takes the folder of a delete, and the move into it (FILES-137).
pub(in crate::runtime) type IntoTrash<'a> = (&'a Trashed, &'a dyn Fn(&Trashed) -> io::Result<()>);

/// `delete_all`, with the disk of each path from `device`. With `trash`, the folder goes into the
/// trash as a whole after the same checks, and nothing is deleted (FILES-137). Each file is
/// checked under the lock of zendo (WRITE-17).
fn delete_on(
    path: &Path,
    asked: &FolderCount,
    ((locks, alive, aside), trash): (Gate<'_>, Option<IntoTrash<'_>>),
    device: Device,
) -> Result<(), Refusal> {
    let failed = |error: io::Error| Refusal::Failed(error.to_string());
    let listed = entries(path, device).map_err(failed)?;
    if print(path, &listed) != asked.print {
        return Err(Refusal::Changed);
    }
    let folder = fs::symlink_metadata(path).map_err(failed)?.ino();
    check_files(locks, &listed)?;
    if let Some((to, into)) = trash {
        // A change during the checks keeps the folder too.
        let entries = entries(path, device).map_err(failed)?;
        if print(path, &entries) != asked.print {
            return Err(Refusal::Changed);
        }
        return alive().and_then(|()| into(to)).map_err(failed);
    }
    alive().map_err(|error| stopped(path, asked.files, device, &error))?;
    remove_aside(path, asked, (aside, folder), device)
}

/// Removes the folder `path` of the inode `folder` with all that it holds: first it goes to a
/// name of its own beside it, by a rename that takes a link as a link, so that no program makes a
/// file in it any more; then, while it is the checked folder and holds what was counted, it goes
/// through the handles of its folders, which follow no link that replaced a folder (FILES-132).
/// Else it goes back and nothing goes (FILES-130); after a failure what is left goes back and the
/// refusal says how far it came (FILES-131).
fn remove_aside(
    path: &Path,
    asked: &FolderCount,
    (aside, folder): (Aside<'_>, u64),
    device: Device,
) -> Result<(), Refusal> {
    let away = aside_of(path).ok_or_else(|| not_aside(path, None, "no free name beside it"))?;
    aside(path, &away).map_err(|error| not_aside(path, Some(&away), &error.to_string()))?;
    let same = fs::symlink_metadata(&away).is_ok_and(|meta| meta.is_dir() && meta.ino() == folder);
    let held = same.then(|| entries(&away, device).ok()).flatten();
    if held.is_none_or(|entries| print(&away, &entries) != asked.print) {
        return Err(put_back(aside, &away, path)
            .err()
            .unwrap_or(Refusal::Changed));
    }
    fs::remove_dir_all(&away).map_err(|error| match put_back(aside, &away, path) {
        Ok(()) => stopped(path, asked.files, device, &error),
        // FAIL-6: how far it came, and where the folder is now.
        Err(Refusal::Failed(back)) => {
            let how = how_far(&away, asked.files, device, &error);
            Refusal::Failed(format!("{how}; {back}"))
        }
        Err(refusal) => refusal,
    })
}

/// The refusal of a folder `path` that could not move aside to `away` before its delete, for
/// `why`: nothing went (FAIL-6).
fn not_aside(path: &Path, away: Option<&Path>, why: &str) -> Refusal {
    let to = away
        .map(|away| format!(" to {}", name(away)))
        .unwrap_or_default();
    Refusal::Failed(format!("could not move {}/ aside{to}: {why}", name(path)))
}

/// A free name beside the folder `path` for its delete: hidden, with the process of zendo.
fn aside_of(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?.to_string_lossy();
    let pid = process::id();
    let mut names =
        (0..100).map(|n| path.with_file_name(format!(".{name}.zendo-delete-{pid}-{n}")));
    names.find(|name| fs::symlink_metadata(name).is_err())
}

/// The folder at `away` goes back to its name `path`; the refusal names where it is when it
/// cannot (FAIL-6).
fn put_back(aside: Aside<'_>, away: &Path, path: &Path) -> Result<(), Refusal> {
    aside(away, path).map_err(|error| {
        let (away, path) = (away.display(), name(path));
        Refusal::Failed(format!(
            "{path}/ is now {away} and could not go back: {error}"
        ))
    })
}

/// Each file of `entries` that is no link, under the lock of zendo one at a time in path order: no
/// write of zendo runs in it while its backup is checked, the files that the delete opens stay
/// few, and a file that zendo never wrote keeps no lock file (WRITE-17, FILES-129).
fn check_files(locks: &Path, entries: &[Entry]) -> Result<(), Refusal> {
    let failed = |error: io::Error| Refusal::Failed(error.to_string());
    let mut files = entries.iter().filter(|entry| !entry.dir && !entry.link);
    files.try_for_each(|file| {
        let waits = atomic::check_locked(locks, &file.path, || backup_waits(file));
        waits.map_err(failed)?.map_or(Ok(()), Err)
    })
}

/// The refusal of a delete of the folder `path` of `total` files that stopped on `error`: how far
/// it came, from the files that are left on the disk (FILES-131).
fn stopped(path: &Path, total: usize, device: Device, error: &io::Error) -> Refusal {
    Refusal::Failed(how_far(path, total, device, error))
}

/// How far the delete of the folder `path` of `total` files came before `error`, from the files
/// that are left on the disk (FILES-131).
fn how_far(path: &Path, total: usize, device: Device, error: &io::Error) -> String {
    let left = match entries(path, device) {
        Ok(entries) => entries.iter().filter(|entry| !entry.dir).count().min(total),
        Err(error) if error.kind() == io::ErrorKind::NotFound => 0,
        Err(_) => total,
    };
    let done = total - left;
    let what = format!(
        "stopped after {done} of {total} files, {left} left in {}/",
        name(path)
    );
    format!("{what}: {error}")
}

/// The refusal for the file `file` while a backup waits for the choice of the user: its own
/// `path~~`, or `path` itself as a backup `name~~`, also when `name` is gone (FILES-129, S73-9).
/// The refusal names the file of the backup, so that the question of the backup can show. A link
/// goes as a link: the backup of its target does not hold it (FILES-132).
fn backup_waits(file: &Entry) -> Option<Refusal> {
    let path = file.path.as_path();
    if file.link {
        return None;
    }
    if let Some(why) = atomic::backup_waits(path) {
        let why = why.to_string();
        return Some(Refusal::Waits {
            path: path.to_path_buf(),
            why,
        });
    }
    let backup = atomic::is_backup(path) && atomic::holds_backup(path);
    backup.then(|| {
        let file = path
            .file_name()
            .and_then(|n| n.to_str()?.strip_suffix("~~"));
        Refusal::Waits {
            path: file.map_or_else(|| path.to_path_buf(), |file| path.with_file_name(file)),
            why: format!("the backup {} waits for a choice", name(path)),
        }
    })
}

/// All that the folder `path` holds, at any depth, in path order. A link is an entry of its
/// own, and the walk does not follow it (FILES-132); `path` itself must be a folder, not a link
/// to one. The walk does not go into another disk: a folder on another disk than the folder of
/// `path`, `path` too, is refused (FILES-134).
fn entries(path: &Path, device: Device) -> io::Result<Vec<Entry>> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_dir() {
        let not = format!("{}/ is not a folder", name(path));
        return Err(io::Error::new(io::ErrorKind::NotADirectory, not));
    }
    let parent = path.parent().unwrap_or(path);
    let disk = device(path, &meta);
    if device(parent, &fs::metadata(parent)?) != disk {
        return Err(mounted(path, path));
    }
    let mut out = Vec::new();
    walk(path, path, (disk, device), &mut out)?;
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

/// The things under `dir` of the folder `folder`, all on the disk `disk`.
fn walk(folder: &Path, dir: &Path, disk: (u64, Device), out: &mut Vec<Entry>) -> io::Result<()> {
    fs::read_dir(dir)?.try_for_each(|entry| {
        let path = entry?.path();
        let meta = fs::symlink_metadata(&path)?;
        if meta.is_dir() {
            if (disk.1)(&path, &meta) != disk.0 {
                return Err(mounted(folder, &path));
            }
            walk(folder, &path, disk, out)?;
        }
        out.push(Entry {
            dir: meta.is_dir(),
            link: meta.file_type().is_symlink(),
            len: meta.len(),
            modified: meta.modified().ok(),
            ino: meta.ino(),
            changed: (meta.ctime(), meta.ctime_nsec()),
            path,
        });
        Ok(())
    })
}

/// The hash of the paths in `folder`, the kinds, and the sizes, the times of the last change, the files of the
/// disk and the times of the last change of the status of the files of `entries`: a file written
/// in place or replaced with the same size and time changes it too. Those of a folder are left
/// out, since a file system changes them with its entries (FILES-130).
fn print(folder: &Path, entries: &[Entry]) -> u64 {
    let mut hasher = DefaultHasher::new();
    entries.iter().for_each(|entry| {
        let path = entry.path.strip_prefix(folder).unwrap_or(&entry.path);
        let file = (!entry.dir).then_some((entry.len, entry.modified, entry.ino, entry.changed));
        (path, entry.dir, file).hash(&mut hasher);
    });
    hasher.finish()
}

/// The refusal of the folder `at` in the folder `folder`, or `folder` itself, on which another
/// disk is mounted (FILES-134).
fn mounted(folder: &Path, at: &Path) -> io::Error {
    let rel = at.strip_prefix(folder).unwrap_or(at);
    let shown = if rel.as_os_str().is_empty() {
        name(folder)
    } else {
        format!("{}/{}", name(folder), rel.display())
    };
    let why = format!("{shown} is another disk mounted in the folder");
    io::Error::new(io::ErrorKind::CrossesDevices, why)
}

/// The name of a folder for a message: the user knows where it is (FAIL-6).
fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
#[path = "perform_folder_tests.rs"]
mod tests;
