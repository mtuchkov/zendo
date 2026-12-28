use super::{
    BTreeSet, Backend, Duration, FULL, Instant, Known, Knows, PASSES, Path, PathBuf, Scan, Sinks,
    ToldTree, Want, Watched, follow, full, hold, interval, watch_tree,
};
use crate::core::shared::tree_io;
use crate::core::shared::watches::WatchStop;
use crate::runtime::platform::files::tree_watch_hooks::{Gate, HOLDS};
use crate::runtime::platform::files::tree_watching::{Told, Watching, Woke};
use crate::runtime::platform::outlet::Outlet;
use crate::runtime::platform::test_sources::{self, Got};
use crate::runtime::platform::tree_watcher::{Heard, Refused, Watcher};
use std::fs::Permissions;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, mpsc as std_sync_mpsc};
use std::time::SystemTime;
use std::{env, fs, iter, thread, time};
use tokio::sync::mpsc as tokio_sync_mpsc;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits::{WITHIN, wait_until};
use zendo_test_support::testing::within_three_runs_now;

/// A folder of its own for a test, with its files; what an interrupted run left goes first.
fn repo(name: &str, files: &[&str]) -> PathBuf {
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-tree-watch-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&root);
    for f in files {
        fs::create_dir_all(root.join(f).parent().unwrap()).unwrap();
        fs::write(root.join(f), "text\n").unwrap();
    }
    fs::write(root.join(".gitignore"), "build/\n").unwrap();
    flushed(&root);
    root
}

/// Waits until the system told a watch of its own the change of a mark that the test makes after
/// the files of `root`, beside it: then the changes of the files have their place in the events of
/// the system. FSEvents of macOS tells a watch that starts the changes that it did not tell yet,
/// and a change of the setup in the burst of a test, such as of `.gitignore`, would change what
/// the burst walks.
fn flushed(root: &Path) {
    use notify::Watcher as _;
    let beside = PathBuf::from(format!("{}-flush", root.display()));
    let _ = fs::remove_dir_all(&beside);
    fs::create_dir_all(&beside).unwrap();
    let beside = beside.canonicalize().unwrap();
    let (tell, heard) = std_sync_mpsc::channel();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        drop(tell.send(event.map(|e| e.paths).unwrap_or_default()))
    })
    .unwrap();
    watcher
        .watch(&beside, notify::RecursiveMode::NonRecursive)
        .unwrap();
    let mark = beside.join("mark");
    fs::write(&mark, "mark\n").unwrap();
    let end = time::Instant::now() + WITHIN;
    while !heard
        .recv_timeout(end.saturating_duration_since(time::Instant::now()))
        .is_ok_and(|paths| paths.contains(&mark))
    {
        assert!(
            time::Instant::now() < end,
            "not within {WITHIN:?}: the watch hears {}",
            mark.display()
        );
    }
    let _ = fs::remove_dir_all(&beside);
}

/// The source of the tree of the text view of `root`, on a thread of its own.
fn source(root: &Path, every: Duration, backend: Backend) -> UnboundedReceiver<Got> {
    let scan = Scan {
        root: root.to_path_buf(),
        want: Want::Text { worktree: None },
        notes: None,
        named: Vec::new(),
    };
    let (sink, inbox) = tokio_sync_mpsc::unbounded_channel();
    let watched = Arc::new(Mutex::new(Some(scan)));
    let sinks = sinks(&sink);
    thread::spawn(move || {
        watch_tree(
            (every, test_sources::KNOWS),
            watched,
            sinks,
            &ToldTree::default(),
            backend,
        )
    });
    inbox
}

/// The sinks of a source of the tree into the queue `queue`, as the sources make them.
fn sinks(queue: &UnboundedSender<Got>) -> Sinks {
    test_sources::tree_sinks(queue)
}

/// The messages of the source until `done` says so, at most `most`: a poll that names no failure,
/// for a bound of a requirement, or `WITHIN`.
fn until(
    inbox: &mut UnboundedReceiver<Got>,
    most: Duration,
    mut done: impl FnMut(&Got) -> bool,
) -> Vec<Got> {
    let (end, mut got) = (Instant::now() + most, Vec::new());
    while Instant::now() < end {
        match inbox.try_recv() {
            Ok(msg) => {
                let stop = done(&msg);
                got.push(msg);
                if stop {
                    break;
                }
            }
            Err(_) => thread::sleep(Duration::from_millis(20)),
        }
    }
    got
}

fn files(msg: &Got) -> Option<Vec<String>> {
    let Got::Tree(tree_io::News::Scanned(found)) = msg else {
        return None;
    };
    Some(
        found
            .files
            .iter()
            .map(|p| p.display().to_string())
            .collect(),
    )
}

