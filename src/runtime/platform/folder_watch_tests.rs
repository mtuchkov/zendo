//! The watch of the folders of the documents, on real folders, each test in a folder of its own.
use super::{
    CAP, Ended, FolderWatch, GAP, Heard, Path, PathBuf, QUIET, Told, changes, channel, refuse,
    told_of, wake,
};
use std::collections::VecDeque;
use std::fs::{OpenOptions, Permissions};
use std::os::unix::fs::symlink;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use std::{fs, slice, thread};
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits::{WITHIN, wait_until};
use zendo_test_support::testing::{over, within_three_runs_now};

fn folder(name: &str) -> PathBuf {
    let dir = test_folder::temp(&format!("zendo-folder-watch-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The watch must have started before a test changes the folder.
fn watching(dir: &Path) -> FolderWatch {
    let mut watch = FolderWatch::default();
    watch.follow(&[dir.to_path_buf()]);
    assert!(watch.is_on(), "the watch of the folder starts");
    settled(&mut watch, dir);
    watch
}

/// Waits until the watch heard a change that the test made in `dir` after the watch started: the
/// FSEvents of macOS also tell the changes from just before a watch starts, which would wake the
/// look later in the test. Each call writes a file of its own, `settle-<n>.md`, which stays: a
/// change of an earlier one, told again, is no change of this one.
fn settled(watch: &mut FolderWatch, dir: &Path) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let mark = dir.join(format!(
        "settle-{}.md",
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(&mark, "settle\n").unwrap();
    let end = Instant::now() + WITHIN;
    while !watch.heard_paths.contains(&mark) {
        assert!(
            Instant::now() < end,
            "not within {WITHIN:?}: the watch hears {}",
            mark.display()
        );
        watch.wait(end.saturating_duration_since(Instant::now()));
    }
}

/// No change woke the look since its last wake, but for the ones that the test made: the test
/// writes `marker` in a watched folder, and the next wake hears it and nothing else. The watcher
/// tells the events of a folder in their order, so a change before the marker would wake the
/// look first, or with it.
fn nothing_before(watch: &mut FolderWatch, marker: &Path) {
    assert!(
        quiet_before(watch, marker),
        "a change before the marker woke the look: {:?}",
        watch.heard_paths
    );
}

/// As `nothing_before`: true when the next wake heard the marker and nothing else.
fn quiet_before(watch: &mut FolderWatch, marker: &Path) -> bool {
    fs::write(marker, "marker\n").unwrap();
    assert!(
        watch.wait(WITHIN),
        "not within {WITHIN:?}: the marker wakes the look"
    );
    watch.heard_paths.iter().any(|path| path == marker)
        && watch.heard_paths.iter().all(|path| path == marker)
}

/// Waits until the watch heard that a watched folder went: its watcher ends, and the next follow
/// watches the folder at its path again.
fn gone(watch: &mut FolderWatch) {
    wait_until("the watch hears that the folder went", || {
        watch.wait(Duration::from_millis(100));
        watch.on.is_none()
    });
}

// WRITE-16: a file that another program replaces by a rename is a change that the watch of its
// folder sees at once.
#[test]
fn a_rename_that_replaces_a_file_wakes_the_look() {
    let dir = folder("rename");
    fs::write(dir.join("a.md"), "one\n").unwrap();
    fs::write(dir.join("new"), "two\n").unwrap();
    let mut watch = watching(&dir);
    fs::rename(dir.join("new"), dir.join("a.md")).unwrap();
    assert!(watch.wait(WITHIN), "the rename woke the look");
    // One change wakes it once.
    nothing_before(&mut watch, &dir.join("z.md"));
}

// WRITE-24: the backup of zendo and a hidden file of a write are no change of the folder.
#[test]
fn a_backup_wakes_nothing() {
    let dir = folder("backup");
    fs::write(dir.join("a.md"), "one\n").unwrap();
    let mut watch = watching(&dir);
    fs::write(dir.join("a.md~~"), "one\n").unwrap();
    fs::write(dir.join(".a.md.zendo-1-1.tmp"), "one\n").unwrap();
    fs::remove_file(dir.join("a.md~~")).unwrap();
    nothing_before(&mut watch, &dir.join("z.md"));
}

// WRITE-25: with no folder that can be watched, the look keeps its interval.
#[test]
fn with_no_watch_the_look_keeps_its_interval() {
    let dir = folder("none");
    let mut watch = FolderWatch::default();
    watch.follow(&[dir.join("not there")]);
    let start = Instant::now();
    assert!(!watch.wait(Duration::from_millis(200)));
    assert!(
        start.elapsed() >= Duration::from_millis(200),
        "the poll waits its interval"
    );
}

/// Writes the file `path` each `every` for `long`, in a thread of its own; the thread gives the
/// time after its last write.
fn writes(path: PathBuf, every: Duration, long: Duration) -> JoinHandle<Instant> {
    thread::spawn(move || {
        let (end, mut last) = (Instant::now() + long, Instant::now());
        while Instant::now() < end {
            fs::write(&path, "x").unwrap();
            last = Instant::now();
            thread::sleep(every);
        }
        last
    })
}

/// The look woke `woke` by the rule of its wake: the quiet time after the last change that it
/// heard, or the cap after the first one (S75-1). The rule holds on a loaded machine too, also when
/// the machine stops a writer longer than the quiet time and the look rightly wakes in that quiet.
fn keeps_the_rule(watch: &FolderWatch, woke: Instant) {
    let (first, last) = (watch.heard[0], watch.heard[watch.heard.len() - 1]);
    assert!(
        woke >= last + QUIET || woke >= first + CAP,
        "the look woke {:?} after the last change that it heard, {:?} after the first",
        woke - last,
        woke - first
    );
}

/// The changes that a script of a test tells, and its clock: each change at its time, with no
/// thread and no wait, so that the rule of the wake is checked on an idle and a busy machine alike.
struct Script {
    now: Instant,
    changes: VecDeque<Instant>,
}

impl Script {
    /// A change each `every` for `long` from now.
    fn every(every: Duration, long: Duration) -> Script {
        let now = Instant::now();
        let changes = (0..)
            .map(|n| now + every * n)
            .take_while(|at| *at < now + long)
            .collect();
        Script { now, changes }
    }
}

impl Heard for Script {
    fn now(&self) -> Instant {
        self.now
    }

    fn next(&mut self, until: Instant) -> Result<Option<Told>, Ended> {
        match self.changes.front().copied() {
            Some(at) if at <= until => {
                self.changes.pop_front();
                self.now = self.now.max(at);
                Ok(Some(Told::Change { paths: Vec::new() }))
            }
            _ => {
                self.now = until;
                Ok(None)
            }
        }
    }
}

// WRITE-16 (S75-1): a burst of changes wakes the look once, the quiet time after its last change.
#[test]
fn a_burst_wakes_the_look_once_when_it_ends() {
    let mut script = Script::every(Duration::from_millis(20), Duration::from_millis(400));
    let last = *script.changes.back().unwrap();
    let woke = wake(&mut script, WITHIN, None)
        .unwrap()
        .expect("the burst wakes the look");
    assert_eq!(
        (woke.all.len(), woke.at),
        (20, last + QUIET),
        "one wake hears the whole burst, when the folder is quiet"
    );
    assert!(
        wake(&mut script, CAP, Some(woke.at)).unwrap().is_none(),
        "no second wake for the burst"
    );
}

// WRITE-16 (S75-1): a folder that changes all the time wakes the look at its cap after the first
// change that it heard.
#[test]
fn a_busy_folder_wakes_the_look_at_its_cap() {
    let mut script = Script::every(Duration::from_millis(20), Duration::from_secs(3));
    let first = script.changes[0];
    let woke = wake(&mut script, WITHIN, None)
        .unwrap()
        .expect("the busy folder wakes the look");
    assert_eq!(woke.at, first + CAP, "the cap, not the quiet time");
}

// WRITE-16 (S75-11): a change soon after a wake wakes the look a gap after that wake.
#[test]
fn a_change_soon_after_a_wake_waits_for_the_gap() {
    let mut script = Script::every(Duration::from_millis(200), Duration::from_millis(300));
    let first = wake(&mut script, WITHIN, None)
        .unwrap()
        .expect("the first change wakes the look");
    let second = wake(&mut script, WITHIN, Some(first.at))
        .unwrap()
        .expect("the second change wakes the look");
    assert_eq!(second.at, first.at + GAP, "the gap after the first wake");
}

// WRITE-16 (S75-1): a burst of writes in a real folder wakes the look by the rule of its wake.
// The times of the wake and the count of the wakes are the checks of the script above: a thread
// of the writer that a loaded machine stops makes a real quiet in the burst.
#[test]
fn a_burst_in_a_folder_wakes_the_look() {
    let dir = folder("burst");
    let mut watch = watching(&dir);
    let burst = writes(
        dir.join("a.md"),
        Duration::from_millis(20),
        Duration::from_millis(400),
    );
    assert!(
        watch.wait(WITHIN),
        "not within {WITHIN:?}: the burst wakes the look"
    );
    keeps_the_rule(&watch, Instant::now());
    burst.join().unwrap();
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
    settled(&mut watch, &dir);
    fs::create_dir_all(&notes).unwrap();
    assert!(watch.wait(WITHIN), "the folder beside it is watched");
    watch.follow(&both);
    settled(&mut watch, &notes);
    fs::write(notes.join("a.md"), "one\n").unwrap();
    assert!(watch.wait(WITHIN), "the new folder is watched");
    watch.follow(slice::from_ref(&notes));
    fs::remove_dir_all(&notes).unwrap();
    gone(&mut watch);
    fs::create_dir_all(&notes).unwrap();
    watch.follow(slice::from_ref(&notes));
    settled(&mut watch, &notes);
    fs::write(notes.join("b.md"), "two\n").unwrap();
    assert!(watch.wait(WITHIN), "the folder made again is watched again");
}

// WRITE-16 (S75-3): a hidden document is watched; only the temporary file of a write of zendo and
// its backup wake nothing.
#[test]
fn a_hidden_document_wakes_the_look() {
    let dir = folder("hidden");
    let mut watch = watching(&dir);
    fs::write(dir.join(".env"), "A=1\n").unwrap();
    assert!(watch.wait(WITHIN));
}

/// A write in place in the new folder `dir` with pauses of 60 ms: the look woke after the write
/// ended; an error when the machine made a quiet in the write (`keeps_the_rule`).
fn a_slow_write_in(dir: &Path) -> Result<(), String> {
    use std::io::Write;
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("a.md"), "one\n").unwrap();
    let mut watch = watching(dir);
    let writer = thread::spawn({
        let path = dir.join("a.md");
        move || {
            let mut file = OpenOptions::new()
                .write(true)
                .truncate(true)
                .open(&path)
                .unwrap();
            for part in ["half ", "and ", "whole\n"] {
                thread::sleep(Duration::from_millis(60));
                file.write_all(part.as_bytes()).unwrap();
            }
            thread::sleep(Duration::from_millis(60));
            drop(file);
            Instant::now()
        }
    });
    assert!(watch.wait(WITHIN));
    let woke = Instant::now();
    keeps_the_rule(&watch, woke);
    let ended = writer.join().unwrap();
    (woke >= ended).then_some(()).ok_or_else(|| {
        format!(
            "the look woke {:?} before the end of the write: a quiet in the write",
            ended - woke
        )
    })
}

// WRITE-11 (S75-5): a write in place that takes long, with pauses shorter than the quiet time,
// wakes the look after it ends: the look reads no file halfway.
#[test]
fn a_slow_write_wakes_the_look_after_it_ends() {
    let dir = folder("slow");
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        a_slow_write_in(&dir.join(run.to_string()))
    });
}

// WRITE-16 (S75-6, M3): a read wakes nothing.
#[test]
fn a_read_wakes_nothing() {
    let dir = folder("read");
    fs::write(dir.join("a.md"), "one\n").unwrap();
    let mut watch = watching(&dir);
    assert_eq!(fs::read_to_string(dir.join("a.md")).unwrap(), "one\n");
    nothing_before(&mut watch, &dir.join("z.md"));
}

// WRITE-16, MSG-7 (S75-6, M5): a watcher that lost events, or that names no path, may have seen
// a change: it counts; a read and the backup of zendo do not.
#[test]
fn lost_events_count_as_a_change() {
    use notify::event::{AccessKind, AccessMode, Flag, ModifyKind};
    use notify::{Event, EventKind};
    let at = |name: &str| PathBuf::from("/d").join(name);
    assert!(changes(Ok(
        Event::new(EventKind::Other).set_flag(Flag::Rescan)
    )));
    assert!(changes(Ok(Event::new(EventKind::Modify(ModifyKind::Any)))));
    assert!(changes(Err(notify::Error::generic("the queue is full"))));
    assert!(
        changes(Ok(Event::new(EventKind::Access(AccessKind::Close(
            AccessMode::Write
        )))
        .add_path(at("a.md")))),
        "the end of a write"
    );
    assert!(!changes(Ok(Event::new(EventKind::Access(
        AccessKind::Read
    ))
    .add_path(at("a.md")))));
    assert!(!changes(Ok(
        Event::new(EventKind::Modify(ModifyKind::Any)).add_path(at("a.md~~"))
    )));
    assert!(!changes(Ok(
        Event::new(EventKind::Modify(ModifyKind::Any)).add_path(at(".a.md.zendo-1-2.tmp"))
    )));
}

// FAIL-1 (S75-7): a folder that is there and cannot be watched gives its reason once.
#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "the FSEvents of macOS watch a folder that the user cannot read: `a_refused_watch_is_told_once` refuses it in the test"
)]
fn a_watch_that_does_not_start_is_told_once() {
    use std::os::unix::fs::PermissionsExt;
    let dir = folder("refused");
    let shut = dir.join("shut");
    fs::create_dir_all(&shut).unwrap();
    fs::set_permissions(&shut, Permissions::from_mode(0o000)).unwrap();
    let mut watch = FolderWatch::default();
    watch.follow(slice::from_ref(&shut));
    let told = watch.failure();
    fs::set_permissions(&shut, Permissions::from_mode(0o755)).unwrap();
    assert!(told.is_some_and(|why| !why.is_empty()), "the reason");
    watch.follow(slice::from_ref(&shut));
    assert!(watch.failure().is_none(), "once");
}

