//! The watch of the folders of the documents, on real folders, each test in a folder of its own.
use super::*;
use std::time::{Duration, Instant};

fn folder(name: &str) -> PathBuf {
    let dir = crate::runtime::test_folder::temp(&format!("zendo-folder-watch-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The watch must have started before a test changes the folder.
fn watching(dir: &Path) -> FolderWatch {
    let mut watch = FolderWatch::default();
    watch.follow(&[dir.to_path_buf()]);
    assert!(watch.is_on(), "the watch of the folder starts");
    watch
}

// WRITE-16: a file that another program replaces by a rename is a change that the watch of its
// folder sees at once.
#[test]
fn a_rename_that_replaces_a_file_wakes_the_look() {
    let dir = folder("rename");
    std::fs::write(dir.join("a.md"), "one\n").unwrap();
    std::fs::write(dir.join("new"), "two\n").unwrap();
    let mut watch = watching(&dir);
    std::fs::rename(dir.join("new"), dir.join("a.md")).unwrap();
    assert!(watch.wait(Duration::from_secs(5)), "the rename woke the look");
    assert!(!watch.wait(Duration::from_millis(300)), "one change wakes it once");
}

// WRITE-24: the backup of zendo and a hidden file of a write are no change of the folder.
#[test]
fn a_backup_wakes_nothing() {
    let dir = folder("backup");
    std::fs::write(dir.join("a.md"), "one\n").unwrap();
    let mut watch = watching(&dir);
    std::fs::write(dir.join("a.md~~"), "one\n").unwrap();
    std::fs::write(dir.join(".a.md.zendo-1-1.tmp"), "one\n").unwrap();
    std::fs::remove_file(dir.join("a.md~~")).unwrap();
    assert!(!watch.wait(Duration::from_millis(500)));
}

// WRITE-25: with no folder that can be watched, the look keeps its interval.
#[test]
fn with_no_watch_the_look_keeps_its_interval() {
    let dir = folder("none");
    let mut watch = FolderWatch::default();
    watch.follow(&[dir.join("not there")]);
    let start = std::time::Instant::now();
    assert!(!watch.wait(Duration::from_millis(200)));
    assert!(start.elapsed() >= Duration::from_millis(200), "the poll waits its interval");
}

/// Writes the file `path` each `every` for `long`, in a thread of its own; the thread gives the
/// time after its last write.
fn writes(path: PathBuf, every: Duration, long: Duration) -> std::thread::JoinHandle<Instant> {
    std::thread::spawn(move || {
        let (end, mut last) = (Instant::now() + long, Instant::now());
        while Instant::now() < end {
            std::fs::write(&path, "x").unwrap();
            last = Instant::now();
            std::thread::sleep(every);
        }
        last
    })
}

/// The tries of a scenario whose writes a loaded machine can break (`keeps_the_rule`).
const TRIES: usize = 5;

/// The look woke `woke` by the rule of its wake: the quiet time after the last change that it
/// heard, or the cap after the first one (S75-1). The rule holds on a loaded machine too; there a
/// thread that the machine stops longer than the quiet time makes a quiet among writes that come
/// each 20 ms, and the look rightly wakes in it: a scenario that meets such a quiet runs again in a
/// new folder.
fn keeps_the_rule(watch: &FolderWatch, woke: Instant) {
    let (first, last) = (watch.heard[0], watch.heard[watch.heard.len() - 1]);
    assert!(woke >= last + QUIET || woke >= first + CAP, "the look woke {:?} after the last change that it heard, {:?} after the first", woke - last, woke - first);
}

/// A burst of writes for 400 ms in the new folder `dir`: true when the look woke once, after the
/// last write; false when the machine made a quiet in the burst (`keeps_the_rule`).
fn a_burst_in(dir: &Path) -> bool {
    std::fs::create_dir_all(dir).unwrap();
    let mut watch = watching(dir);
    let burst = writes(dir.join("a.md"), Duration::from_millis(20), Duration::from_millis(400));
    assert!(watch.wait(Duration::from_secs(5)));
    let woke = Instant::now();
    keeps_the_rule(&watch, woke);
    let last = burst.join().unwrap();
    woke >= last && !watch.wait(Duration::from_millis(300))
}

/// Writes each 20 ms for 3 s in the new folder `dir`: true when the look woke at its cap, at least
/// 800 ms after the first change that it heard and within 2 s; false when the machine made a quiet
/// in the writes (`keeps_the_rule`). The look woke by its cap when it heard a change within the
/// quiet time before the wake. A loaded machine only makes the time to the wake longer.
fn a_busy_folder_in(dir: &Path) -> bool {
    std::fs::create_dir_all(dir).unwrap();
    let mut watch = watching(dir);
    let start = Instant::now();
    let busy = writes(dir.join("b.md"), Duration::from_millis(20), Duration::from_secs(3));
    assert!(watch.wait(Duration::from_secs(5)));
    let (woke, took) = (Instant::now(), start.elapsed());
    keeps_the_rule(&watch, woke);
    busy.join().unwrap();
    let (first, last) = (watch.heard[0], watch.heard[watch.heard.len() - 1]);
    let capped = woke < last + QUIET;
    assert!(!capped || woke >= first + Duration::from_millis(800), "a busy folder wakes the look at its cap, not before: {:?}", woke - first);
    assert!(!capped || took < Duration::from_millis(2000), "a busy folder wakes the look within its cap: {took:?}");
    capped
}

// WRITE-16 (S75-1): a burst of changes wakes the look once, when the folder is quiet; a folder
// that changes all the time wakes it at most about once a second.
#[test]
fn a_burst_wakes_the_look_once_when_it_ends() {
    let dir = folder("burst");
    assert!((0..TRIES).any(|n| a_burst_in(&dir.join(format!("burst-{n}")))), "the look waits for the end of the burst, and wakes once");
    assert!((0..TRIES).any(|n| a_busy_folder_in(&dir.join(format!("busy-{n}")))), "a busy folder wakes the look at its cap");
}

// WRITE-16 (S75-2): a folder that was not there when the watch started is watched when it comes;
// a folder that was removed and made again is watched again.
#[test]
fn a_folder_that_comes_later_is_watched() {
    let dir = folder("later");
    let notes = dir.join("notes");
    let mut watch = FolderWatch::default();
    let both = [dir.clone(), notes.clone()];
    watch.follow(&both);
    std::fs::create_dir_all(&notes).unwrap();
    assert!(watch.wait(Duration::from_secs(5)), "the folder beside it is watched");
    watch.follow(&both);
    std::fs::write(notes.join("a.md"), "one\n").unwrap();
    assert!(watch.wait(Duration::from_secs(5)), "the new folder is watched");
    watch.follow(std::slice::from_ref(&notes));
    std::fs::remove_dir_all(&notes).unwrap();
    watch.wait(Duration::from_millis(500));
    std::fs::create_dir_all(&notes).unwrap();
    watch.follow(std::slice::from_ref(&notes));
    std::fs::write(notes.join("b.md"), "two\n").unwrap();
    assert!(watch.wait(Duration::from_secs(5)), "the folder made again is watched again");
}

// WRITE-16 (S75-3): a hidden document is watched; only the temporary file of a write of zendo and
// its backup wake nothing.
#[test]
fn a_hidden_document_wakes_the_look() {
    let dir = folder("hidden");
    let mut watch = watching(&dir);
    std::fs::write(dir.join(".env"), "A=1\n").unwrap();
    assert!(watch.wait(Duration::from_secs(5)));
}

/// A write in place in the new folder `dir` with pauses of 60 ms: true when the look woke after
/// the write ended; false when the machine made a quiet in the write (`keeps_the_rule`).
fn a_slow_write_in(dir: &Path) -> bool {
    use std::io::Write;
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("a.md"), "one\n").unwrap();
    let mut watch = watching(dir);
    let writer = std::thread::spawn({
        let path = dir.join("a.md");
        move || {
            let mut file = std::fs::OpenOptions::new().write(true).truncate(true).open(&path).unwrap();
            for part in ["half ", "and ", "whole\n"] {
                std::thread::sleep(Duration::from_millis(60));
                file.write_all(part.as_bytes()).unwrap();
            }
            std::thread::sleep(Duration::from_millis(60));
            drop(file);
            Instant::now()
        }
    });
    assert!(watch.wait(Duration::from_secs(5)));
    let woke = Instant::now();
    keeps_the_rule(&watch, woke);
    woke >= writer.join().unwrap()
}

// WRITE-11 (S75-5): a write in place that takes long, with pauses shorter than the quiet time,
// wakes the look after it ends: the look reads no file halfway.
#[test]
fn a_slow_write_wakes_the_look_after_it_ends() {
    let dir = folder("slow");
    assert!((0..TRIES).any(|n| a_slow_write_in(&dir.join(n.to_string()))), "the look waits for the end of the write");
}

// WRITE-16 (S75-6, M3): a read wakes nothing.
#[test]
fn a_read_wakes_nothing() {
    let dir = folder("read");
    std::fs::write(dir.join("a.md"), "one\n").unwrap();
    let mut watch = watching(&dir);
    assert_eq!(std::fs::read_to_string(dir.join("a.md")).unwrap(), "one\n");
    assert!(!watch.wait(Duration::from_millis(400)));
}

// WRITE-16, MSG-7 (S75-6, M5): a watcher that lost events, or that names no path, may have seen
// a change: it counts; a read and the backup of zendo do not.
#[test]
fn lost_events_count_as_a_change() {
    use notify::event::{AccessKind, AccessMode, Flag, ModifyKind};
    use notify::{Event, EventKind};
    let at = |name: &str| PathBuf::from("/d").join(name);
    assert!(changes(Ok(Event::new(EventKind::Other).set_flag(Flag::Rescan))));
    assert!(changes(Ok(Event::new(EventKind::Modify(ModifyKind::Any)))));
    assert!(changes(Err(notify::Error::generic("the queue is full"))));
    assert!(changes(Ok(Event::new(EventKind::Access(AccessKind::Close(AccessMode::Write))).add_path(at("a.md")))), "the end of a write");
    assert!(!changes(Ok(Event::new(EventKind::Access(AccessKind::Read)).add_path(at("a.md")))));
    assert!(!changes(Ok(Event::new(EventKind::Modify(ModifyKind::Any)).add_path(at("a.md~~")))));
    assert!(!changes(Ok(Event::new(EventKind::Modify(ModifyKind::Any)).add_path(at(".a.md.zendo-1-2.tmp")))));
}

// FAIL-1 (S75-7): a folder that is there and cannot be watched gives its reason once.
#[test]
fn a_watch_that_does_not_start_is_told_once() {
    use std::os::unix::fs::PermissionsExt;
    let dir = folder("refused");
    let shut = dir.join("shut");
    std::fs::create_dir_all(&shut).unwrap();
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o000)).unwrap();
    let mut watch = FolderWatch::default();
    watch.follow(std::slice::from_ref(&shut));
    let told = watch.failure();
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(told.is_some_and(|why| !why.is_empty()), "the reason");
    watch.follow(std::slice::from_ref(&shut));
    assert!(watch.failure().is_none(), "once");
}

