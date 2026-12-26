use super::{change_file, left_backups, left_of};
use crate::atomic;
use std::cell::RefCell;
use std::fs;
use std::fs::Permissions;
use std::io::{Error, ErrorKind};
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use zendo_test_support::test_folder;

/// A clean folder of the test `name` with a config file `text`, and its lock folder.
fn config_with(name: &str, text: &str) -> (PathBuf, PathBuf) {
    let dir = test_folder::temp(&format!("zendo-change-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("config.toml"), text).unwrap();
    (dir.join("locks"), dir.join("config.toml"))
}

// WRITE-35, WRITE-23, WRITE-26, FAIL-6, FAIL-7: a save while a backup of the config from a write that
// did not end is there: the config does not change, and the message names the two files and the
// step, not the editor of zendo, which does not open the config.
#[test]
fn a_save_names_a_left_backup_of_the_config_and_the_step() {
    let (locks, path) = config_with("left", "# mine\nwid");
    let backup = path.with_file_name("config.toml~~");
    fs::write(&backup, "width = 80\nsound = false\n").unwrap();
    let error =
        super::super::UserConfig::update(&locks, &path, |u| u.music = Some(false)).unwrap_err();
    assert!(
        error.contains(&backup.display().to_string())
            && error.contains("compare the two files")
            && error.contains("then delete"),
        "{error}"
    );
    assert!(
        !error.contains("in zendo"),
        "zendo opens no config: {error}"
    );
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "# mine\nwid",
        "the config stays"
    );
    assert_eq!(
        fs::read_to_string(&backup).unwrap(),
        "width = 80\nsound = false\n",
        "the backup stays"
    );
    assert_eq!(
        left_backups(&locks, &path),
        vec![error],
        "the start names the same backup"
    );
}

// WRITE-35, WRITE-23, WRITE-17: the backup of a write that a second zendo runs now is not left: the start
// names no backup while the lock of the file is held.
#[test]
fn the_backup_of_a_running_write_is_not_left() {
    let (locks, path) = config_with("running", "");
    fs::write(
        &path,
        format!("keymap = {:?}\n", path.with_file_name("keys.toml")),
    )
    .unwrap();
    fs::write(path.with_file_name("config.toml~~"), "a = 1\n").unwrap();
    let held = atomic::lock(&locks, &path).unwrap();
    assert!(
        left_backups(&locks, &path).is_empty(),
        "a write runs: its backup is not left"
    );
    drop(held);
    assert_eq!(left_backups(&locks, &path).len(), 1);
    fs::write(path.with_file_name("keys.toml~~"), "").unwrap();
    fs::write(path.with_file_name("keys.toml"), "").unwrap();
    assert_eq!(
        left_backups(&locks, &path).len(),
        2,
        "the backup of the keymap counts too"
    );
}

// FAIL-6, A3R-4: a lock that a second zendo holds: the message names the file and the step.
#[test]
fn a_held_lock_names_the_file_and_the_step() {
    let (locks, path) = config_with("held", "a = 1\n");
    let held = atomic::lock(&locks, &path).unwrap();
    let error = change_file(&locks, &path, |_| Ok(Some(b"a = 2\n".to_vec()))).unwrap_err();
    drop(held);
    assert!(
        error.contains(&path.display().to_string())
            && error.contains("a second zendo holds its lock")
            && error.contains("then try again"),
        "{error}"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "a = 1\n");
}

// FAIL-6, A3R-4: a folder that zendo cannot write, with a config that it can write: the backup
// fails, and the message names the folder and the step.
#[test]
fn a_read_only_folder_names_the_folder_of_the_backup() {
    use std::os::unix::fs::PermissionsExt;
    let (locks, path) = config_with("read-only", "a = 1\n");
    fs::create_dir_all(&locks).unwrap();
    let folder = path.parent().unwrap().to_path_buf();
    fs::set_permissions(&folder, Permissions::from_mode(0o555)).unwrap();
    let result = change_file(&locks, &path, |_| Ok(Some(b"a = 2\n".to_vec())));
    fs::set_permissions(&folder, Permissions::from_mode(0o755)).unwrap();
    // A user who writes each folder, as root, makes the backup.
    if result.is_ok() {
        return;
    }
    let error = result.unwrap_err();
    assert!(
        error.contains("backup")
            && error.contains(&format!(
                "folder {}",
                fs::canonicalize(&folder).unwrap().display()
            ))
            && error.contains("make the folder writable"),
        "{error}"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "a = 1\n");
}

// FAIL-6, A3R-14: the user cannot write the folder of the config, whatever its mode bits say: in
// `0o575` the owner has no write, though the group and the others have it. The backup cannot be
// made, and by that error of the write the message names the folder of the backup and the step.
#[test]
fn a_folder_that_the_user_cannot_write_is_named_whatever_its_mode() {
    use std::os::unix::fs::PermissionsExt;
    for mode in [0o575, 0o555] {
        let (locks, path) = config_with(&format!("mode-{mode:o}"), "a = 1\n");
        fs::create_dir_all(&locks).unwrap();
        let folder = path.parent().unwrap().to_path_buf();
        fs::set_permissions(&folder, Permissions::from_mode(mode)).unwrap();
        let result = change_file(&locks, &path, |_| Ok(Some(b"a = 2\n".to_vec())));
        fs::set_permissions(&folder, Permissions::from_mode(0o755)).unwrap();
        // A user who writes each folder, as root, makes the backup.
        if result.is_ok() {
            return;
        }
        let error = result.unwrap_err();
        assert!(
            error.contains("backup")
                && error.contains(&format!(
                    "folder {}",
                    fs::canonicalize(&folder).unwrap().display()
                ))
                && error.contains("make the folder writable"),
            "{mode:o}: {error}"
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "a = 1\n");
    }
}

// FAIL-6, A3R-14: a config that the user cannot write, in a folder that the user can write: the
// message is the error of the file, with no word about the folder.
#[test]
fn a_file_that_the_user_cannot_write_is_not_the_folder() {
    use std::os::unix::fs::PermissionsExt;
    let (locks, path) = config_with("file-mode", "a = 1\n");
    fs::set_permissions(&path, Permissions::from_mode(0o444)).unwrap();
    let result = change_file(&locks, &path, |_| Ok(Some(b"a = 2\n".to_vec())));
    fs::set_permissions(&path, Permissions::from_mode(0o644)).unwrap();
    if let Err(error) = result {
        assert!(
            error.contains(&path.display().to_string())
                && !error.contains("make the folder writable"),
            "{error}"
        );
    }
}

// WRITE-23, WRITE-17, FAIL-6, A3R-15: the write of a second zendo ends right after the try of the
// lock: the lock was held at the try, so its backup is no left backup, also when the backup is
// still there or gone at the look.
#[test]
fn a_write_that_ends_during_the_check_is_not_a_left_backup() {
    let (locks, path) = config_with("ends", "a = 1\n");
    let backup = path.with_file_name("config.toml~~");
    fs::write(&backup, "a = 0\n").unwrap();
    let held = RefCell::new(Some(atomic::lock(&locks, &path).unwrap()));
    let end = || {
        let _ = fs::remove_file(&backup);
        drop(held.borrow_mut().take());
    };
    assert_eq!(left_of(&locks, &path, &end), None);
    fs::write(&backup, "a = 0\n").unwrap();
    assert!(
        left_of(&locks, &path, &|| ()).is_some(),
        "with no write, the backup is left"
    );
}

// WRITE-23, FAIL-7, A3R-12: a backup left beside a profile file, beside the recipes of the fonts,
// or beside a file that a recipe writes is named at the start and by doctor, as the backup of the
// config is.
#[test]
fn a_left_backup_of_a_profile_or_a_recipe_is_named() {
    let (locks, path) = config_with("profile-left", "");
    let profiles = path.with_file_name("profiles");
    fs::create_dir_all(&profiles).unwrap();
    fs::write(profiles.join("work.toml"), "# work\nmus").unwrap();
    fs::write(profiles.join("work.toml~~"), "music = false\n").unwrap();
    fs::write(profiles.join("home.toml"), "music = true\n").unwrap();
    let (recipes, terminal) = (
        path.with_file_name("terminal-fonts.toml"),
        path.with_file_name("kitty.conf"),
    );
    fs::write(
        &recipes,
        format!(
            "[kitty]\nfile = {:?}\nprefix = \"font_family\"\nline = \"font_family {{font}}\"\n",
            terminal
        ),
    )
    .unwrap();
    fs::write(path.with_file_name("terminal-fonts.toml~~"), "").unwrap();
    fs::write(&terminal, "font_family Mono\n").unwrap();
    fs::write(path.with_file_name("kitty.conf~~"), "font_family Old\n").unwrap();
    let left = left_backups(&locks, &path);
    for backup in [
        profiles.join("work.toml~~"),
        path.with_file_name("terminal-fonts.toml~~"),
        path.with_file_name("kitty.conf~~"),
    ] {
        assert!(
            left.iter()
                .any(|l| l.starts_with(&format!("{} holds the text of", backup.display()))),
            "{backup:?} is named: {left:#?}"
        );
    }
    assert_eq!(left.len(), 3, "{left:#?}");
}

// FAIL-6, WRITE-23: the config is in a folder that the user reaches through a link: the message
// names the backup and the file in the form that the user gave, not the backup with the real
// folder and the file with the link.
#[test]
fn a_left_backup_in_a_linked_folder_is_named_in_the_form_the_user_gave() {
    let dir = test_folder::temp("zendo-change-linked");
    let _ = fs::remove_dir_all(&dir);
    let (real, linked) = (dir.join("real"), dir.join("linked"));
    fs::create_dir_all(&real).unwrap();
    symlink(&real, &linked).unwrap();
    let path = linked.join("config.toml");
    fs::write(&path, "a = 1\n").unwrap();
    fs::write(real.join("config.toml~~"), "a = 0\n").unwrap();
    let message = super::left_backup(&path).expect("the backup is left");
    let (backup, file) = (
        linked.join("config.toml~~").display().to_string(),
        path.display().to_string(),
    );
    assert!(
        message.starts_with(&format!("{backup} holds the text of {file} from")),
        "{message}"
    );
    assert!(
        message.ends_with(&format!("then delete {backup}")),
        "{message}"
    );
    assert!(
        !message.contains(&real.display().to_string()),
        "no real folder in the message: {message}"
    );
}

// FAIL-6, WRITE-23: the file is a link to a file in another folder: the backup is beside
// the target, and the message names it with its own path, and the file as given.
#[test]
fn a_left_backup_of_a_linked_file_is_named_with_its_own_folder() {
    let dir = test_folder::temp("zendo-change-linked-file");
    let _ = fs::remove_dir_all(&dir);
    let (real, here) = (dir.join("real"), dir.join("here"));
    fs::create_dir_all(&real).unwrap();
    fs::create_dir_all(&here).unwrap();
    fs::write(real.join("config.toml"), "a = 1\n").unwrap();
    symlink(real.join("config.toml"), here.join("config.toml")).unwrap();
    fs::write(real.join("config.toml~~"), "a = 0\n").unwrap();
    let message = super::left_backup(&here.join("config.toml")).expect("the backup is left");
    let (backup, file) = (
        fs::canonicalize(&real).unwrap().join("config.toml~~"),
        here.join("config.toml"),
    );
    assert!(
        message.starts_with(&format!(
            "{} holds the text of {} from",
            backup.display(),
            file.display()
        )),
        "{message}"
    );
}

// FAIL-6, WRITE-23: a write that fails with a backup in a linked folder names the backup and the
// file in the form that the user gave.
#[test]
fn a_failed_write_in_a_linked_folder_names_both_paths_as_given() {
    let dir = test_folder::temp("zendo-change-linked-failure");
    let _ = fs::remove_dir_all(&dir);
    let (real, linked) = (dir.join("real"), dir.join("linked"));
    fs::create_dir_all(&real).unwrap();
    symlink(&real, &linked).unwrap();
    let path = linked.join("config.toml");
    fs::write(&path, "a = 1\n").unwrap();
    fs::write(real.join("config.toml~~"), "a = 0\n").unwrap();
    let error = super::failure(
        &dir.join("locks"),
        &path,
        &Error::from(ErrorKind::AlreadyExists),
    );
    assert!(
        error.starts_with(&format!(
            "{} holds the text of {} from",
            linked.join("config.toml~~").display(),
            path.display()
        )),
        "{error}"
    );
    assert!(!error.contains(&real.display().to_string()), "{error}");
}

// WRITE-23, FAIL-7, REPO-3: a backup left beside an overrides file, the one of the user or the one
// of a profile, is named at the start and by doctor, also when only the backup is there.
#[test]
fn a_left_backup_of_an_overrides_file_is_named() {
    let (locks, path) = config_with("overrides-left", "");
    let overrides = path.with_file_name("overrides");
    fs::create_dir_all(&overrides).unwrap();
    fs::write(
        path.with_file_name("config.overrides.toml~~"),
        "sound = false\n",
    )
    .unwrap();
    fs::write(overrides.join("work.toml"), "# work\nmus").unwrap();
    fs::write(overrides.join("work.toml~~"), "music = false\n").unwrap();
    fs::write(overrides.join("home.toml~~"), "music = true\n").unwrap();
    let left = left_backups(&locks, &path);
    for backup in [
        path.with_file_name("config.overrides.toml~~"),
        overrides.join("work.toml~~"),
        overrides.join("home.toml~~"),
    ] {
        assert!(
            left.iter()
                .any(|l| l.starts_with(&format!("{} holds the text of", backup.display()))),
            "{backup:?} is named: {left:#?}"
        );
    }
    assert_eq!(left.len(), 3, "{left:#?}");
}

// WRITE-17, FAIL-1, A3R-10: zendo starts while a second zendo writes the config in place and
// is halfway: the start waits for the write and reads the whole new text, not a part of it with
// the defaults for the rest.
#[test]
fn the_start_reads_the_whole_config_during_a_write() {
    let (locks, path) = config_with("start-read", "width = 70\n");
    let theirs = b"width = 80\nagent = \"codex\"\nmusic = false\n";
    let (cfg, problems) = atomic::meet_halfway(&locks, &path, Some(b"# mine\nwid"), theirs, || {
        super::super::UserConfig::read_in(&locks, &path)
    });
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(
        (cfg.width, cfg.agent.as_deref(), cfg.music),
        (Some(80), Some("codex"), Some(false))
    );
}

// WRITE-35, WRITE-40: a `config.toml~~` that is a link to no file is no backup: the start and
// doctor name no left backup, and a save writes the config and removes only the link.
#[test]
fn a_backup_link_to_no_file_is_no_left_backup() {
    let (locks, path) = config_with("link-to-no-file", "width = 80\n");
    let backup = path.with_file_name("config.toml~~");
    symlink(path.with_file_name("gone"), &backup).unwrap();
    assert_eq!(
        super::left_backup(&path),
        None,
        "a link to no file is no backup"
    );
    assert!(
        left_backups(&locks, &path).is_empty(),
        "the start and doctor name no backup"
    );
    super::super::UserConfig::update(&locks, &path, |u| u.music = Some(false)).unwrap();
    assert!(
        fs::symlink_metadata(&backup).is_err(),
        "the save removed the link"
    );
}

/// Takes the right to search a folder while it lives, and gives it back at its end, also when the
/// test fails.
struct Closed(PathBuf);

impl Drop for Closed {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&self.0, Permissions::from_mode(0o755));
    }
}

// FAIL-6, WRITE-26: a look at `name~~` that fails other than at no file is no backup that waits:
// in a folder that zendo cannot search, the read of a settings file fails with the error of the
// system, and the start and doctor name no left backup.
#[test]
fn a_folder_that_cannot_be_searched_shows_no_backup() {
    use std::io::ErrorKind;
    use std::os::unix::fs::PermissionsExt;
    let leftover = test_folder::temp("zendo-change-unsearchable").join("closed");
    let _ = fs::set_permissions(&leftover, Permissions::from_mode(0o755));
    let (locks, path) = config_with("unsearchable", "");
    let closed = path.with_file_name("closed");
    fs::create_dir_all(&closed).unwrap();
    let file = closed.join("a.toml");
    fs::write(&file, "a = 1\n").unwrap();
    let held = atomic::lock(&locks, &file).unwrap();
    fs::set_permissions(&closed, Permissions::from_mode(0o600)).unwrap();
    let _closed = Closed(closed);
    let read = held.read().map_err(|e| e.kind());
    assert_eq!(
        read,
        Err(ErrorKind::PermissionDenied),
        "the error of the system"
    );
    drop(held);
    assert_eq!(super::left_backup(&file), None, "no backup is named");
}