// FAIL-1 (S75-7): a folder that is there and whose watch the system refuses gives its reason
// once, on each system: the test refuses it (`refuse`).
#[test]
fn a_refused_watch_is_told_once() {
    let dir = folder("refused-by-test");
    let shut = dir.join("shut");
    fs::create_dir_all(&shut).unwrap();
    refuse(&shut);
    let mut watch = FolderWatch::default();
    watch.follow(slice::from_ref(&shut));
    assert!(
        watch
            .failure()
            .is_some_and(|why| why.contains("the test refuses the watch")),
        "the reason"
    );
    watch.follow(slice::from_ref(&shut));
    assert!(watch.failure().is_none(), "once");
}

// FAIL-1, FAIL-6 (S75-7): the failure of a refused watch names the folder once, and says whether
// it is the notes folder or the folder of the open document, on each system.
#[test]
fn the_failure_of_a_refused_watch_names_the_folder_once() {
    let dir = folder("named-by-test");
    let shut = dir.join("shut");
    fs::create_dir_all(&shut).unwrap();
    refuse(&shut);
    let mut open = FolderWatch::default();
    open.follow(&[dir.clone(), shut.clone()]);
    let mut notes = FolderWatch::default();
    notes.follow(slice::from_ref(&shut));
    let (open, notes) = (
        open.failure().unwrap_or_default(),
        notes.failure().unwrap_or_default(),
    );
    let path = shut.display().to_string();
    assert!(
        open.starts_with(&format!("the folder of the open document {path} ("))
            && open.matches(&path).count() == 1,
        "{open}"
    );
    assert!(
        notes.starts_with(&format!("the notes folder {path} ("))
            && notes.matches(&path).count() == 1,
        "{notes}"
    );
}