// WRITE-16 (S75-8): a watched folder that is renamed away is gone for the watch: the new folder
// at its path is watched, and the moved folder wakes nothing.
#[test]
fn a_folder_renamed_away_is_watched_again_at_its_path() {
    let dir = folder("renamed");
    let notes = dir.join("notes");
    std::fs::create_dir_all(&notes).unwrap();
    let mut watch = FolderWatch::default();
    watch.follow(std::slice::from_ref(&notes));
    assert!(watch.is_on());
    std::fs::rename(&notes, dir.join("notes.old")).unwrap();
    std::fs::create_dir_all(&notes).unwrap();
    watch.wait(Duration::from_millis(500));
    watch.follow(std::slice::from_ref(&notes));
    std::fs::write(notes.join("a.md"), "one\n").unwrap();
    assert!(watch.wait(Duration::from_secs(5)), "the new folder at the path is watched");
    std::fs::write(dir.join("notes.old").join("b.md"), "two\n").unwrap();
    assert!(!watch.wait(Duration::from_millis(1500)), "the moved folder wakes nothing");
}

// WRITE-16 (S75-10, X4): a watcher whose thread ended is started again at the next follow: the
// look does not spin, and a change wakes it.
#[test]
fn a_watcher_whose_thread_ended_starts_again() {
    let dir = folder("ended");
    let mut watch = watching(&dir);
    let (_, closed) = channel();
    let idle = notify::recommended_watcher(|_: notify::Result<notify::Event>| {}).unwrap();
    watch.on = Some((idle, closed));
    assert!(!watch.wait(Duration::from_millis(200)));
    watch.follow(std::slice::from_ref(&dir));
    let start = std::time::Instant::now();
    assert!(!watch.wait(Duration::from_millis(300)), "no change");
    assert!(start.elapsed() >= Duration::from_millis(300), "the look waits, it does not spin: {:?}", start.elapsed());
    std::fs::write(dir.join("a.md"), "one\n").unwrap();
    assert!(watch.wait(Duration::from_secs(5)), "the new watcher sees the change");
}

