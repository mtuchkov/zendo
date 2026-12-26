//! The files of a test, for each test of zendo (AGENTS.md, Tests): a folder of its own that a
//! later run can find. Its name holds no process id: it holds a number of the checkout, of the
//! test program and of the test, so a second checkout and a second test have folders of their
//! own, and the same test finds what its last run left. A lock of the folder, held while the test
//! runs, makes a second run of the same test, in another process, wait for the first. The locks of
//! a checkout are files in one folder of their own (`locks`), which a cleanup removes as a whole.
use std::cell::RefCell;
use std::collections::HashSet;
use std::fs::{File, OpenOptions, TryLockError};
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::{env, fs, thread};

/// The paths that the tests of this process took.
static TAKEN: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);

/// The paths of the test of this thread, with their locks; the end of the thread, which is the end
/// of the test, removes them, also after a failure, and then lets the locks go.
struct Owned(RefCell<Vec<(PathBuf, Option<File>)>>);

impl Drop for Owned {
    fn drop(&mut self) {
        self.0.borrow().iter().for_each(|(path, _)| remove(path));
    }
}

thread_local! {
    static OWNED: Owned = const { Owned(RefCell::new(Vec::new())) };
}

fn remove(path: &Path) {
    if path.is_dir() && !path.is_symlink() {
        let _ = fs::remove_dir_all(path);
    } else {
        let _ = fs::remove_file(path);
    }
}

/// The number of the test of this thread: of the checkout, of the test program without the
/// hash of its build, and of the name of the thread, which is the name of the test.
pub fn tag() -> u64 {
    let program = env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.file_stem()?.to_string_lossy().into_owned()))
        .unwrap_or_default();
    let program = program
        .rsplit_once('-')
        .map_or(program.as_str(), |(name, _)| name)
        .to_string();
    let test = thread::current().name().unwrap_or_default().to_string();
    BuildHasherDefault::<DefaultHasher>::default().hash_one((
        env!("CARGO_MANIFEST_DIR"),
        program,
        test,
    ))
}

/// `path` belongs to the test of this thread. At the first call for the path the test waits for a
/// run of the same test in another process to end, and removes what an interrupted earlier run left
/// there; the end of the test removes the path. It gives the path in the real folder of its parent,
/// which it makes when it is not there: the temporary folder of macOS, `/var/folders/…`, is a link
/// to `/private/var/folders/…`, and zendo names some files by their real path. The real path hides
/// two defects of zendo with a linked folder on macOS, #214 (a notes folder through a link updates
/// only at the full walk) and #215 (the message of a left backup mixes real and link paths): their
/// fixes bring back a test with a linked root.
pub fn own(path: PathBuf) -> PathBuf {
    let path = real_parent(path);
    let new = TAKEN
        .lock()
        .unwrap()
        .get_or_insert_default()
        .insert(path.clone());
    if new {
        let lock = lock(&path);
        remove(&path);
        // A thread that ends has no list any more: its path stays for the next run to remove.
        let _ = OWNED.try_with(|owned| owned.0.borrow_mut().push((path.clone(), lock)));
    }
    path
}

/// `path` in the real folder of its parent, which it makes first: a first run and a later run take
/// the lock of one path. The path stays as it is when its parent cannot be made.
fn real_parent(path: PathBuf) -> PathBuf {
    let real = |parent: &Path| {
        fs::create_dir_all(parent)
            .and_then(|()| parent.canonicalize())
            .ok()
    };
    let found = path
        .parent()
        .and_then(real)
        .zip(path.file_name())
        .map(|(p, name)| p.join(name));
    found.unwrap_or(path)
}

/// The folder of the locks of the tests of this checkout, in the temporary folder of the system
/// (D27-8).
pub fn locks() -> PathBuf {
    let checkout =
        BuildHasherDefault::<DefaultHasher>::default().hash_one(env!("CARGO_MANIFEST_DIR"));
    env::temp_dir().join(format!("zendo-test-locks-{checkout:016x}"))
}

/// The lock file of `path`, in the folder of the locks.
fn lock_of(path: &Path) -> PathBuf {
    locks().join(format!(
        "{:016x}.lock",
        BuildHasherDefault::<DefaultHasher>::default().hash_one(path)
    ))
}

/// The lock of `path`, taken when no other run holds it. The file stays: a run that waits for it
/// holds it open, and a new file would be a second lock.
fn lock(path: &Path) -> Option<File> {
    let name = lock_of(path);
    fs::create_dir_all(locks()).ok()?;
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&name)
        .ok()?;
    match file.try_lock() {
        Ok(()) => Some(file),
        Err(TryLockError::WouldBlock) => wait_for(file, name),
        Err(TryLockError::Error(_)) => None,
    }
}

/// The lock files that a thread of this process found held by another run and waits for.
static WAITING: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Takes the lock `file` at `name`, which another run holds, when that run lets it go; while the
/// thread waits, `waits_for` tells it.
fn wait_for(file: File, name: PathBuf) -> Option<File> {
    let waiting = || WAITING.lock().unwrap();
    waiting().push(name.clone());
    let locked = file.lock();
    let mut list = waiting();
    if let Some(i) = list.iter().position(|w| *w == name) {
        list.swap_remove(i);
    }
    locked.ok().map(|()| file)
}

/// True while a thread of this process waits for the lock file `lock`, which another run holds:
/// the lock holds the thread back.
#[cfg(test)]
fn waits_for(lock: &Path) -> bool {
    WAITING.lock().unwrap().iter().any(|w| w == lock)
}

/// The path `name` with the number of the test in the temporary folder of the system, owned by
/// the test (`own`).
pub fn temp(name: &str) -> PathBuf {
    own(env::temp_dir().join(format!("{name}-{:016x}", tag())))
}

/// Make `dir` a git repository as git sees one, with no program: a `.git` folder with `HEAD`,
/// `objects` and `refs` (ZENDO-8). The tests of each layer make their repositories so.
pub fn make_repo(dir: &Path) {
    let git = dir.join(".git");
    fs::create_dir_all(git.join("objects")).unwrap();
    fs::create_dir_all(git.join("refs")).unwrap();
    fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
}

#[cfg(test)]
#[path = "test_folder_tests.rs"]
mod tests;