/// What a backend of a test does: the folders that it watches, its limit, its events.
#[derive(Default)]
struct Fake {
    watched: BTreeSet<PathBuf>,
    limit: u64,
    starts: usize,
    events: Option<Sender<Heard>>,
    /// Right before the first watch of the first folder, the second folder is made: a folder
    /// that comes between the walk and the watch of its parent, of which no watch tells.
    makes: Option<(PathBuf, PathBuf)>,
    /// At the watch of this folder another folder takes its place, and the watch answers that the
    /// folder went: a folder made again after the watch of its parent failed.
    replaces: Option<PathBuf>,
    /// Each watch of a folder in this folder renames it to `s<n>`, up to `CHURN` times: another
    /// program that makes folders again and again; the number counts the renames.
    churn: Option<(PathBuf, usize)>,
    /// At this number of renames of the churn the subscription ends, from inside the watch: the
    /// test does not race the source.
    ends: Option<(usize, Watched<Scan>)>,
    /// At the watch of this folder the test acts, at a point of the source that it knows.
    acts: Option<(PathBuf, Box<dyn FnOnce() + Send>)>,
}

/// The most renames of a churn of a test: a source that never gives its loop back ends there.
const CHURN: usize = 10_000;

static FAKES: [Mutex<Option<Fake>>; 13] = [const { Mutex::new(None) }; 13];

struct FakeWatcher<const N: usize>;

impl<const N: usize> Watcher for FakeWatcher<N> {
    fn watch(&mut self, folder: &Path) -> Result<(), Refused> {
        let mut fake = FAKES[N].lock().unwrap();
        let fake = fake.as_mut().unwrap();
        // As inotify: a folder watched already keeps its one watch, which the limit counts once.
        if !fake.watched.contains(folder) && fake.watched.len() as u64 >= fake.limit {
            return Err(Refused::Limit);
        }
        if let Some((_, made)) = fake.makes.take_if(|(at, _)| at == folder) {
            fs::create_dir(made).unwrap();
        }
        if fake.replaces.take_if(|at| at == folder).is_some() {
            replace(folder);
            return Err(Refused::Gone);
        }
        if let Some(churn) = fake.churn.as_mut() {
            churned(churn, folder);
        }
        let renames = fake.churn.as_ref().map_or(0, |c| c.1);
        if let Some((_, wanted)) = fake.ends.take_if(|(at, _)| renames >= *at) {
            *wanted.lock().unwrap() = None;
        }
        if let Some((_, act)) = fake.acts.take_if(|(at, _)| at == folder) {
            act();
        }
        fake.watched.insert(folder.to_path_buf());
        Ok(())
    }

    fn unwatch(&mut self, folder: &Path) {
        FAKES[N]
            .lock()
            .unwrap()
            .as_mut()
            .unwrap()
            .watched
            .remove(folder);
    }
}

/// Another folder, with another inode, takes the place of `folder`: it is made before the old one
/// goes, so it cannot get the inode of the old one.
fn replace(folder: &Path) {
    let new = folder.with_extension("new");
    fs::create_dir(&new).unwrap();
    fs::remove_dir_all(folder).unwrap();
    fs::rename(&new, folder).unwrap();
}

/// A folder of the churn `(dir, renames)` gets a new name at its watch.
fn churned((dir, renames): &mut (PathBuf, usize), folder: &Path) {
    if folder.parent() == Some(dir.as_path()) && *renames < CHURN {
        *renames += 1;
        fs::rename(folder, dir.join(format!("s{renames}"))).unwrap();
    }
}

fn fake<const N: usize>(limit: u64) -> Backend {
    *FAKES[N].lock().unwrap() = Some(Fake {
        limit,
        ..Fake::default()
    });
    let start = || {
        let (tell, heard) = std_sync_mpsc::channel();
        let mut fake = FAKES[N].lock().unwrap();
        let fake = fake.as_mut().unwrap();
        (fake.watched, fake.starts, fake.events) = (BTreeSet::new(), fake.starts + 1, Some(tell));
        Ok((Box::new(FakeWatcher::<N>) as Box<dyn Watcher>, heard))
    };
    Backend {
        start,
        limit: || FAKES[N].lock().unwrap().as_ref().map(|f| f.limit),
    }
}

fn with_fake<const N: usize, T>(read: impl FnOnce(&mut Fake) -> T) -> T {
    read(FAKES[N].lock().unwrap().as_mut().unwrap())
}

/// The folders that the watches of the system of the test `N` watch, in the order of the calls:
/// each test watches a folder of its own.
static SPIED: [Mutex<Vec<PathBuf>>; 4] = [const { Mutex::new(Vec::new()) }; 4];

/// The watches of the system, which tell the test each folder that they watch.
struct Spy<const N: usize>(Box<dyn Watcher>);

impl<const N: usize> Watcher for Spy<N> {
    fn watch(&mut self, folder: &Path) -> Result<(), Refused> {
        let watched = self.0.watch(folder);
        if watched.is_ok() {
            SPIED[N].lock().unwrap().push(folder.to_path_buf());
        }
        watched
    }

    fn unwatch(&mut self, folder: &Path) {
        self.0.unwatch(folder);
    }
}

fn spied<const N: usize>() -> Backend {
    let start = || {
        let (watcher, heard) = (Backend::system().start)()?;
        Ok((Box::new(Spy::<N>(watcher)) as Box<dyn Watcher>, heard))
    };
    Backend {
        start,
        limit: Backend::system().limit,
    }
}

