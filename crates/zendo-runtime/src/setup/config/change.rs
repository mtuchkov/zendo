//! The change of a file of the settings: the config, a profile file, the keymap, the recipes of
//! the fonts. The read, the edit and the write in place are under one lock (`atomic::update`, ADR
//! 0029, WRITE-17), and a failure says what failed and the step for the user (FAIL-6).
use crate::atomic;
use crate::setup::fonts::recipe::Recipes;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::{fs as std_fs, io, iter};

/// Changes the file `path` with `edit` under its lock in `locks` (`atomic::update`): `edit` gets
/// the bytes of the file (none when it is not there) and gives the new bytes, or none for no
/// write.
pub(crate) fn change_file(
    locks: &Path,
    path: &Path,
    edit: impl FnOnce(Option<&[u8]>) -> Result<Option<Vec<u8>>, String>,
) -> Result<(), String> {
    atomic::update(locks, path, edit).map_err(|e| failure(locks, path, &e))?
}

/// The head of a new overrides file (REPO-1, REPO-3).
const OVERRIDES_HEAD: &str = "# zendo overrides. They apply over the config, the profile file and zendo.toml of a repository.\n# zendo writes here a change in zendo of a setting that one of them sets, and you can edit it.\n\n";

/// The head of a new file of the overrides of a project (REPO-1, KEEP-3).
const PROJECT_HEAD: &str = "# zendo overrides of this project, for you only: git does not see this file. They apply over the\n# config, the profile file, zendo.toml and the other overrides files. zendo writes here the settings\n# that you keep for this project when you quit, and you can edit it.\n\n";

/// The text `text` of the settings file `path`, made from `bytes` (none: no file): a new overrides
/// file gets a head of its own in place of the head of the config.
pub(super) fn with_head(path: &Path, bytes: Option<&[u8]>, text: Vec<u8>) -> Vec<u8> {
    let named = |n: &str| path.file_name().is_some_and(|f| f == n);
    let parent = |n: &str| {
        path.parent()
            .and_then(Path::file_name)
            .is_some_and(|d| d == n)
    };
    let head = if named(super::project::NAME) && parent(".zendo") {
        PROJECT_HEAD
    } else if named("config.overrides.toml") || parent("overrides") {
        OVERRIDES_HEAD
    } else {
        return text;
    };
    match text.strip_prefix(super::CONFIG_HEAD.as_bytes()) {
        Some(rest) if bytes.is_none() => [head.as_bytes(), rest].concat(),
        _ => text,
    }
}

/// A save needs a config file: an empty path is none.
pub(super) fn no_file(path: &Path) -> Result<(), String> {
    if path.as_os_str().is_empty() {
        Err("no config file".into())
    } else {
        Ok(())
    }
}

/// As `change_file`, in the folder of `path`, which is made first when it is not there: the
/// config and the profile files, whose folder is the folder of zendo.
pub(crate) fn change_in_folder(
    locks: &Path,
    path: &Path,
    edit: impl FnOnce(Option<&[u8]>) -> Result<Option<Vec<u8>>, String>,
) -> Result<(), String> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std_fs::create_dir_all(dir).map_err(|e| failure(locks, path, &e))?;
    }
    change_file(locks, path, edit)
}

/// The message of a write of `path` that failed, with the step for the user (FAIL-6): a lock that
/// a second zendo holds, a backup that a write left (WRITE-23), the backup that zendo cannot make
/// in a folder that it cannot write. A write that the system denied is the backup's when the
/// system denies the user the write of its folder, whatever the mode bits say (A3R-14).
pub fn failure(locks: &Path, path: &Path, error: &io::Error) -> String {
    let file = path.display();
    let backup = atomic::backup_shown(path);
    let folder = backup.parent().unwrap_or(Path::new("."));
    match error.kind() {
        io::ErrorKind::WouldBlock => format!(
            "cannot write {file}: a second zendo holds its lock and writes it now: wait until it saves, or close it, then try again"
        ),
        io::ErrorKind::AlreadyExists => {
            left_backup(path).unwrap_or_else(|| format!("cannot write {file}: {error}"))
        }
        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem
            if denied(folder) && !denied(locks) =>
        {
            format!(
                "cannot write {file}: zendo first keeps its text in the backup {}, and cannot write the folder {} ({error}): make the folder writable for you, then try again",
                backup.display(),
                folder.display()
            )
        }
        _ => format!("cannot write {file}: {error}"),
    }
}

