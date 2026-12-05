use super::*;
use std::io::Write;
use std::path::PathBuf;

/// A folder of its own for a test; an earlier run of the test leaves nothing.
fn dir(name: &str) -> PathBuf {
    let d = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-atomic-{name}-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The names of the files in `d`.
fn names(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

// FAIL-2: a write that stops after half of the new content leaves the file as it was, and no
// temporary file stays.
#[test]
fn a_failed_write_keeps_the_file() {
    let d = dir("half");
    let file = d.join("config.toml");
    std::fs::write(&file, "sound = true\nmusic = true\n").unwrap();
    let err = write_with(&file, |f| {
        f.write_all(b"sound = fa")?;
        Err(io::Error::other("the disk is full"))
    });
    assert!(err.is_err(), "the error comes back");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "sound = true\nmusic = true\n");
    assert_eq!(names(&d), ["config.toml"], "no temporary file stays");
    let _ = std::fs::remove_dir_all(&d);
}

// FAIL-2: a write puts the whole new content in place, also for a new file, and leaves no
// temporary file.
#[test]
fn a_write_puts_the_whole_content_in_place() {
    let d = dir("whole");
    let file = d.join("note.md");
    write(&file, "# New\n").unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "# New\n");
    write(&file, "# Second\n\nmore\n").unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "# Second\n\nmore\n");
    assert_eq!(names(&d), ["note.md"]);
    let _ = std::fs::remove_dir_all(&d);
}

// FAIL-2, FAIL-3: a config that is a link into a dotfiles repository stays a link; the file that
// the link names gets the content.
#[cfg(unix)]
#[test]
fn a_link_stays_a_link() {
    let d = dir("link");
    std::fs::create_dir_all(d.join("dotfiles")).unwrap();
    std::fs::write(d.join("dotfiles/config.toml"), "old\n").unwrap();
    std::os::unix::fs::symlink("dotfiles/config.toml", d.join("config.toml")).unwrap();
    write(&d.join("config.toml"), "new\n").unwrap();
    assert!(std::fs::symlink_metadata(d.join("config.toml")).unwrap().file_type().is_symlink(), "the link stays");
    assert_eq!(std::fs::read_to_string(d.join("dotfiles/config.toml")).unwrap(), "new\n");
    assert_eq!(names(&d.join("dotfiles")), ["config.toml"], "no temporary file beside the target");
    let _ = std::fs::remove_dir_all(&d);
}

// FAIL-3: the file keeps its permissions.
#[cfg(unix)]
#[test]
fn the_file_keeps_its_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let d = dir("mode");
    let file = d.join("secret.toml");
    std::fs::write(&file, "token = 1\n").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    write(&file, "token = 2\n").unwrap();
    assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
    let _ = std::fs::remove_dir_all(&d);
}

// FAIL-2: a write to a folder that does not exist fails and makes nothing.
#[test]
fn a_write_to_a_missing_folder_fails() {
    let d = dir("missing");
    assert!(write(&d.join("no/such/file.md"), "x").is_err());
    assert_eq!(names(&d), Vec::<String>::new());
    let _ = std::fs::remove_dir_all(&d);
}

/// The bytes of `path`.
fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

/// A disk that puts half of the content into `target` and then fails, `times` times.
fn stops_halfway(target: &Path, times: usize) -> impl Fn(&Path, &[u8], Option<u32>) -> io::Result<()> {
    let (target, left) = (target.to_owned(), std::sync::atomic::AtomicUsize::new(times));
    move |path: &Path, content: &[u8], mode: Option<u32>| {
        let stops = path == target && left.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |left| left.checked_sub(1)).is_ok();
        if !stops {
            return put_synced(path, content, mode);
        }
        put_synced(path, &content[..content.len() / 2], mode)?;
        Err(io::Error::other("the disk is full"))
    }
}

/// `path` with "one", and a write of "two-two" over it on a disk whose writes of `target` stop
/// halfway `times` times.
fn write_on_a_full_disk(path: &Path, target: &Path, times: usize) -> io::Result<()> {
    std::fs::write(path, "one").unwrap();
    let locked = lock(path).unwrap();
    let old = locked.read().unwrap();
    locked.write_with(old.as_deref(), b"two-two", &stops_halfway(target, times))
}

#[cfg(unix)]
#[test]
fn a_write_keeps_the_identity_of_the_file() {
    // WRITE-5, WRITE-8: the file is written in place: a second hard link shows the new content,
    // the permissions stay, and no backup stays.
    use std::os::unix::fs::PermissionsExt;
    let d = dir("identity");
    let (file, link) = (d.join("note.md"), d.join("link.md"));
    std::fs::write(&file, "old\n").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    std::fs::hard_link(&file, &link).unwrap();
    in_place(&file, "new\n").unwrap();
    assert_eq!(read(&link), "new\n", "the second link shows the new content");
    assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(names(&d), ["link.md", "note.md"], "no backup stays");
    in_place(&d.join("new.md"), "first\n").unwrap();
    assert_eq!(read(&d.join("new.md")), "first\n", "a new file takes the write");
}