/// Waits until the watch of the system of the test `N` watches `folder` for the `times`th time.
fn watches<const N: usize>(folder: &Path, times: usize) {
    wait_until(
        &format!("the watch of {} number {times}", folder.display()),
        || {
            SPIED[N]
                .lock()
                .unwrap()
                .iter()
                .filter(|f| *f == folder)
                .count()
                >= times
        },
    );
}

// FILES-101, FILES-103: a file that another program adds or removes shows within 2 seconds, from
// the watch of its folder: the walk without a watch comes only after 30 seconds here, and the full
// walk after a minute. The 2 seconds are a bound of a run: a run over it runs again.
#[test]
fn a_change_from_outside_shows_in_the_tree() {
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let root = repo(&format!("change-{run}"), &["a.md", "src/main.rs"]);
        let mut inbox = source(&root, Duration::from_secs(30), spied::<0>());
        let first = until(&mut inbox, WITHIN, |m| files(m).is_some());
        assert_eq!(
            first.iter().find_map(files),
            Some(vec!["a.md".to_string(), "src/main.rs".to_string()])
        );
        [root.clone(), root.join("src")]
            .iter()
            .for_each(|folder| watches::<0>(folder, 1));
        fs::write(root.join("src/new.rs"), "fn new() {}\n").unwrap();
        fs::remove_file(root.join("a.md")).unwrap();
        let want = vec!["src/main.rs".to_string(), "src/new.rs".to_string()];
        let got = until(&mut inbox, Duration::from_secs(2), |m| {
            files(m).as_ref() == Some(&want)
        });
        (got.iter().rev().find_map(files) == Some(want))
            .then_some(())
            .ok_or_else(|| format!("not within 2 seconds: {got:?}"))
    });
}

// FILES-102: the folders that git ignores and the hidden folders get no watch.
#[test]
fn ignored_and_hidden_folders_get_no_watch() {
    let root = repo(
        "ignored",
        &["src/main.rs", "docs/a.md", "build/out.rs", ".cache/x.md"],
    );
    let mut inbox = source(&root, Duration::from_secs(30), fake::<0>(1_000));
    until(&mut inbox, WITHIN, |m| files(m).is_some());
    // The watch takes the folders in their order: `src` is the last one.
    wait_until("the watch of src", || {
        with_fake::<0, _>(|f| f.watched.contains(&root.join("src")))
    });
    let watched: BTreeSet<PathBuf> = with_fake::<0, _>(|f| {
        f.watched
            .iter()
            .filter(|p| p.starts_with(&root))
            .cloned()
            .collect()
    });
    assert_eq!(
        watched,
        BTreeSet::from([root.clone(), root.join("docs"), root.join("src")])
    );
}

// FILES-104: the limit stops the watch: the tree walks at its interval and the source tells the
// limit once, and starts no new watch while the limit stays.
#[test]
fn the_limit_walks_and_asks_once() {
    let root = repo("limit", &["a.md", "src/main.rs", "docs/b.md"]);
    let mut inbox = source(&root, Duration::from_millis(200), fake::<1>(2));
    let first = until(&mut inbox, WITHIN, |m| matches!(m, Got::Limit(_)));
    assert!(
        matches!(first.last(), Some(Got::Limit(WatchStop { folders, limit: Some(2) })) if *folders >= 3),
        "{first:?}"
    );
    fs::write(root.join("src/new.rs"), "fn new() {}\n").unwrap();
    let got = until(&mut inbox, WITHIN, |m| {
        files(m).is_some_and(|f| f.contains(&"src/new.rs".to_string()))
    });
    assert!(
        got.iter()
            .filter_map(files)
            .any(|f| f.contains(&"src/new.rs".to_string())),
        "the walk shows the file: {got:?}"
    );
    assert!(
        !got.iter().any(|m| matches!(m, Got::Limit(_))),
        "one question: {got:?}"
    );
    assert_eq!(
        with_fake::<1, _>(|f| f.starts),
        1,
        "no new watch while the limit stays"
    );
}

// FILES-109: when the limit grows to the folders of the tree, the watch starts again.
#[test]
fn a_higher_limit_starts_the_watch_again() {
    let root = repo("higher", &["a.md", "src/main.rs"]);
    let mut inbox = source(&root, Duration::from_millis(200), fake::<3>(1));
    until(&mut inbox, WITHIN, |m| matches!(m, Got::Limit(_)));
    with_fake::<3, _>(|f| f.limit = 100);
    wait_until("a higher limit starts the watch again", || {
        with_fake::<3, _>(|f| f.starts) >= 2
            && with_fake::<3, _>(|f| f.watched.contains(&root.join("src")))
    });
    assert_eq!(
        with_fake::<3, _>(|f| (f.starts, f.watched.contains(&root.join("src")))),
        (2, true),
        "a higher limit starts the watch again"
    );
}