/// The backup `name~~` of `path` that a write of zendo left when it did not end, or none (WRITE-23,
/// FAIL-7): the message names the two files and the step for the user (FAIL-6). zendo does not
/// write the file while the backup is there (WRITE-26), and no editor of zendo opens these files.
/// A `name~~` that links to no file is no backup: the next write removes it (WRITE-40).
pub fn left_backup(path: &Path) -> Option<String> {
    if !atomic::holds_backup(&atomic::backup_for(path)) {
        return None;
    }
    let backup = atomic::backup_shown(path);
    let (file, kept) = (path.display(), backup.display());
    Some(format!(
        "{kept} holds the text of {file} from before a write of zendo that did not end, and zendo does not write {file} while it is there: compare the two files, keep the text that you want in {file}, then delete {kept}"
    ))
}

/// The messages of the backups that writes of zendo left beside the config `config`, the keymap
/// file that it names, the profile files, the overrides files, the recipes of the fonts and the
/// files that the recipes write (WRITE-23, FAIL-7, A3R-12, REPO-3): for the start and for `zendo
/// doctor`. The backup of a write that a second zendo runs now, under its lock in `locks`, is not
/// left.
pub fn left_backups(locks: &Path, config: &Path) -> Vec<String> {
    let keymap = super::UserConfig::load_from(config).keymap_path();
    let settings = [
        config.to_path_buf(),
        super::repo_file::overrides_file(config),
    ]
    .into_iter()
    .chain(keymap);
    let folders = ["profiles", "overrides"]
        .into_iter()
        .flat_map(|f| toml_files(&config.with_file_name(f)));
    let files = settings.chain(folders).chain(recipe_files(config));
    files.filter_map(|f| left_of(locks, &f, &|| ())).collect()
}

/// The left backup of `file`: the lock is tried first, and the backup is looked at while the lock
/// is held, so that a write that ends in between is not reported (A3R-15). A test runs `between`
/// after the try. A lock folder that does not work hides no backup.
pub(super) fn left_of(locks: &Path, file: &Path, between: &dyn Fn()) -> Option<String> {
    let lock = atomic::try_lock(locks, file);
    between();
    if matches!(lock, Ok(None)) {
        return None;
    }
    left_backup(file)
}

/// The settings files of the folder `folder`, the profile files or the overrides files of the
/// profiles, also one of which only the backup `name~~` is there.
fn toml_files(folder: &Path) -> BTreeSet<PathBuf> {
    let names = std_fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned());
    names
        .map(|n| n.strip_suffix("~~").map(str::to_string).unwrap_or(n))
        .filter(|n| n.ends_with(".toml"))
        .map(|n| folder.join(n))
        .collect()
}

/// The recipes of the fonts beside the config, and the files that they write.
fn recipe_files(config: &Path) -> Vec<PathBuf> {
    let recipes = config.with_file_name("terminal-fonts.toml");
    let written = Recipes::load(&recipes)
        .map(|r| r.files())
        .unwrap_or_default();
    iter::once(recipes).chain(written).collect()
}

/// The system denies the user the write of the folder `dir`: no access, no permission, or a file
/// system that is read only. The access of the user decides, not the mode bits (A3R-14).
fn denied(dir: &Path) -> bool {
    use rustix::{
        fs::{Access, AtFlags, CWD, accessat},
        io::Errno,
    };
    accessat(CWD, dir, Access::WRITE_OK, AtFlags::EACCESS)
        .is_err_and(|e| matches!(e, Errno::ACCESS | Errno::PERM | Errno::ROFS))
}

#[cfg(test)]
#[path = "change_tests.rs"]
mod tests;