// WRITE-16 (S75-8): a watched folder that is renamed away is gone for the watch: the new folder
// at its path is watched, and the moved folder wakes nothing.
#[test]
fn a_folder_renamed_away_is_watched_again_at_its_path() {
    let dir = folder("renamed");
    let notes = dir.join("notes");
    fs::create_dir_all(&notes).unwrap();
    let mut watch = FolderWatch::default();
    watch.follow(slice::from_ref(&notes));
    assert!(watch.is_on());
    fs::rename(&notes, dir.join("notes.old")).unwrap();
    fs::create_dir_all(&notes).unwrap();
    gone(&mut watch);
    watch.follow(slice::from_ref(&notes));
    settled(&mut watch, &notes);
    fs::write(notes.join("a.md"), "one\n").unwrap();
    assert!(watch.wait(WITHIN), "the new folder at the path is watched");
    fs::write(dir.join("notes.old").join("b.md"), "two\n").unwrap();
    // The moved folder wakes nothing.
    nothing_before(&mut watch, &notes.join("z.md"));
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
    watch.follow(slice::from_ref(&dir));
    settled(&mut watch, &dir);
    let start = Instant::now();
    assert!(!watch.wait(Duration::from_millis(300)), "no change");
    assert!(
        start.elapsed() >= Duration::from_millis(300),
        "the look waits, it does not spin: {:?}",
        start.elapsed()
    );
    fs::write(dir.join("a.md"), "one\n").unwrap();
    assert!(watch.wait(WITHIN), "the new watcher sees the change");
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
#[cfg_attr(
    target_os = "macos",
    ignore = "the FSEvents of macOS watch a folder that the user cannot read: `the_failure_of_a_refused_watch_names_the_folder_once` refuses it in the test"
)]
fn the_failure_names_the_folder_once() {
    use std::os::unix::fs::PermissionsExt;
    let dir = folder("named");
    let shut = dir.join("shut");
    fs::create_dir_all(&shut).unwrap();
    fs::set_permissions(&shut, Permissions::from_mode(0o000)).unwrap();
    let mut open = FolderWatch::default();
    open.follow(&[dir.clone(), shut.clone()]);
    let mut notes = FolderWatch::default();
    notes.follow(slice::from_ref(&shut));
    fs::set_permissions(&shut, Permissions::from_mode(0o755)).unwrap();
    let (open, notes) = (
        open.failure().unwrap_or_default(),
        notes.failure().unwrap_or_default(),
    );
    let path = shut.display().to_string();
    assert!(
        open.starts_with(&format!("the folder of the open document {path} ("))
            && open.matches(&path).count() == 1,
        "{open}"
    );
    assert!(
        notes.starts_with(&format!("the notes folder {path} ("))
            && notes.matches(&path).count() == 1,
        "{notes}"
    );
}