// FILES-101: a folder that goes and comes again in one burst, as a checkout makes, keeps a watch.
// The file shows within 2 seconds, a bound of a run: a run over it runs again.
#[test]
fn a_folder_made_again_keeps_its_watch() {
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let root = repo(&format!("again-{run}"), &["src/gen/a.rs"]);
        let mut inbox = source(&root, Duration::from_secs(30), spied::<1>());
        until(&mut inbox, WITHIN, |m| files(m).is_some());
        watches::<1>(&root.join("src/gen"), 1);
        fs::remove_dir_all(root.join("src/gen")).unwrap();
        fs::create_dir_all(root.join("src/gen")).unwrap();
        let empty = until(&mut inbox, WITHIN, |m| {
            files(m).is_some_and(|f| f.is_empty())
        });
        assert!(
            empty.iter().filter_map(files).any(|f| f.is_empty()),
            "the walk after the burst: {empty:?}"
        );
        watches::<1>(&root.join("src/gen"), 2);
        fs::write(root.join("src/gen/b.rs"), "fn b() {}\n").unwrap();
        let want = vec!["src/gen/b.rs".to_string()];
        let got = until(&mut inbox, Duration::from_secs(2), |m| {
            files(m).as_ref() == Some(&want)
        });
        (got.iter().rev().find_map(files) == Some(want))
            .then_some(())
            .ok_or_else(|| format!("not within 2 seconds: {got:?}"))
    });
}

/// What a source of the tree of `root` knows after its full walk, and its queue.
fn known(
    root: &Path,
    notes: Option<PathBuf>,
) -> (
    Known,
    ToldTree,
    UnboundedReceiver<Got>,
    Arc<dyn Outlet<tree_io::News>>,
) {
    let scan = Scan {
        root: root.to_path_buf(),
        want: Want::Text { worktree: None },
        notes,
        named: Vec::new(),
    };
    let (queue, inbox) = tokio_sync_mpsc::unbounded_channel();
    let (told, sink) = (ToldTree::default(), test_sources::ear(&queue, Got::Tree));
    let wanted = Arc::new(Mutex::new(Some(scan.clone())));
    (
        full(
            (&told, &wanted),
            &*sink,
            (scan, test_sources::KNOWS),
            &mut 0,
        ),
        told,
        inbox,
        sink,
    )
}

// FILES-103: a change walks again only the folders of its paths: a new file in `src` and a file
// gone from the root walk `src` and the root.
#[test]
fn a_change_walks_only_its_folders() {
    let root = repo("only", &["a.md", "src/main.rs", "docs/b.md"]);
    let (k, told, mut inbox, sink) = known(&root, None);
    fs::write(root.join("src/new.rs"), "fn new() {}\n").unwrap();
    fs::remove_file(root.join("a.md")).unwrap();
    let k = k.change(
        &told,
        &*sink,
        &BTreeSet::from([root.join("src/new.rs"), root.join("a.md")]),
        (Duration::from_secs(5), &mut 1),
    );
    assert_eq!(k.last_walk, [PathBuf::new(), PathBuf::from("src")]);
    let got = until(&mut inbox, WITHIN, |m| {
        files(m).is_some_and(|f| f.contains(&"src/new.rs".to_string()))
    });
    assert_eq!(
        got.iter().rev().find_map(files),
        Some(vec![
            "docs/b.md".to_string(),
            "src/main.rs".to_string(),
            "src/new.rs".to_string()
        ])
    );
}

/// The paths `paths` under `root`.
fn under(root: &Path, paths: &[&str]) -> BTreeSet<PathBuf> {
    paths.iter().map(|p| root.join(p)).collect()
}

// FILES-101, FILES-103: `mv c c_old && mkdir -p c/in && echo > c/in/y.md`: the watch of the root
// tells `c` and `c_old` alone. The new `c` shows what it has, not what the old one had, and its
// folders and the ones of `c_old` get their watches again.
#[test]
fn a_folder_moved_away_and_made_again_shows_what_it_has() {
    let root = repo("moved", &["c/in/x.md"]);
    let (k, told, mut inbox, sink) = known(&root, None);
    fs::rename(root.join("c"), root.join("c_old")).unwrap();
    fs::create_dir_all(root.join("c/in")).unwrap();
    fs::write(root.join("c/in/y.md"), "y\n").unwrap();
    let k = k.change(
        &told,
        &*sink,
        &under(&root, &["c", "c_old"]),
        (Duration::from_secs(5), &mut 1),
    );
    assert_eq!(k.renewed, [root.join("c"), root.join("c_old")]);
    let want = vec!["c/in/y.md".to_string(), "c_old/in/x.md".to_string()];
    let got = until(&mut inbox, Duration::from_secs(1), |m| {
        files(m).as_ref() == Some(&want)
    });
    assert_eq!(got.iter().rev().find_map(files), Some(want), "{got:?}");
}

