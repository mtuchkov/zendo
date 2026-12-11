use super::*;
use crate::runtime::tree_watcher::{Heard, Refused, Watcher};
use crate::runtime::tree_watching::Watching;
use std::sync::mpsc::Sender;
use crate::testing::waits::{WITHIN, wait_until};
use crate::testing::within_three_runs_now;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc::UnboundedReceiver;

/// A folder of its own for a test, with its files; what an interrupted run left goes first.
fn repo(name: &str, files: &[&str]) -> PathBuf {
    let root = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-tree-watch-{name}-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&root);
    for f in files {
        std::fs::create_dir_all(root.join(f).parent().unwrap()).unwrap();
        std::fs::write(root.join(f), "text\n").unwrap();
    }
    std::fs::write(root.join(".gitignore"), "build/\n").unwrap();
    root
}

/// The source of the tree of the text view of `root`, on a thread of its own.
fn source(root: &Path, every: Duration, backend: Backend) -> UnboundedReceiver<Msg> {
    let scan = Scan { root: root.to_path_buf(), want: Want::Text { worktree: None }, notes: None, named: Vec::new() };
    let (sink, inbox) = tokio::sync::mpsc::unbounded_channel();
    let watched = Arc::new(Mutex::new(Some(scan)));
    std::thread::spawn(move || watch_tree(every, watched, sink, &ToldTree::default(), backend));
    inbox
}

/// The messages of the source until `done` says so, at most `most`: a poll that names no failure,
/// for a bound of a requirement, or `WITHIN`.
fn until(inbox: &mut UnboundedReceiver<Msg>, most: Duration, mut done: impl FnMut(&Msg) -> bool) -> Vec<Msg> {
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
            Err(_) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
    got
}

fn files(msg: &Msg) -> Option<Vec<String>> {
    let Msg::TreeScanned(found) = msg else { return None };
    Some(found.files.iter().map(|p| p.display().to_string()).collect())
}

/// What a backend of a test does: the folders that it watches, its limit, its events.
#[derive(Default)]
struct Fake {
    watched: BTreeSet<PathBuf>,
    limit: u64,
    starts: usize,
    events: Option<Sender<Heard>>,
}

static FAKES: [Mutex<Option<Fake>>; 5] = [Mutex::new(None), Mutex::new(None), Mutex::new(None), Mutex::new(None), Mutex::new(None)];

struct FakeWatcher<const N: usize>;

impl<const N: usize> Watcher for FakeWatcher<N> {
    fn watch(&mut self, folder: &Path) -> Result<(), Refused> {
        let mut fake = FAKES[N].lock().unwrap();
        let fake = fake.as_mut().unwrap();
        if fake.watched.len() as u64 >= fake.limit {
            return Err(Refused::Limit);
        }
        fake.watched.insert(folder.to_path_buf());
        Ok(())
    }

    fn unwatch(&mut self, folder: &Path) {
        FAKES[N].lock().unwrap().as_mut().unwrap().watched.remove(folder);
    }
}

fn fake<const N: usize>(limit: u64) -> Backend {
    *FAKES[N].lock().unwrap() = Some(Fake { limit, ..Fake::default() });
    let start = || {
        let (tell, heard) = std::sync::mpsc::channel();
        let mut fake = FAKES[N].lock().unwrap();
        let fake = fake.as_mut().unwrap();
        (fake.watched, fake.starts, fake.events) = (BTreeSet::new(), fake.starts + 1, Some(tell));
        Ok((Box::new(FakeWatcher::<N>) as Box<dyn Watcher>, heard))
    };
    Backend { start, limit: || FAKES[N].lock().unwrap().as_ref().map(|f| f.limit) }
}

fn with_fake<const N: usize, T>(read: impl FnOnce(&mut Fake) -> T) -> T {
    read(FAKES[N].lock().unwrap().as_mut().unwrap())
}

/// The folders that the watches of the system of the test `N` watch, in the order of the calls:
/// each test watches a folder of its own.
static SPIED: [Mutex<Vec<PathBuf>>; 2] = [Mutex::new(Vec::new()), Mutex::new(Vec::new())];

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
    Backend { start, limit: Backend::system().limit }
}

/// Waits until the watch of the system of the test `N` watches `folder` for the `times`th time.
fn watches<const N: usize>(folder: &Path, times: usize) {
    wait_until(&format!("the watch of {} number {times}", folder.display()), || SPIED[N].lock().unwrap().iter().filter(|f| *f == folder).count() >= times);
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
        assert_eq!(first.iter().find_map(files), Some(vec!["a.md".to_string(), "src/main.rs".to_string()]));
        [root.clone(), root.join("src")].iter().for_each(|folder| watches::<0>(folder, 1));
        std::fs::write(root.join("src/new.rs"), "fn new() {}\n").unwrap();
        std::fs::remove_file(root.join("a.md")).unwrap();
        let want = vec!["src/main.rs".to_string(), "src/new.rs".to_string()];
        let got = until(&mut inbox, Duration::from_secs(2), |m| files(m).as_ref() == Some(&want));
        (got.iter().rev().find_map(files) == Some(want)).then_some(()).ok_or_else(|| format!("not within 2 seconds: {got:?}"))
    });
}