/// The wakes of the look in `long`, while `path` is written each `every`.
fn wakes_while_written(dir: &Path, every: Duration, long: Duration) -> usize {
    let mut watch = watching(dir);
    let writer = writes(dir.join("a.md"), every, long);
    let end = Instant::now() + long;
    let mut wakes = 0;
    while Instant::now() < end {
        wakes += usize::from(watch.wait(end.saturating_duration_since(Instant::now())));
    }
    writer.join().unwrap();
    wakes
}

// WRITE-16 (S75-11): a writer whose pauses are longer than the quiet time wakes the look about
// once a second, not at each write; a single change after a quiet second still wakes it at once.
// The counts and the time are bounds of a run: a run over them runs again.
#[test]
fn a_writer_with_pauses_wakes_the_look_about_once_a_second() {
    let dir = folder("pauses");
    within_three_runs_now(|| {
        for every in [150, 400] {
            let wakes =
                wakes_while_written(&dir, Duration::from_millis(every), Duration::from_secs(4));
            (2..=5)
                .contains(&wakes)
                .then_some(())
                .ok_or_else(|| format!("a write each {every} ms for 4 s: {wakes} wakes"))?;
        }
        let mut watch = watching(&dir);
        fs::write(dir.join("b.md"), "zero\n").unwrap();
        assert!(watch.wait(WITHIN));
        // The last wake was a second ago.
        watch.woke = watch.woke.and_then(|woke| woke.checked_sub(GAP));
        let start = Instant::now();
        fs::write(dir.join("b.md"), "one\n").unwrap();
        assert!(watch.wait(WITHIN));
        over(
            "a single change shows at once",
            start.elapsed(),
            Duration::from_millis(400),
        )
    });
}