// FILES-101, FILES-103: `rm -r c && mkdir -p c/in && echo > c/in/z.md`, where the tree knows `c/in`
// empty: the watches tell `c` and `c/in`, and the file of the new `c/in` shows.
#[test]
fn a_known_empty_folder_made_again_shows_its_files() {
    let root = repo("empty", &["c/in/x.md"]);
    fs::remove_file(root.join("c/in/x.md")).unwrap();
    let (k, told, mut inbox, sink) = known(&root, None);
    fs::remove_dir_all(root.join("c")).unwrap();
    fs::create_dir_all(root.join("c/in")).unwrap();
    fs::write(root.join("c/in/z.md"), "z\n").unwrap();
    let k = k.change(
        &told,
        &*sink,
        &under(&root, &["c", "c/in"]),
        (Duration::from_secs(5), &mut 1),
    );
    assert_eq!(k.renewed, [root.join("c")]);
    let want = vec!["c/in/z.md".to_string()];
    let got = until(&mut inbox, Duration::from_secs(1), |m| {
        files(m).as_ref() == Some(&want)
    });
    assert_eq!(got.iter().rev().find_map(files), Some(want), "{got:?}");
}

// FILES-103: `chmod` and `touch` of `c` leave it the same folder on the disk: the change walks the
// root alone, not all under `c`, and no folder gets its watch again.
#[test]
fn a_touched_folder_keeps_its_watches() {
    use std::os::unix::fs::PermissionsExt;
    let root = repo("touched", &["c/in/x.md"]);
    let (k, told, _inbox, sink) = known(&root, None);
    fs::set_permissions(root.join("c"), Permissions::from_mode(0o700)).unwrap();
    fs::File::open(root.join("c"))
        .unwrap()
        .set_modified(SystemTime::now())
        .unwrap();
    let k = k.change(
        &told,
        &*sink,
        &under(&root, &["c"]),
        (Duration::from_secs(5), &mut 1),
    );
    assert_eq!((k.last_walk, k.renewed), (vec![PathBuf::new()], Vec::new()));
}

// FILES-101: the folders under a folder that came in the place of another one lose their watch
// with it, and no other folder does: the next follow watches them again.
#[test]
fn the_folders_under_a_folder_made_again_get_a_new_watch() {
    let mut watching = Watching::new(fake::<5>(100));
    let folders: BTreeSet<PathBuf> = ["/r", "/r/a", "/r/a/b", "/r/ab", "/r/c"]
        .into_iter()
        .map(PathBuf::from)
        .collect();
    watching.follow(&folders, false);
    watching.forget(&[PathBuf::from("/r/a")]);
    let (_, added) = watching.follow(&folders, false);
    assert_eq!(added, [PathBuf::from("/r/a"), PathBuf::from("/r/a/b")]);
}

// FILES-101: `mkdir a; mkdir a/b`, where `a/b` comes between the walk of `a` and its
// watch: the walk after the watch finds `a/b`, and `a/b` gets its watch in the same follow, not
// at the full walk a minute later.
#[test]
fn a_folder_made_before_the_watch_of_its_parent_gets_a_watch() {
    let root = repo("before-watch", &["a/x.md"]);
    let (mut k, told, _inbox, _sink) = known(&root, None);
    let mut watching = Watching::new(fake::<9>(1_000));
    with_fake::<9, _>(|f| f.makes = Some((root.join("a"), root.join("a/b"))));
    let (queue, _got) = tokio_sync_mpsc::unbounded_channel();
    follow(&mut watching, &mut k, true, (&told, &sinks(&queue)), &mut 1);
    assert!(
        k.walked.folders.contains(&PathBuf::from("a/b")),
        "the walk of a/b"
    );
    assert!(
        with_fake::<9, _>(|f| f.watched.contains(&root.join("a/b"))),
        "the watch of a/b"
    );
}

// FILES-101: `a/b` goes after the walk and before its watch, and another `a/b` comes right after
// the failed watch: the walk after the watch of `a` finds the new `a/b`, and it gets its watch in
// the same follow, not at the full walk a minute later.
#[test]
fn a_folder_made_again_after_its_failed_watch_gets_a_watch() {
    let root = repo("gone-then-new", &["a/b/x.md"]);
    let (mut k, told, _inbox, _sink) = known(&root, None);
    let mut watching = Watching::new(fake::<10>(1_000));
    with_fake::<10, _>(|f| f.replaces = Some(root.join("a/b")));
    let (queue, _got) = tokio_sync_mpsc::unbounded_channel();
    follow(&mut watching, &mut k, true, (&told, &sinks(&queue)), &mut 1);
    assert!(
        with_fake::<10, _>(|f| f.watched.contains(&root.join("a/b"))),
        "the watch of the new a/b"
    );
}