// FILES-102: the folders that git ignores and the hidden folders get no watch.
#[test]
fn ignored_and_hidden_folders_get_no_watch() {
    let root = repo("ignored", &["src/main.rs", "docs/a.md", "build/out.rs", ".cache/x.md"]);
    let mut inbox = source(&root, Duration::from_secs(30), fake::<0>(1_000));
    until(&mut inbox, WITHIN, |m| files(m).is_some());
    // The watch takes the folders in their order: `src` is the last one.
    wait_until("the watch of src", || with_fake::<0, _>(|f| f.watched.contains(&root.join("src"))));
    let watched: BTreeSet<PathBuf> = with_fake::<0, _>(|f| f.watched.iter().filter(|p| p.starts_with(&root)).cloned().collect());
    assert_eq!(watched, BTreeSet::from([root.clone(), root.join("docs"), root.join("src")]));
}

// FILES-104: the limit stops the watch: the tree walks at its interval and the source tells the
// limit once, and starts no new watch while the limit stays.
#[test]
fn the_limit_walks_and_asks_once() {
    let root = repo("limit", &["a.md", "src/main.rs", "docs/b.md"]);
    let mut inbox = source(&root, Duration::from_millis(200), fake::<1>(2));
    let first = until(&mut inbox, WITHIN, |m| matches!(m, Msg::TreeWatchLimit { .. }));
    assert!(matches!(first.last(), Some(Msg::TreeWatchLimit { folders, limit: Some(2) }) if *folders >= 3), "{first:?}");
    std::fs::write(root.join("src/new.rs"), "fn new() {}\n").unwrap();
    let got = until(&mut inbox, WITHIN, |m| files(m).is_some_and(|f| f.contains(&"src/new.rs".to_string())));
    assert!(got.iter().filter_map(files).any(|f| f.contains(&"src/new.rs".to_string())), "the walk shows the file: {got:?}");
    assert!(!got.iter().any(|m| matches!(m, Msg::TreeWatchLimit { .. })), "one question: {got:?}");
    assert_eq!(with_fake::<1, _>(|f| f.starts), 1, "no new watch while the limit stays");
}

// FILES-109: when the limit grows to the folders of the tree, the watch starts again.
#[test]
fn a_higher_limit_starts_the_watch_again() {
    let root = repo("higher", &["a.md", "src/main.rs"]);
    let mut inbox = source(&root, Duration::from_millis(200), fake::<3>(1));
    until(&mut inbox, WITHIN, |m| matches!(m, Msg::TreeWatchLimit { .. }));
    with_fake::<3, _>(|f| f.limit = 100);
    wait_until("a higher limit starts the watch again", || with_fake::<3, _>(|f| f.starts) >= 2 && with_fake::<3, _>(|f| f.watched.contains(&root.join("src"))));
    assert_eq!(with_fake::<3, _>(|f| (f.starts, f.watched.contains(&root.join("src")))), (2, true), "a higher limit starts the watch again");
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
        std::fs::remove_dir_all(root.join("src/gen")).unwrap();
        std::fs::create_dir_all(root.join("src/gen")).unwrap();
        let empty = until(&mut inbox, WITHIN, |m| files(m).is_some_and(|f| f.is_empty()));
        assert!(empty.iter().filter_map(files).any(|f| f.is_empty()), "the walk after the burst: {empty:?}");
        watches::<1>(&root.join("src/gen"), 2);
        std::fs::write(root.join("src/gen/b.rs"), "fn b() {}\n").unwrap();
        let want = vec!["src/gen/b.rs".to_string()];
        let got = until(&mut inbox, Duration::from_secs(2), |m| files(m).as_ref() == Some(&want));
        (got.iter().rev().find_map(files) == Some(want)).then_some(()).ok_or_else(|| format!("not within 2 seconds: {got:?}"))
    });
}

/// What a source of the tree of `root` knows after its full walk, and its queue.
fn known(root: &Path, notes: Option<PathBuf>) -> (Known, ToldTree, UnboundedReceiver<Msg>, tokio::sync::mpsc::UnboundedSender<Msg>) {
    let scan = Scan { root: root.to_path_buf(), want: Want::Text { worktree: None }, notes, named: Vec::new() };
    let (sink, inbox) = tokio::sync::mpsc::unbounded_channel();
    let told = ToldTree::default();
    (full(&told, &sink, scan, 1), told, inbox, sink)
}