// WRITE-16 (S75-13): a watcher whose thread ended with a change in its channel, right after a
// wake: the wait does not spin through the gap; the next follow starts a new watcher.
#[test]
fn a_watcher_that_ends_in_the_gap_does_not_spin() {
    let dir = folder("ended-gap");
    // The time of the wait is a bound of a run, with the gap of a second: a run over it runs
    // again.
    within_three_runs_now(|| {
        let mut watch = watching(&dir);
        let (tell, closed) = channel();
        tell.send(Told::Change { paths: Vec::new() }).unwrap();
        drop(tell);
        let idle = notify::recommended_watcher(|_: notify::Result<notify::Event>| {}).unwrap();
        (watch.on, watch.woke) = (Some((idle, closed)), Some(Instant::now()));
        let start = Instant::now();
        assert!(watch.wait(WITHIN), "the change in the channel");
        let took = start.elapsed();
        assert!(
            watch.on.is_none(),
            "the watcher is started again at the next follow"
        );
        over("no busy wait for the gap", took, Duration::from_millis(500))
    });
}

/// A real folder `real/notes` and a link `link` to `real`.
fn linked(name: &str) -> (PathBuf, PathBuf) {
    let dir = folder(name);
    fs::create_dir_all(dir.join("real/notes")).unwrap();
    symlink(dir.join("real"), dir.join("link")).unwrap();
    (
        dir.join("link/notes"),
        dir.join("real/notes").canonicalize().unwrap(),
    )
}