// FAIL-1 (S75-10, X5): a folder that is not there yet, as the notes folder of a new repository,
// is no failure of the watch.
#[test]
fn a_folder_that_is_not_there_is_no_failure() {
    let dir = folder("absent");
    let mut watch = FolderWatch::default();
    watch.follow(&[dir.join("notes"), dir.clone()]);
    assert_eq!(watch.failure(), None);
}

// FAIL-1, FAIL-6 (S75-7): the failure names the folder once, in a readable form, and says whether
// it is the notes folder or the folder of the open document.
#[test]
fn the_failure_names_the_folder_once() {
    use std::os::unix::fs::PermissionsExt;
    let dir = folder("named");
    let shut = dir.join("shut");
    std::fs::create_dir_all(&shut).unwrap();
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o000)).unwrap();
    let mut open = FolderWatch::default();
    open.follow(&[dir.clone(), shut.clone()]);
    let mut notes = FolderWatch::default();
    notes.follow(std::slice::from_ref(&shut));
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o755)).unwrap();
    let (open, notes) = (open.failure().unwrap_or_default(), notes.failure().unwrap_or_default());
    let path = shut.display().to_string();
    assert!(open.starts_with(&format!("the folder of the open document {path} (")) && open.matches(&path).count() == 1, "{open}");
    assert!(notes.starts_with(&format!("the notes folder {path} (")) && notes.matches(&path).count() == 1, "{notes}");
}

