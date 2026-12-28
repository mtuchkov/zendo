//! The commands that write, move and delete the documents of the user, and the moves into the
//! trash of zendo and back (FILES-137, FILES-138). The reads are in `perform_reads`.
use crate::core::shared::writes_io::{Cmd as WritesCmd, News as WritesNews};
use std::borrow::Cow;
use std::path::{Path, PathBuf};

use crate::atomic;
use crate::atomic::Locked;
use crate::core::app::{BaseHash, FileOp, Refusal};
use crate::core::shared::Trashed;
use crate::core::shared::library_io::{Left, News};
use crate::runtime::docs::write_locked::{Over, under_lock};
use crate::runtime::perform::Context;
use crate::text::markdown;
use std::io::ErrorKind;
use std::{fs, io};

/// WRITE-15: the file is read directly before the write, under its lock (WRITE-17). If it has
/// the hash that the core knows, or there is no file, `body` is written in place (WRITE-8); else
/// nothing is written, and the core gets the file (WRITE-10). A new note, for which the core
/// knows no file, does not take a file that is there: it gets the next free name beside it, and
/// the core hears of it (NOTE-35).
pub(in crate::runtime) fn write_note(context: &Context, write: WritesCmd) -> Vec<WritesNews> {
    let WritesCmd::Write {
        path,
        body,
        base,
        new,
        ..
    } = write;
    let path = context.real(path);
    let written = |path: PathBuf, done: io::Result<Option<String>>| {
        let result = match done {
            Ok(None) => Ok(body.clone()),
            Ok(Some(_)) => Err("a file with this name is there".to_string()),
            Err(error) => Err(error.to_string()),
        };
        let result = result.map_err(|error| format!("{}: {error}", name(&path)));
        WritesNews::Written { path, result }
    };
    match over(&context.locks, &path, &body, base, new) {
        Ok(Some(Over::Disk(_))) if new => {
            let free = free_beside(&path);
            context
                .placed
                .lock()
                .unwrap()
                .insert(path.clone(), free.clone());
            let done = over(&context.locks, &free, &body, None, false)
                .map(|over| over.map(|_| String::new()));
            vec![
                WritesNews::Placed {
                    asked: path,
                    at: free.clone(),
                },
                written(free.clone(), done),
            ]
        }
        Ok(Some(Over::Disk(disk))) => vec![WritesNews::Outside { path, disk }],
        Ok(Some(Over::Waits(told))) => vec![told],
        done => vec![written(path, done.map(|over| over.map(|_| String::new())))],
    }
}

/// Writes `body` over the file `path` if the file fits the base; else gives what the file holds.
/// The base is the hash of the bytes of the file (WRITE-13). A file that is not UTF-8 is not
/// written over: its text in zendo would not hold its bytes (FAIL-5); a new note goes beside it.
fn over(
    locks: &Path,
    path: &Path,
    body: &str,
    base: Option<BaseHash>,
    new: bool,
) -> io::Result<Option<Over<String, WritesNews>>> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let waits = |locked: &Locked| Ok(super::perform_backup::waits(path, locked));
    under_lock(locks, path, &atomic::disk, waits, |old| {
        // The file holds what the core knows, or what the core writes: the write goes on.
        let Some(bytes) = old.filter(|bytes| {
            !base.as_ref().is_some_and(|base| base.is_of(bytes)) && *bytes != body.as_bytes()
        }) else {
            return Ok(Ok(Cow::Borrowed(body.as_bytes())));
        };
        match String::from_utf8(bytes.to_vec()) {
            Ok(disk) => Ok(Err(disk)),
            Err(_) if new => Ok(Err(String::new())),
            Err(_) => Err(not_utf8()),
        }
    })
}

/// The name of a file for a message: the user knows the folder (FAIL-6).
fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// The first name beside `path` that no file has: `name-2.md`, `name-3.md`.
fn free_beside(path: &Path) -> PathBuf {
    let stem = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let ext = path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let names = (2..).map(|n| path.with_file_name(format!("{stem}-{n}{ext}")));
    names
        .take(10_000)
        .find(|name| !name.exists())
        .unwrap_or_else(|| path.to_path_buf())
}

pub(in crate::runtime) fn file_op(locks: &Path, op: &FileOp) -> Result<Option<String>, Refusal> {
    file_op_when(atomic::alive(), locks, op)
}