// FILES-101: another program renames the folders of the notes again and again, each right after
// its watch, so each walk after a watch finds a new folder: the source still ends when its
// subscription ends, while the churn goes on, at most a round of `PASSES` passes later, and does
// not first follow the churn to its end. The subscription ends at the third rename, from inside
// the watch.
#[test]
fn a_churn_of_folders_lets_the_subscription_end() {
    let root = repo("churn", &["notes/s0/n.md"]);
    let notes = root.join("notes");
    let scan = Scan {
        root: root.clone(),
        want: Want::Text { worktree: None },
        notes: Some(notes.clone()),
        named: Vec::new(),
    };
    let backend = fake::<11>(1_000);
    let (queue, _inbox) = tokio_sync_mpsc::unbounded_channel();
    let (watched, sinks) = (Arc::new(Mutex::new(Some(scan))), sinks(&queue));
    with_fake::<11, _>(|f| {
        f.churn = Some((notes, 0));
        f.ends = Some((3, Arc::clone(&watched)));
    });
    let (ended, end) = std_sync_mpsc::channel();
    thread::spawn(move || {
        let known = (Duration::from_secs(30), test_sources::KNOWS);
        watch_tree(known, watched, sinks, &ToldTree::default(), backend);
        let _ = ended.send(());
    });
    assert!(end.recv_timeout(WITHIN).is_ok(), "the end of the source");
    let renames = with_fake::<11, _>(|f| f.churn.as_ref().map_or(0, |c| c.1));
    assert!(
        renames <= 3 + PASSES,
        "the source followed the churn after the end of its subscription: {renames} renames"
    );
}

// FILES-101, SUB-2: the tree closes and opens again while its old source follows a new folder
// `a/b`, and `gone.md` goes before the full walk of the new source: the old source tells nothing
// after the end of its subscription, so `gone.md` does not come back over the walk of the new
// source. The test acts from inside the watch of `a/b`, in the second pass of the old source.
#[test]
fn a_source_whose_subscription_ended_tells_nothing() {
    let root = repo("reopened", &["a/x.md", "gone.md"]);
    let scan = Scan {
        root: root.clone(),
        want: Want::Text { worktree: None },
        notes: None,
        named: Vec::new(),
    };
    let backend = fake::<12>(1_000);
    let (queue, mut inbox) = tokio_sync_mpsc::unbounded_channel();
    let (old, told, sinks) = (
        Arc::new(Mutex::new(Some(scan.clone()))),
        ToldTree::default(),
        sinks(&queue),
    );
    let (ends, told_new, sink_new, gone) = (
        Arc::clone(&old),
        ToldTree::clone(&told),
        Arc::clone(&sinks.tree),
        root.join("gone.md"),
    );
    let reopen = move || {
        *ends.lock().unwrap() = None;
        fs::remove_file(gone).unwrap();
        let new = Arc::new(Mutex::new(Some(scan.clone())));
        full(
            (&told_new, &new),
            &*sink_new,
            (scan, test_sources::KNOWS),
            &mut 0,
        );
    };
    with_fake::<12, _>(|f| {
        f.makes = Some((root.join("a"), root.join("a/b")));
        f.acts = Some((root.join("a/b"), Box::new(reopen)));
    });
    let (ended, end) = std_sync_mpsc::channel();
    thread::spawn(move || {
        let known = (Duration::from_secs(30), test_sources::KNOWS);
        watch_tree(known, old, sinks, &told, backend);
        let _ = ended.send(());
    });
    assert!(
        end.recv_timeout(WITHIN).is_ok(),
        "the end of the old source"
    );
    assert!(
        with_fake::<12, _>(|f| f.acts.is_none()),
        "the reopen at a/b"
    );
    let shown = iter::from_fn(|| inbox.try_recv().ok())
        .filter_map(|m| files(&m))
        .last();
    assert_eq!(shown, Some(vec!["a/x.md".to_string()]));
}

// FILES-101: a burst tells all its paths, and as dropped only the paths of the events that drop
// their watches: a removal and a move away, not a new folder or the end of a move.
#[test]
fn a_burst_drops_only_the_watches_of_the_paths_that_went() {
    let mut watching = Watching::new(fake::<6>(100));
    watching.follow(&BTreeSet::from([PathBuf::from("/r")]), false);
    let heard = [
        (vec!["/r/gone"], true),
        (vec!["/r/new"], false),
        (vec!["/r/from"], true),
        (vec!["/r/to"], false),
    ];
    with_fake::<6, _>(|f| {
        let tell = f.events.as_ref().unwrap();
        heard.iter().for_each(|(paths, dropped)| {
            tell.send(Heard::Paths {
                paths: paths.iter().map(PathBuf::from).collect(),
                dropped: *dropped,
            })
            .unwrap()
        });
    });
    let Woke::Paths { paths, dropped } = watching.wait(Duration::from_secs(1)) else {
        panic!("the paths of the burst")
    };
    let set = |p: &[&str]| p.iter().map(PathBuf::from).collect::<BTreeSet<_>>();
    assert_eq!(
        (paths, dropped),
        (
            set(&["/r/from", "/r/gone", "/r/new", "/r/to"]),
            set(&["/r/from", "/r/gone"])
        )
    );
}

/// Waits at most 2 seconds, a bound of a run, until the tree shows `want`: the error of a run over
/// it tells what the tree showed.
fn shows(inbox: &mut UnboundedReceiver<Got>, want: &[&str]) -> Result<(), String> {
    let want: Vec<String> = want.iter().map(|f| f.to_string()).collect();
    let got = until(inbox, Duration::from_secs(2), |m| {
        files(m).as_ref() == Some(&want)
    });
    (got.iter().rev().find_map(files) == Some(want))
        .then_some(())
        .ok_or_else(|| format!("not within 2 seconds: {got:?}"))
}

