use super::{io, meet_halfway, update};
use std::fs;
use std::path::PathBuf;
use zendo_test_support::test_folder;

/// A clean folder of the test `name`, with its lock folder: what an interrupted run left goes first.
fn fresh(name: &str) -> (PathBuf, PathBuf) {
    let dir = test_folder::temp(&format!("zendo-update-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    (dir.join("locks"), dir.join("config.toml"))
}

fn add(line: &'static str) -> impl FnOnce(Option<&[u8]>) -> Result<Option<Vec<u8>>, String> {
    move |old| Ok(Some([old.unwrap_or_default(), line.as_bytes()].concat()))
}

// WRITE-17, FAIL-3, A3R-1: the edit starts from the text that is there under the lock: a second
// zendo halfway through its write in place leaves its half in the file, and the edit waits for
// the whole text, so that no setting of the file is lost.
#[test]
fn an_update_waits_for_a_write_halfway() {
    let (locks, path) = fresh("halfway");
    fs::write(&path, "# mine\nwidth = 80\nsound = true\n").unwrap();
    let theirs = b"# mine\nwidth = 80\nsound = false\n";
    let result = meet_halfway(&locks, &path, Some(b"# mine\n"), theirs, || {
        update(&locks, &path, add("music = false\n"))
    });
    assert!(matches!(result, Ok(Ok(()))), "{result:?}");
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "# mine\nwidth = 80\nsound = false\nmusic = false\n"
    );
    assert!(!super::super::backup_of(&path).exists(), "no backup stays");
}

// WRITE-17, A3R-1: the second zendo lets its lock go when the writer met the lock, not after a
// time: a reader with two tries of the lock, one pause between them, reads the whole text on any
// machine, however slow or busy.
#[test]
fn the_second_zendo_lets_go_when_the_writer_waits() {
    let (locks, path) = fresh("lets-go");
    fs::write(&path, "sound = true\n").unwrap();
    let (read, held) = meet_halfway(&locks, &path, Some(b"sou"), b"sound = false\n", || {
        super::super::read_within(&locks, &path, 2)
    });
    assert_eq!(
        read.map_err(|e| e.to_string()),
        Ok(b"sound = false\n".to_vec())
    );
    assert!(!held, "the lock was free at the second try");
}

// WRITE-17, A3R-1: two changes of one file at one time: both stay.
#[test]
fn two_updates_at_one_time_keep_both_changes() {
    let (locks, path) = fresh("both");
    fs::write(&path, "sound = true\n").unwrap();
    let result = meet_halfway(&locks, &path, None, b"sound = false\n", || {
        update(&locks, &path, add("music = false\n"))
    });
    assert!(matches!(result, Ok(Ok(()))), "{result:?}");
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "sound = false\nmusic = false\n"
    );
}

// WRITE-17: an edit that fails, or that gives no new text, does not write; a file that is not
// there is none for the edit.
#[test]
fn an_update_writes_only_a_new_text() {
    let (locks, path) = fresh("refused");
    let refused = update(&locks, &path, |old| {
        assert_eq!(old, None, "no file: no bytes");
        Err::<Option<Vec<u8>>, _>("no")
    });
    assert!(matches!(refused, Ok(Err("no"))), "{refused:?}");
    assert!(!path.exists(), "a refused edit makes no file");
    fs::write(&path, "a = 1\n").unwrap();
    assert!(matches!(
        update(&locks, &path, |_| Ok::<_, ()>(None)),
        Ok(Ok(()))
    ));
    assert_eq!(fs::read_to_string(&path).unwrap(), "a = 1\n");
}

// WRITE-26: a backup that waits stops the change before the edit runs.
#[test]
fn an_update_does_not_edit_while_a_backup_waits() {
    let (locks, path) = fresh("waits");
    fs::write(&path, "a = 1\n").unwrap();
    fs::write(super::super::backup_of(&path), "a = 0\n").unwrap();
    let result = update(&locks, &path, |_| -> Result<Option<Vec<u8>>, ()> {
        panic!("no edit while a backup waits")
    });
    assert_eq!(
        result.map(drop).unwrap_err().kind(),
        io::ErrorKind::AlreadyExists
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "a = 1\n");
}
