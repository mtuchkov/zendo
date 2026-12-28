//! The look of the core at the disk (ADR 0028, CORE-1): whether the notes and the open document
//! changed and whose backup is there, which checkouts are there and on which branch, which named
//! paths are gone, and the stamps of the files that the colors of the tabs depend on. The core asks
//! with a `Look` and gets a `Seen`; the runtime looks here, away from the UI loop. Its tests make a
//! repository with `git`, so they are in the root `tests/tree_worktrees/disk_look.rs` (ADR 0049).
use crate::core::shared::disk::{Look, Seen, Stamp};
use crate::docs::notes::{git_branch, git_moved};
use crate::docs::structure;
use crate::docs::tree::worktree;
use crate::text::zendo_dir;
use crate::{atomic, repo};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::fs::DirEntry;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Looks at the disk for `look`.
pub fn look(look: &Look) -> Seen {
    let modified = |path: &Path| fs::metadata(path).and_then(|m| m.modified()).ok();
    let entries: Vec<DirEntry> = fs::read_dir(&look.notes)
        .map(|dir| dir.flatten().collect())
        .unwrap_or_default();
    let notes: Vec<Option<SystemTime>> = entries
        .iter()
        .filter(|e| e.path().extension().is_some_and(|x| x == "md"))
        .map(|e| e.metadata().and_then(|m| m.modified()).ok())
        .collect();
    let open = look.open.as_deref().and_then(modified);
    Seen {
        repo: repo::is_repo(&look.root),
        structure: modified(&structure::path(&look.root)),
        notes: (
            notes.len(),
            notes.iter().copied().chain([open]).max().flatten(),
        ),
        backups: backups(&entries, look.open.as_deref()),
        open: look.open.clone().map(|path| (path.clone(), path.exists())),
        branches: look
            .branches
            .iter()
            .map(|path| (path.clone(), git_branch(path)))
            .collect(),
        worktrees: (1..look.sessions)
            .filter(|n| worktree::of(&look.root, *n).is_some())
            .collect(),
        absent: look
            .exist
            .iter()
            .filter(|path| !path.exists())
            .cloned()
            .collect(),
        instructions: instructions(&zendo_dir::instructions_file(&look.root)),
        old_prompt: zendo_dir::old_prompt_file(&look.root).exists(),
        git: git_moved(look.open.as_deref().unwrap_or(&look.root)),
        stamps: look
            .stamp
            .iter()
            .map(|path| (path.clone(), file_stamp(path)))
            .collect(),
        number: look.number,
    }
}

/// The start instructions in the file `path`: their text, or why the file that is there does not
/// read (not UTF-8, no permission); none: no file (CLAUDE-9, FAIL-1).
fn instructions(path: &Path) -> Option<Result<String, String>> {
    match fs::read_to_string(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        read => Some(read.map_err(|e| e.to_string())),
    }
}

/// The files whose backup `name~~` is there, with their stamps: of the entries of the notes
/// folder, and of the open document `open`, whose backup is beside the file that a link names
/// (WRITE-24, WRITE-28, S71-27, W72-5). A link to no file is no backup (WRITE-40).
fn backups(entries: &[DirEntry], open: Option<&Path>) -> BTreeMap<PathBuf, Stamp> {
    use std::os::unix::ffi::OsStrExt;
    let file_of = |backup: PathBuf| {
        backup
            .as_os_str()
            .as_bytes()
            .strip_suffix(b"~~")
            .map(|file| PathBuf::from(OsStr::from_bytes(file)))
    };
    let notes = entries
        .iter()
        .map(DirEntry::path)
        .filter(|p| atomic::is_backup(p) && atomic::holds_backup(p))
        .filter_map(file_of);
    let open = open
        .filter(|p| atomic::holds_backup(&atomic::backup_for(p)))
        .map(Path::to_path_buf);
    notes
        .chain(open)
        .map(|file| (file.clone(), stamp(&file)))
        .collect()
}

/// When `file` and its backup changed last, and how long they are.
fn stamp(file: &Path) -> Stamp {
    Stamp {
        file: file_stamp(file),
        backup: file_stamp(&atomic::backup_for(file)),
    }
}

/// When `path` changed last, and how long it is; none: it is not there.
fn file_stamp(path: &Path) -> Option<(SystemTime, u64)> {
    fs::metadata(path)
        .ok()
        .map(|m| (m.modified().unwrap_or(SystemTime::UNIX_EPOCH), m.len()))
}