/// The source of the tree of a new `root` with `c/in/x.md`, with the watches of the system of the
/// test `N`, after its first walk and the watches of the root, `c` and `c/in`.
fn watched_c<const N: usize>(root: &Path) -> UnboundedReceiver<Got> {
    let mut inbox = source(root, Duration::from_secs(30), spied::<N>());
    until(&mut inbox, WITHIN, |m| files(m).is_some());
    [root.to_path_buf(), root.join("c"), root.join("c/in")]
        .iter()
        .for_each(|folder| watches::<N>(folder, 1));
    inbox
}

// FILES-101: `mv c c_old && mkdir -p c/in && echo > c/in/y.md` in one burst: the tree shows the
// new folders, and they get their watches, so a later file in `c/in` shows too. Each file shows
// within 2 seconds, a bound of a run: a run over it runs again.
#[test]
fn a_folder_moved_away_and_made_again_keeps_its_watch() {
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let root = repo(&format!("moved-watch-{run}"), &["c/in/x.md"]);
        let mut inbox = watched_c::<2>(&root);
        fs::rename(root.join("c"), root.join("c_old")).unwrap();
        fs::create_dir_all(root.join("c/in")).unwrap();
        fs::write(root.join("c/in/y.md"), "y\n").unwrap();
        shows(&mut inbox, &["c/in/y.md", "c_old/in/x.md"])?;
        watches::<2>(&root.join("c/in"), 2);
        fs::write(root.join("c/in/z.md"), "z\n").unwrap();
        shows(&mut inbox, &["c/in/y.md", "c/in/z.md", "c_old/in/x.md"])
    });
}

// FILES-101: `mv c tmp && mv tmp c`: `c` is the same folder on the disk, but the watcher drops the
// watches of `c` and of the folders under it when `c` moves away; they get their watches again,
// so a later file in `c/in` shows. Each file shows within 2 seconds, a bound of a run: a run over
// it runs again.
#[test]
fn a_folder_moved_back_keeps_its_watch() {
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let root = repo(&format!("back-{run}"), &["c/in/x.md"]);
        let mut inbox = watched_c::<3>(&root);
        fs::rename(root.join("c"), root.join("tmp")).unwrap();
        fs::rename(root.join("tmp"), root.join("c")).unwrap();
        fs::write(root.join("m.md"), "m\n").unwrap();
        shows(&mut inbox, &["c/in/x.md", "m.md"])?;
        watches::<3>(&root.join("c/in"), 2);
        fs::write(root.join("c/in/z.md"), "z\n").unwrap();
        shows(&mut inbox, &["c/in/x.md", "c/in/z.md", "m.md"])
    });
}

// FILES-101, FILES-103: a folder that another takes the place of is walked whole: the files of a
// folder renamed onto an empty one show at once, as a full walk shows them.
#[test]
fn a_folder_renamed_onto_another_shows_its_files() {
    let root = repo("onto", &["a.md", "docs/b.md"]);
    fs::create_dir_all(root.join("empty")).unwrap();
    let (k, told, mut inbox, sink) = known(&root, None);
    fs::rename(root.join("docs"), root.join("empty")).unwrap();
    let _ = k.change(
        &told,
        &*sink,
        &BTreeSet::from([root.join("docs"), root.join("empty")]),
        (Duration::from_secs(5), &mut 1),
    );
    let got = until(&mut inbox, WITHIN, |m| {
        files(m).is_some_and(|f| f.contains(&"empty/b.md".to_string()))
    });
    assert_eq!(
        got.iter().rev().find_map(files),
        Some(vec!["a.md".to_string(), "empty/b.md".to_string()])
    );
}

// FILES-103: a lost event, a change of the rules of git or of the changed view makes a full walk,
// at most once an interval; the folders of the notes and of the rules are watched too.
#[test]
fn a_full_walk_waits_for_its_interval() {
    let root = repo("interval", &["a.md"]);
    fs::create_dir_all(root.join(".git/info")).unwrap();
    fs::create_dir_all(root.join("notes/sub")).unwrap();
    let (k, told, _inbox, sink) = known(&root, Some(root.join("notes")));
    let folders = k.folders();
    assert!(
        folders.contains(&root.join("notes/sub")) && folders.contains(&root.join(".git/info")),
        "{folders:?}"
    );
    let k = k.change(
        &told,
        &*sink,
        &BTreeSet::from([root.join(".git/info/exclude")]),
        (Duration::from_secs(5), &mut 1),
    );
    assert!(
        !k.due(FULL) && k.left(FULL) > Duration::from_secs(4),
        "a full walk, after the interval"
    );
    let k = k.full_after(Duration::ZERO);
    assert!(k.due(FULL));
}

