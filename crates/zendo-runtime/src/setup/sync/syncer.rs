//! The background sync of the notes repo.
use super::{
    Arc, AtomicBool, Duration, Instant, Mutex, Ordering, PathBuf, State, SyncLock, ahead,
    commit_step, holder, lock_path, open_conflict, pull_push_in,
};
use crate::atomic;
use std::thread::JoinHandle;
use std::{mem, thread};

/// An index.lock of another git fails this many intervals in a row before the status shows it.
const QUIET_INDEX_FAILS: u32 = 2;
/// How long the exit waits for another zendo to finish its sync.
const EXIT_WAIT: Duration = Duration::from_secs(3);

/// Hears the label of the state of the sync when it changes (ASYNC-1).
pub type Tell = Box<dyn Fn(Option<String>) + Send>;

/// The work of one interval for one location folder. The thread of a `Syncer` owns it.
pub struct Worker {
    repo: PathBuf,
    dir: PathBuf,
    message: String,
    lock: PathBuf,
    /// The folder of the lock files of the writes of zendo, which a commit holds off (WRITE-17).
    locks: PathBuf,
    state: Arc<Mutex<State>>,
    index_fails: u32,
    /// Hears each new label of the state, once a `Syncer` has one.
    tell: Arc<Mutex<Option<Tell>>>,
}

impl Worker {
    /// `lock` is the sync lock of the user: `lock_path()`, or a file of a test. The commits hold
    /// off the writes of zendo with the lock files of the user (`atomic::user_locks`).
    pub fn new(repo: PathBuf, dir: PathBuf, machine: &str, lock: PathBuf) -> Self {
        let rel = dir
            .strip_prefix(repo.join(machine))
            .unwrap_or(&dir)
            .display()
            .to_string();
        let message = format!("notes: {machine} {rel}");
        let locks = atomic::user_locks();
        Self {
            repo,
            dir,
            message,
            lock,
            locks,
            state: Arc::new(Mutex::new(State::Starting)),
            index_fails: 0,
            tell: Arc::default(),
        }
    }

    /// The worker with the lock files of the writes in `locks`: a folder of a test.
    pub fn with_locks(self, locks: PathBuf) -> Self {
        Self { locks, ..self }
    }

    pub fn state(&self) -> State {
        self.state.lock().unwrap().clone()
    }

    /// The state is `s`: a new label goes to the one that hears it (ASYNC-1). A conflict is told at
    /// each interval, also with the same text: another message may have taken the place of its
    /// label (answer of the user of 2026-12-08).
    pub(super) fn set(&self, s: State) {
        let label = s.label();
        let again = matches!(s, State::Conflict(_));
        let old = mem::replace(&mut *self.state.lock().unwrap(), s).label();
        if label != old || again {
            self.tell
                .lock()
                .unwrap()
                .iter()
                .for_each(|tell| tell(label.clone()));
        }
    }

    fn who(&self) -> String {
        self.dir.display().to_string()
    }

    /// One interval: commit, then pull and push when there is a reason to. A conflict stops the
    /// commits and the push until the user resolves it, and each interval pulls to check it
    /// (NOTESREP-3). A busy sync lock skips
    /// the interval (NOTESREP-15); an index.lock of another git shows only when it stays
    /// (NOTESREP-16); a commit that works clears an earlier failure (NOTESREP-17); while offline,
    /// each interval tries the remote again, also with nothing to push (NOTESREP-19).
    pub fn step(&mut self) {
        let state = self.state();
        let Some(_lock) = SyncLock::try_take(&self.lock, &self.who()) else {
            return;
        };
        // While a conflict is open in the repo, nothing commits; the pull says when it ends. Offline,
        // the status still shows the conflict (B4B-111).
        if open_conflict(&self.repo).is_some() {
            let pulled = pull_push_in(&self.repo, &self.locks);
            if matches!(pulled, State::Offline(_)) {
                super::conflict::recheck(&self.repo, &self.locks);
            }
            let open = open_conflict(&self.repo);
            return self.set(match (pulled, open) {
                (State::Conflict(told), _) => State::Conflict(told),
                (_, Some(told)) => State::Conflict(told),
                (pulled, None) => pulled,
            });
        }
        match commit_step(&self.repo, &self.dir, &self.message, &self.locks) {
            Err(State::Failed(e))
                if e.contains("index.lock") && self.index_fails < QUIET_INDEX_FAILS =>
            {
                self.index_fails += 1
            }
            Err(stopped) => self.set(stopped),
            Ok(made) => {
                self.index_fails = 0;
                let unsure = matches!(
                    state,
                    State::Starting | State::Failed(_) | State::Offline(_) | State::Behind(_)
                );
                if made || unsure || ahead(&self.repo) && !matches!(state, State::Local) {
                    self.set(pull_push_in(&self.repo, &self.locks));
                }
            }
        }
    }

    /// At exit: commit what is left and push (NOTESREP-8). The wait for the lock and the push are
    /// bounded, so the exit is quick; what does not get out goes with the next start.
    pub fn last(self, wait: Duration) -> State {
        let state = self.state();
        if matches!(state, State::Conflict(_)) {
            return state;
        }
        let Some(_lock) = SyncLock::take_within(&self.lock, &self.who(), wait) else {
            return State::Busy(holder(&self.lock).unwrap_or_else(|| "pid unknown".into()));
        };
        match commit_step(&self.repo, &self.dir, &self.message, &self.locks) {
            Ok(_) if ahead(&self.repo) || matches!(state, State::Starting | State::Failed(_)) => {
                pull_push_in(&self.repo, &self.locks)
            }
            Ok(_) => state,
            Err(stopped) => stopped,
        }
    }
}

/// Background sync of one location folder.
pub struct Syncer {
    state: Arc<Mutex<State>>,
    tell: Arc<Mutex<Option<Tell>>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<Worker>>,
}

impl Syncer {
    pub fn start(mut worker: Worker, every: Duration) -> Self {
        let (state, tell) = (worker.state.clone(), worker.tell.clone());
        let stop = Arc::new(AtomicBool::new(false));
        let st = stop.clone();
        let thread = thread::spawn(move || {
            worker.step();
            let mut next = Instant::now() + every;
            while !st.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(200));
                if Instant::now() >= next {
                    next = Instant::now() + every;
                    worker.step();
                }
            }
            worker
        });
        Self {
            state,
            tell,
            stop,
            thread: Some(thread),
        }
    }

    /// The sync of a location folder with the sync lock of the user (NOTESREP-15).
    pub fn of_user(repo: PathBuf, dir: PathBuf, machine: &str, every: Duration) -> Self {
        Self::start(Worker::new(repo, dir, machine, lock_path()), every)
    }

    pub fn state(&self) -> State {
        self.state.lock().unwrap().clone()
    }

    /// `tell` hears the label of the state now, when it has one, and each new label after it:
    /// the loop asks for no news (ASYNC-1).
    pub fn tell(&self, tell: Tell) {
        let mut slot = self.tell.lock().unwrap();
        if let Some(label) = self.state().label() {
            tell(Some(label));
        }
        *slot = Some(tell);
    }

    /// At exit: stop the loop, then the last commit and push of the worker.
    pub fn finish(mut self) -> State {
        self.stop.store(true, Ordering::Relaxed);
        // A thread never ends by a panic: a panic ends zendo (FAIL-9).
        match self.thread.take() {
            Some(thread) => thread
                .join()
                .expect("the thread of the sync panicked")
                .last(EXIT_WAIT),
            None => self.state(),
        }
    }
}