/// `file_op`, when zendo is `alive`: else its error, and no change of a file (FAIL-9). The gate
/// is here, directly before the change, and not only at the start of the command.
pub(in crate::runtime) fn file_op_when(
    alive: io::Result<()>,
    locks: &Path,
    op: &FileOp,
) -> Result<Option<String>, Refusal> {
    let failed = |error: io::Error| Refusal::Failed(error.to_string());
    alive.map_err(failed)?;
    let folder_of = |path: &Path| path.parent().map_or(Ok(()), fs::create_dir_all);
    match op {
        FileOp::Delete {
            path,
            trash: Some(to),
        } => into_trash(locks, path, to).map(|()| None).map_err(failed),
        FileOp::Delete { path, trash: None } => {
            fs::remove_file(path).map(|()| None).map_err(failed)
        }
        FileOp::DeleteAll {
            path,
            count,
            trash,
            unsaved,
        } => {
            if let Some(refusal) = super::perform_folder::unsaved_in(path, unsaved) {
                return Err(refusal);
            }
            let into = |to: &Trashed| into_trash(locks, path, to);
            let trash = trash
                .as_ref()
                .map(|to| (to, &into as &dyn Fn(&Trashed) -> _));
            let alive = &atomic::alive as &dyn Fn() -> io::Result<()>;
            let gate = (
                locks,
                alive,
                &set_aside as &dyn Fn(&Path, &Path) -> io::Result<()>,
            );
            super::perform_folder::delete_all(path, count, gate, trash).map(|()| None)
        }
        // `remove_dir` deletes only an empty folder: what it holds stays (FILES-126); so does the
        // move into the trash.
        FileOp::DeleteFolder { path, trash } => empty_folder(locks, path, trash.as_ref())
            .map(|()| None)
            .map_err(|error| match error.kind() {
                ErrorKind::DirectoryNotEmpty => Refusal::Failed(NOT_EMPTY.to_string()),
                _ => failed(error),
            }),
        FileOp::Restore { trashed, path } => restore(trashed, path).map(|()| None),
        FileOp::Unmake { path, body } => unmake(path, body).map(|()| None),
        FileOp::UnmakeFolder { path } => unmake_folder(path).map(|()| None),
        FileOp::Move { target, .. } | FileOp::Make { path: target, .. } if target.exists() => {
            Err(Refusal::Exists)
        }
        FileOp::Move { old, target, .. } => folder_of(target)
            .and_then(|()| fs::rename(old, target))
            .map(|()| None)
            .map_err(failed),
        FileOp::Make {
            path,
            title,
            template,
        } => {
            let template = template
                .as_ref()
                .and_then(|file| fs::read_to_string(file).ok());
            let body = title
                .as_ref()
                .map(|title| markdown::new_text(title, template.as_deref()))
                .unwrap_or_default();
            folder_of(path)
                .and_then(|()| atomic::in_place(locks, path, &body))
                .map(|()| Some(body))
                .map_err(failed)
        }
        FileOp::MakeFolder { path } => fs::create_dir_all(path).map(|()| None).map_err(failed),
    }
}

/// Moves the folder `aside` of a delete that did not finish back to `path`, while no file or folder
/// has that name: else it stays where it is. A folder that is gone, as another zendo moved it back,
/// moves nothing and says only whether its name is there (FILES-151).
pub(in crate::runtime) fn put_back_left(aside: PathBuf, path: PathBuf) -> News {
    let there = |path: &Path| fs::symlink_metadata(path).is_ok();
    let result = match (there(&aside), there(&path)) {
        (false, back) => Ok(back),
        (true, true) => Err(format!("{} is taken", name(&path))),
        (true, false) => set_aside(&aside, &path)
            .map(|()| true)
            .map_err(|e| e.to_string()),
    };
    News::Left(Left::Back {
        aside,
        path,
        result,
    })
}

/// Moves the folder `from` of a delete to the name `to` beside it, or back: a rename, which takes a
/// link as a link and copies nothing (FILES-130, FILES-132).
fn set_aside(from: &Path, to: &Path) -> io::Result<()> {
    fs::rename(from, to)
}

/// Deletes the empty folder `path`: into the trash at `trash`, else for good (FILES-126,
/// FILES-137).
fn empty_folder(locks: &Path, path: &Path, trash: Option<&Trashed>) -> io::Result<()> {
    let Some(to) = trash else {
        return fs::remove_dir(path);
    };
    if fs::read_dir(path)?.next().is_some() {
        return Err(io::Error::from(ErrorKind::DirectoryNotEmpty));
    }
    into_trash(locks, path, to)
}

/// Moves `path` into the trash: a new folder `to.slot`, and in it the item at `to.item`, by a
/// rename, which copies nothing (FILES-137); the core then asks to clean the trash (FILES-144). A rename that fails leaves no new folder, and the item where it was (FILES-145).
pub(in crate::runtime) fn into_trash(locks: &Path, path: &Path, to: &Trashed) -> io::Result<()> {
    let trash = to.slot.parent().unwrap_or(&to.slot);
    fs::create_dir_all(trash)?;
    trash_ignored(locks, trash)?;
    fs::create_dir(&to.slot)?;
    let moved = to
        .item
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::rename(path, &to.item));
    if moved.is_err() {
        drop_empty(to.item.parent(), trash);
    }
    moved
}

