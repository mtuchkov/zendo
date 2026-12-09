use super::*;
use std::path::PathBuf;

/// A clean folder of the test `name` with a config file `text`, and its lock folder.
fn config_with(name: &str, text: &str) -> (PathBuf, PathBuf) {
    let dir = crate::runtime::test_folder::temp(&format!("zendo-change-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("config.toml"), text).unwrap();
    (dir.join("locks"), dir.join("config.toml"))
}

// WRITE-23, WRITE-26, FAIL-6, FAIL-7, A3R-2: a save while a backup of the config from a write that
// did not end is there: the config does not change, and the message names the two files and the
// step, not the editor of zendo, which does not open the config.
#[test]
fn a_save_names_a_left_backup_of_the_config_and_the_step() {
    let (locks, path) = config_with("left", "# mine\nwid");
    let backup = path.with_file_name("config.toml~~");
    std::fs::write(&backup, "width = 80\nsound = false\n").unwrap();
    let error = super::super::UserConfig::update(&locks, &path, |u| u.music = Some(false)).unwrap_err();
    assert!(error.contains(&backup.display().to_string()) && error.contains("compare the two files") && error.contains("then delete"), "{error}");
    assert!(!error.contains("in zendo"), "zendo opens no config: {error}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "# mine\nwid", "the config stays");
    assert_eq!(std::fs::read_to_string(&backup).unwrap(), "width = 80\nsound = false\n", "the backup stays");
    assert_eq!(left_backups(&locks, &path), vec![error], "the start names the same backup");
}

// WRITE-23, WRITE-17: the backup of a write that a second zendo runs now is not left: the start
// names no backup while the lock of the file is held.
#[test]
fn the_backup_of_a_running_write_is_not_left() {
    let (locks, path) = config_with("running", "");
    std::fs::write(&path, format!("keymap = {:?}\n", path.with_file_name("keys.toml"))).unwrap();
    std::fs::write(path.with_file_name("config.toml~~"), "a = 1\n").unwrap();
    let held = crate::atomic::lock(&locks, &path).unwrap();
    assert!(left_backups(&locks, &path).is_empty(), "a write runs: its backup is not left");
    drop(held);
    assert_eq!(left_backups(&locks, &path).len(), 1);
    std::fs::write(path.with_file_name("keys.toml~~"), "").unwrap();
    std::fs::write(path.with_file_name("keys.toml"), "").unwrap();
    assert_eq!(left_backups(&locks, &path).len(), 2, "the backup of the keymap counts too");
}

// FAIL-6, A3R-4: a lock that a second zendo holds: the message names the file and the step.
#[test]
fn a_held_lock_names_the_file_and_the_step() {
    let (locks, path) = config_with("held", "a = 1\n");
    let held = crate::atomic::lock(&locks, &path).unwrap();
    let error = change_file(&locks, &path, |_| Ok(Some(b"a = 2\n".to_vec()))).unwrap_err();
    drop(held);
    assert!(error.contains(&path.display().to_string()) && error.contains("a second zendo holds its lock") && error.contains("then try again"), "{error}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "a = 1\n");
}

// FAIL-6, A3R-4: a folder that zendo cannot write, with a config that it can write: the backup
// fails, and the message names the folder and the step.
#[test]
fn a_read_only_folder_names_the_folder_of_the_backup() {
    use std::os::unix::fs::PermissionsExt;
    let (locks, path) = config_with("read-only", "a = 1\n");
    std::fs::create_dir_all(&locks).unwrap();
    let folder = path.parent().unwrap().to_path_buf();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555)).unwrap();
    let result = change_file(&locks, &path, |_| Ok(Some(b"a = 2\n".to_vec())));
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    // A user who writes each folder, as root, makes the backup.
    if result.is_ok() {
        return;
    }
    let error = result.unwrap_err();
    assert!(error.contains("backup") && error.contains(&format!("folder {}", std::fs::canonicalize(&folder).unwrap().display())) && error.contains("make the folder writable"), "{error}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "a = 1\n");
}