/// The wakes of the look in `long`, while `path` is written each `every`.
fn wakes_while_written(dir: &Path, every: Duration, long: Duration) -> usize {
    let mut watch = watching(dir);
    let writer = writes(dir.join("a.md"), every, long);
    let end = std::time::Instant::now() + long;
    let mut wakes = 0;
    while std::time::Instant::now() < end {
        wakes += usize::from(watch.wait(end.saturating_duration_since(std::time::Instant::now())));
    }
    writer.join().unwrap();
    wakes
}

// WRITE-16 (S75-11): a writer whose pauses are longer than the quiet time wakes the look about
// once a second, not at each write; a single change after a quiet second still wakes it at once.
#[test]
fn a_writer_with_pauses_wakes_the_look_about_once_a_second() {
    let dir = folder("pauses");
    for every in [150, 400] {
        let wakes = wakes_while_written(&dir, Duration::from_millis(every), Duration::from_secs(4));
        assert!((2..=5).contains(&wakes), "a write each {every} ms for 4 s: {wakes} wakes");
    }
    let mut watch = watching(&dir);
    std::fs::write(dir.join("b.md"), "zero\n").unwrap();
    assert!(watch.wait(Duration::from_secs(5)));
    std::thread::sleep(Duration::from_millis(1100));
    let start = std::time::Instant::now();
    std::fs::write(dir.join("b.md"), "one\n").unwrap();
    assert!(watch.wait(Duration::from_secs(5)));
    assert!(start.elapsed() < Duration::from_millis(400), "a single change shows at once: {:?}", start.elapsed());
}

// WRITE-16 (S75-13): a watcher whose thread ended with a change in its channel, right after a
// wake: the wait does not spin through the gap; the next follow starts a new watcher.
#[test]
fn a_watcher_that_ends_in_the_gap_does_not_spin() {
    let dir = folder("ended-gap");
    let mut watch = watching(&dir);
    let (tell, closed) = channel();
    tell.send(Told::Change).unwrap();
    drop(tell);
    let idle = notify::recommended_watcher(|_: notify::Result<notify::Event>| {}).unwrap();
    (watch.on, watch.woke) = (Some((idle, closed)), Some(std::time::Instant::now()));
    let start = std::time::Instant::now();
    assert!(watch.wait(Duration::from_secs(2)), "the change in the channel");
    assert!(start.elapsed() < Duration::from_millis(500), "no busy wait for the gap: {:?}", start.elapsed());
    assert!(watch.on.is_none(), "the watcher is started again at the next follow");
}