/// Git does not see the trash: a `.gitignore` with `*` in the trash itself, a file of zendo, which
/// the cleaning leaves; the `.gitignore` of the repository and `.git/info/exclude` stay as they are
/// (FILES-149).
fn trash_ignored(locks: &Path, trash: &Path) -> io::Result<()> {
    let file = trash.join(".gitignore");
    match fs::symlink_metadata(&file) {
        Ok(_) => Ok(()),
        Err(_) => atomic::in_place(locks, &file, "*\n"),
    }
}

/// Puts the item `trashed` of the trash back at `path`, while nothing is at `path` and the trash
/// still holds it; the folders of the trash that it leaves empty go (FILES-135, FILES-138).
fn restore(trashed: &Path, path: &Path) -> Result<(), Refusal> {
    let said = |why: String| Refusal::Failed(why);
    if fs::symlink_metadata(path).is_ok() {
        return Err(Refusal::Exists);
    }
    if fs::symlink_metadata(trashed).is_err() {
        return Err(said(format!(
            "the trash does not hold {} any more",
            name(path)
        )));
    }
    let failed = |error: io::Error| match error.kind() {
        ErrorKind::AlreadyExists => Refusal::Exists,
        _ => said(error.to_string()),
    };
    path.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| put_back(trashed, path))
        .map_err(failed)?;
    let trash = trashed.ancestors().find(|at| at.ends_with(".zendo/trash"));
    drop_empty(trashed.parent(), trash.unwrap_or(trashed));
    Ok(())
}

/// Moves `trashed` to the free place `path`: a file by a second name, which no file that came at
/// `path` meanwhile loses, then the name in the trash goes; a folder by a rename, which takes no
/// folder that holds something (FILES-138).
fn put_back(trashed: &Path, path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(trashed)?.is_dir() {
        return fs::rename(trashed, path);
    }
    match fs::hard_link(trashed, path) {
        Ok(()) => fs::remove_file(trashed),
        // A file system with no second names: the rename, after the check of the place (a known
        // limit: a file that comes at the place between the check and the rename is replaced).
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::Unsupported | ErrorKind::PermissionDenied
            ) =>
        {
            fs::rename(trashed, path)
        }
        // Any other failure changes nothing: the trash keeps the item (FILES-138).
        Err(error) => Err(error),
    }
}

/// Removes the new file `path` while its text is `body`, the text that zendo made (FILES-138).
fn unmake(path: &Path, body: &str) -> Result<(), Refusal> {
    let said = |why: String| Refusal::Failed(why);
    match fs::read(path) {
        Ok(text) if text == body.as_bytes() => {
            fs::remove_file(path).map_err(|error| said(error.to_string()))
        }
        Ok(_) => Err(said(format!("{} changed since it was made", name(path)))),
        Err(error) => Err(said(format!("{}: {error}", name(path)))),
    }
}

/// Removes the new folder `path` while it is empty: zendo deletes no content that it did not make
/// (FILES-138).
fn unmake_folder(path: &Path) -> Result<(), Refusal> {
    fs::remove_dir(path).map_err(|error| {
        Refusal::Failed(match error.kind() {
            ErrorKind::DirectoryNotEmpty => format!("the folder {}/ holds files now", name(path)),
            ErrorKind::NotFound => format!("{}/ is not there", name(path)),
            _ => error.to_string(),
        })
    })
}

/// Removes the empty folders from `from` up, up to `top` without it.
fn drop_empty(from: Option<&Path>, top: &Path) {
    let folders = from.into_iter().flat_map(Path::ancestors);
    let mut inside = folders.take_while(|at| *at != top && at.starts_with(top));
    inside.try_for_each(fs::remove_dir).unwrap_or_default();
}

/// A folder that holds a file or a folder is not deleted (FILES-127).
const NOT_EMPTY: &str = "the folder is not empty: delete what it holds first";

/// A file that is not UTF-8 text keeps its bytes (FAIL-5).
pub(super) const NOT_UTF8: &str = "the file is not UTF-8 text, and zendo does not write over it: save it as UTF-8 in another editor";

/// The error of a write over a file that is not UTF-8 text (FAIL-5).
pub(in crate::runtime) fn not_utf8() -> io::Error {
    io::Error::new(ErrorKind::InvalidData, NOT_UTF8)
}

#[cfg(test)]
#[path = "perform_files_tests.rs"]
mod tests;