// FILES-103: a lost event makes a full walk, which sees a change that no event told.
#[test]
fn a_lost_event_walks_all() {
    let root = repo("lost", &["a.md"]);
    let mut inbox = source(&root, Duration::from_millis(200), fake::<2>(1_000));
    until(&mut inbox, WITHIN, |m| files(m).is_some());
    fs::write(root.join("b.md"), "b\n").unwrap();
    with_fake::<2, _>(|f| f.events.as_ref().map(|tell| tell.send(Heard::Lost)));
    let got = until(&mut inbox, WITHIN, |m| {
        files(m).is_some_and(|f| f.len() == 2)
    });
    assert_eq!(
        got.iter().rev().find_map(files),
        Some(vec!["a.md".to_string(), "b.md".to_string()])
    );
}

// FILES-103: while the watch works the full walk comes once a minute; the changed view asks git at
// each interval, since a change of the text of a file gives no event of a folder.
#[test]
fn the_changed_view_asks_git_at_each_interval() {
    let every = Duration::from_secs(5);
    assert_eq!(interval(true, &Want::Text { worktree: None }, every), FULL);
    assert_eq!(
        interval(false, &Want::Text { worktree: None }, every),
        every
    );
    assert_eq!(
        interval(
            true,
            &Want::Changes {
                worktree: PathBuf::from("wt"),
                base: None
            },
            every
        ),
        every
    );
}

// FILES-109: while no limit holds, the source does not count the folders for a start again: a
// quiet repository costs nothing each second.
#[test]
fn no_count_of_the_folders_without_a_limit() {
    let watching = Watching::new(fake::<4>(10));
    assert!(!watching.may_start_again(|| panic!("counted without a limit")));
}

// FILES-117, FILES-104: lost events hide the removals and the moves away for which the watcher
// dropped watches, and `Watching` still lists those folders. The full walk after the loss watches
// each of its folders again, once for each loss; a folder that kept its watch keeps one watch, so
// the limit does not stop the watch.
#[test]
fn a_lost_event_watches_again_the_folders_whose_watch_went() {
    let mut watching = Watching::new(fake::<7>(3));
    let folders: BTreeSet<PathBuf> = ["/r", "/r/a", "/r/b"]
        .into_iter()
        .map(PathBuf::from)
        .collect();
    watching.follow(&folders, false);
    with_fake::<7, _>(|f| {
        f.watched.remove(Path::new("/r/a"));
        f.events.as_ref().unwrap().send(Heard::Lost).unwrap();
    });
    assert!(matches!(watching.wait(Duration::from_secs(1)), Woke::Lost));
    let (_, added) = watching.follow(&folders, false);
    assert!(
        added.is_empty(),
        "only the folders of a full walk get their watches again: {added:?}"
    );
    let (msg, added) = watching.follow(&folders, true);
    assert!(msg.is_none(), "{msg:?}");
    assert_eq!(
        (added.len(), with_fake::<7, _>(|f| f.watched.clone())),
        (3, folders.clone())
    );
    let (_, again) = watching.follow(&folders, true);
    assert!(again.is_empty(), "once for each loss: {again:?}");
}

// FILES-117: after a lost event the full walk gives the watch again to a folder whose watch the
// watcher dropped while the source still listed it.
#[test]
fn the_full_walk_after_a_lost_event_watches_the_dropped_folders() {
    let root = repo("renew", &["a.md", "src/main.rs"]);
    let src = root.join("src");
    let mut inbox = source(&root, Duration::from_millis(200), fake::<8>(1_000));
    until(&mut inbox, WITHIN, |m| files(m).is_some());
    let watched = || with_fake::<8, _>(|f| f.watched.contains(&src));
    wait_until("the first follow watches src", watched);
    with_fake::<8, _>(|f| {
        f.watched.remove(&src);
        f.events.as_ref().unwrap().send(Heard::Lost).unwrap();
    });
    wait_until("the full walk after the loss watches src again", watched);
}

// ASYNC-1: a hold of the scans of the tree that goes before its test opens it, as when the test
// fails, lets the scans of its root go and leaves no hold of the root behind.
#[test]
fn a_hold_that_goes_lets_the_scans_of_its_root_go() {
    let root = env::temp_dir().join(format!("zendo-tree-hold-{}", test_folder::tag()));
    let gate = {
        let held = hold(&root);
        Gate::clone(&held.gate)
    };
    assert!(
        gate.set_within(Duration::ZERO),
        "the gate opened when the hold went"
    );
    let holds = HOLDS.lock().unwrap();
    assert!(
        !holds.iter().any(|(known, _)| *known == root),
        "no hold of the root is left"
    );
}

// ADR 0043, COMP-6: the source of the tree tells the facts of the tree, the stop of the watch at
// its limit and its failure, each through the sink of its owner.
const _: fn((Duration, Knows), Watched<Scan>, Sinks, &ToldTree, Backend) = watch_tree;
type Followed = (Option<Told>, Vec<PathBuf>);
const _: fn(&mut Watching, &BTreeSet<PathBuf>, bool) -> Followed = Watching::follow;