// WRITE-16, FILES-101 (#214): the folder that the user gave through a link, told as gone by its real
// path (FSEvents of macOS), is gone for the watch; and a change of a file in it comes in the form
// given. The event is made by the test: inotify of Linux tells the given path.
#[test]
fn an_event_by_the_real_path_of_a_linked_folder_is_of_the_folder() {
    use notify::event::{CreateKind, RemoveKind};
    use notify::{Event, EventKind};
    let (given, real) = linked("real-event");
    let mut watch = FolderWatch::default();
    watch.follow(slice::from_ref(&given));
    assert!(watch.is_on(), "the linked folder is watched");
    let folders = [given.clone()];
    let gone = Event::new(EventKind::Remove(RemoveKind::Folder)).add_path(real.clone());
    assert!(
        matches!(told_of(Ok(gone), &folders, &watch.given), Some(Told::Gone)),
        "the real path of the folder is the folder"
    );
    let change = Event::new(EventKind::Create(CreateKind::File)).add_path(real.join("a.md"));
    let Some(Told::Change { paths }) = told_of(Ok(change), &folders, &watch.given) else {
        panic!("a change of a file")
    };
    assert_eq!(paths, vec![given.join("a.md")]);
}

// FILES-101, WRITE-16 (#214): with the link and the real folder both watched (the folder of an open
// document), an event by the real path stays by the real path, as on Linux.
#[test]
fn an_event_in_a_form_that_is_watched_keeps_its_form() {
    use notify::event::CreateKind;
    use notify::{Event, EventKind};
    let (given, real) = linked("both-forms");
    let mut watch = FolderWatch::default();
    watch.follow(&[given.clone(), real.clone()]);
    let change = Event::new(EventKind::Create(CreateKind::File)).add_path(real.join("a.md"));
    let Some(Told::Change { paths }) = told_of(Ok(change), &[given, real.clone()], &watch.given)
    else {
        panic!("a change of a file")
    };
    assert_eq!(paths, vec![real.join("a.md")]);
}