#[cfg(unix)]
#[test]
fn the_backup_has_the_permissions_of_the_file() {
    // WRITE-5, WRITE-8: while the file changes, its backup holds the old content, with the
    // permissions of the file: none for others.
    use std::os::unix::fs::PermissionsExt;
    let d = dir("backup-mode");
    let file = d.join("secret.md");
    std::fs::write(&file, "old").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o640)).unwrap();
    let seen = std::sync::Mutex::new(None);
    let look = |path: &Path, content: &[u8], mode: Option<u32>| {
        if path == file {
            let backup = backup_of(&file);
            *seen.lock().unwrap() = Some((read(&backup), std::fs::metadata(&backup).unwrap().permissions().mode() & 0o777));
        }
        put_synced(path, content, mode)
    };
    let locked = lock(&file).unwrap();
    locked.write_with(Some(b"old"), b"new", &look).unwrap();
    assert_eq!(seen.lock().unwrap().clone(), Some(("old".to_string(), 0o640)));
    assert_eq!((read(&file), names(&d)), ("new".to_string(), vec!["secret.md".to_string()]));
}

#[test]
fn a_failed_write_restores_the_file() {
    // WRITE-6, FAIL-2: a write that stops after half of the new content leaves the old content,
    // and no backup.
    let d = dir("restore");
    let file = d.join("note.md");
    assert!(write_on_a_full_disk(&file, &file, 1).is_err());
    assert_eq!(read(&file), "one");
    assert_eq!(names(&d), ["note.md"], "no backup stays");
    // A new file that a write stopped in goes again.
    let new = d.join("new.md");
    let locked = lock(&new).unwrap();
    assert_eq!(locked.read().unwrap(), None, "a file that the lock made holds nothing");
    assert!(locked.write_with(None, b"first", &stops_halfway(&new, 1)).is_err());
    assert_eq!(names(&d), ["note.md"], "the new file goes");
}

#[test]
fn a_file_that_cannot_be_put_back_keeps_its_backup() {
    // FAIL-7, WRITE-26: the write and the restore both stop. The backup holds the old content,
    // and no write goes over it.
    let d = dir("keep-backup");
    let file = d.join("note.md");
    assert!(write_on_a_full_disk(&file, &file, 2).is_err());
    assert_eq!(read(&backup_of(&file)), "one");
    let error = in_place(&file, "three").unwrap_err().to_string();
    assert!(error.contains("note.md~"), "FAIL-6, the failure names the backup: {error}");
    assert_eq!(read(&backup_of(&file)), "one", "the backup keeps the old content");
}

#[test]
fn a_backup_that_waits_stops_the_write() {
    // WRITE-26, WRITE-30: a backup that this write did not make is not written over, not
    // removed, and the file does not change.
    let d = dir("waiting-backup");
    let file = d.join("note.md");
    std::fs::write(&file, "one").unwrap();
    std::fs::write(backup_of(&file), "theirs").unwrap();
    assert!(in_place(&file, "two").is_err());
    assert_eq!((read(&file), read(&backup_of(&file))), ("one".to_string(), "theirs".to_string()));
}

#[test]
fn a_backup_that_stops_halfway_goes() {
    // WRITE-8, WRITE-30: a part of a backup is no version. The file is not touched, and the
    // next write is not refused.
    let d = dir("half-backup");
    let file = d.join("note.md");
    assert!(write_on_a_full_disk(&file, &backup_of(&file), 1).is_err());
    assert_eq!(names(&d), ["note.md"]);
    assert_eq!(read(&file), "one");
    in_place(&file, "two").unwrap();
    assert_eq!(read(&file), "two");
}

#[cfg(unix)]
#[test]
fn a_write_in_a_folder_that_takes_no_backup_fails() {
    // FAIL-2, WRITE-6: the backup cannot be made in a folder that is read only. The write fails,
    // and the file keeps its content.
    use std::os::unix::fs::PermissionsExt;
    let d = dir("read-only");
    let file = d.join("note.md");
    std::fs::write(&file, "one").unwrap();
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o555)).unwrap();
    let written = in_place(&file, "two");
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(written.is_err(), "the write went without a backup");
    assert_eq!((read(&file), names(&d)), ("one".to_string(), vec!["note.md".to_string()]));
}

#[test]
fn the_lock_keeps_a_second_writer_out() {
    // WRITE-17: while a second zendo holds the lock of the file, the write waits; it goes when
    // the lock goes, and a lock that is held too long fails the write, which changes nothing.
    let d = dir("lock");
    let file = d.join("note.md");
    std::fs::write(&file, "one").unwrap();
    let held = File::open(&file).unwrap();
    held.lock().unwrap();
    let (path, waited) = (file.clone(), std::time::Instant::now());
    let writer = std::thread::spawn(move || in_place(&path, "two"));
    std::thread::sleep(std::time::Duration::from_millis(150));
    assert!(!writer.is_finished(), "the write did not wait for the lock");
    assert_eq!(read(&file), "one");
    drop(held);
    writer.join().unwrap().unwrap();
    assert!(waited.elapsed() >= std::time::Duration::from_millis(150));
    assert_eq!(read(&file), "two");

    let held = File::open(&file).unwrap();
    held.lock().unwrap();
    let error = in_place(&file, "three").unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::WouldBlock, "{error}");
    assert_eq!(read(&file), "two");
}
