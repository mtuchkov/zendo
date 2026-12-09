//! The change of a file of the settings: the config, a profile file, the keymap, the recipes of
//! the fonts. The read, the edit and the write in place are under one lock (`atomic::update`, ADR
//! 0029, WRITE-17), and a failure says what failed and the step for the user (FAIL-6).
use std::io;
use std::path::Path;

/// Changes the file `path` with `edit` under its lock in `locks` (`atomic::update`): `edit` gets
/// the bytes of the file (none when it is not there) and gives the new bytes, or none for no
/// write.
pub(crate) fn change_file(locks: &Path, path: &Path, edit: impl FnOnce(Option<&[u8]>) -> Result<Option<Vec<u8>>, String>) -> Result<(), String> {
    crate::atomic::update(locks, path, edit).map_err(|e| failure(locks, path, &e))?
}

/// As `change_file`, in the folder of `path`, which is made first when it is not there: the
/// config and the profile files, whose folder is the folder of zendo.
pub(crate) fn change_in_folder(locks: &Path, path: &Path, edit: impl FnOnce(Option<&[u8]>) -> Result<Option<Vec<u8>>, String>) -> Result<(), String> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| failure(locks, path, &e))?;
    }
    change_file(locks, path, edit)
}

/// The message of a write of `path` that failed, with the step for the user (FAIL-6): a lock that
/// a second zendo holds, a backup that a write left (WRITE-23), the backup that zendo cannot make
/// in a folder that it cannot write.
pub fn failure(locks: &Path, path: &Path, error: &io::Error) -> String {
    let file = path.display();
    let backup = crate::atomic::backup_for(path);
    let folder = backup.parent().unwrap_or(Path::new("."));
    match error.kind() {
        io::ErrorKind::WouldBlock => format!("cannot write {file}: a second zendo holds its lock and writes it now: wait until it saves, or close it, then try again"),
        io::ErrorKind::AlreadyExists => left_backup(path).unwrap_or_else(|| format!("cannot write {file}: {error}")),
        io::ErrorKind::PermissionDenied if read_only(folder) && !read_only(locks) => {
            format!("cannot write {file}: zendo first keeps its text in the backup {}, and cannot write the folder {} ({error}): make the folder writable for you, then try again", backup.display(), folder.display())
        }
        _ => format!("cannot write {file}: {error}"),
    }
}

/// The backup `name~~` of `path` that a write of zendo left when it did not end, or none (WRITE-23,
/// FAIL-7): the message names the two files and the step for the user (FAIL-6). zendo does not
/// write the file while the backup is there (WRITE-26), and no editor of zendo opens these files.
pub fn left_backup(path: &Path) -> Option<String> {
    let backup = crate::atomic::backup_for(path);
    std::fs::symlink_metadata(&backup).ok()?;
    let (file, kept) = (path.display(), backup.display());
    Some(format!("{kept} holds the text of {file} from before a write of zendo that did not end, and zendo does not write {file} while it is there: compare the two files, keep the text that you want in {file}, then delete {kept}"))
}

/// The messages of the backups that writes of zendo left beside the config `config` and beside
/// the keymap file that it names (WRITE-23, FAIL-7): for the start and for `zendo doctor`. The
/// backup of a write that a second zendo runs now, under its lock in `locks`, is not left.
pub fn left_backups(locks: &Path, config: &Path) -> Vec<String> {
    let keymap = super::UserConfig::load_from(config).keymap_path();
    let idle = |f: &Path| !matches!(crate::atomic::try_lock(locks, f), Ok(None));
    std::iter::once(config.to_path_buf()).chain(keymap).filter_map(|f| left_backup(&f).filter(|_| idle(&f))).collect()
}

/// The folder `dir` is there and its permissions give no write.
fn read_only(dir: &Path) -> bool {
    std::fs::metadata(dir).is_ok_and(|m| m.permissions().readonly())
}

#[cfg(test)]
#[path = "change_tests.rs"]
mod tests;