// FILES-103: a change walks again only the folders of its paths: a new file in `src` and a file
// gone from the root walk `src` and the root.
#[test]
fn a_change_walks_only_its_folders() {
    let root = repo("only", &["a.md", "src/main.rs", "docs/b.md"]);
    let (k, told, mut inbox, sink) = known(&root, None);
    std::fs::write(root.join("src/new.rs"), "fn new() {}\n").unwrap();
    std::fs::remove_file(root.join("a.md")).unwrap();
    let k = k.change(&told, &sink, &BTreeSet::from([root.join("src/new.rs"), root.join("a.md")]), (Duration::from_secs(5), &mut 1));
    assert_eq!(k.last_walk, [PathBuf::new(), PathBuf::from("src")]);
    let got = until(&mut inbox, WITHIN, |m| files(m).is_some_and(|f| f.contains(&"src/new.rs".to_string())));
    assert_eq!(got.iter().rev().find_map(files), Some(vec!["docs/b.md".to_string(), "src/main.rs".to_string(), "src/new.rs".to_string()]));
}

// FILES-101, FILES-103: a folder that another takes the place of is walked whole: the files of a
// folder renamed onto an empty one show at once, as a full walk shows them.
#[test]
fn a_folder_renamed_onto_another_shows_its_files() {
    let root = repo("onto", &["a.md", "docs/b.md"]);
    std::fs::create_dir_all(root.join("empty")).unwrap();
    let (k, told, mut inbox, sink) = known(&root, None);
    std::fs::rename(root.join("docs"), root.join("empty")).unwrap();
    let _ = k.change(&told, &sink, &BTreeSet::from([root.join("docs"), root.join("empty")]), (Duration::from_secs(5), &mut 1));
    let got = until(&mut inbox, Duration::from_secs(1), |m| files(m).is_some_and(|f| f.contains(&"empty/b.md".to_string())));
    assert_eq!(got.iter().rev().find_map(files), Some(vec!["a.md".to_string(), "empty/b.md".to_string()]));
}

// FILES-103: a lost event, a change of the rules of git or of the changed view makes a full walk,
// at most once an interval; the folders of the notes and of the rules are watched too.
#[test]
fn a_full_walk_waits_for_its_interval() {
    let root = repo("interval", &["a.md"]);
    std::fs::create_dir_all(root.join(".git/info")).unwrap();
    std::fs::create_dir_all(root.join("notes/sub")).unwrap();
    let (k, told, _inbox, sink) = known(&root, Some(root.join("notes")));
    let folders = k.folders();
    assert!(folders.contains(&root.join("notes/sub")) && folders.contains(&root.join(".git/info")), "{folders:?}");
    let k = k.change(&told, &sink, &BTreeSet::from([root.join(".git/info/exclude")]), (Duration::from_secs(5), &mut 1));
    assert!(!k.due(FULL) && k.left(FULL) > Duration::from_secs(4), "a full walk, after the interval");
    let k = k.full_after(Duration::ZERO);
    assert!(k.due(FULL));
}

// FILES-103: a lost event makes a full walk, which sees a change that no event told.
#[test]
fn a_lost_event_walks_all() {
    let root = repo("lost", &["a.md"]);
    let mut inbox = source(&root, Duration::from_millis(200), fake::<2>(1_000));
    until(&mut inbox, WITHIN, |m| files(m).is_some());
    std::fs::write(root.join("b.md"), "b\n").unwrap();
    with_fake::<2, _>(|f| f.events.as_ref().map(|tell| tell.send(Heard::Lost)));
    let got = until(&mut inbox, WITHIN, |m| files(m).is_some_and(|f| f.len() == 2));
    assert_eq!(got.iter().rev().find_map(files), Some(vec!["a.md".to_string(), "b.md".to_string()]));
}

// FILES-103: while the watch works the full walk comes once a minute; the changed view asks git at
// each interval, since a change of the text of a file gives no event of a folder.
#[test]
fn the_changed_view_asks_git_at_each_interval() {
    let every = Duration::from_secs(5);
    assert_eq!(interval(true, &Want::Text { worktree: None }, every), FULL);
    assert_eq!(interval(false, &Want::Text { worktree: None }, every), every);
    assert_eq!(interval(true, &Want::Changes { worktree: PathBuf::from("wt"), base: None }, every), every);
}

// FILES-109: while no limit holds, the source does not count the folders for a start again: a
// quiet repository costs nothing each second.
#[test]
fn no_count_of_the_folders_without_a_limit() {
    let watching = Watching::new(fake::<4>(10));
    assert!(!watching.may_start_again(|| panic!("counted without a limit")));
}
