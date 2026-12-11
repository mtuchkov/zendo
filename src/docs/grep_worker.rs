//! The worker thread of the find panel: the walk of the files with the rules of `[find]`, and the
//! search in the text, off the UI thread (FIND-36, FIND-39, FIND-57).
use super::{Ask, Hit, TextFiles, search};
use crate::docs::find_rules::FindRules;
use crate::text::code_kinds::CodeKinds;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;
use tokio::sync::Notify;

/// The search starts when the user stops typing for this long.
const DEBOUNCE: Duration = Duration::from_millis(100);

/// What the worker sends.
#[derive(Debug)]
pub enum Out {
    /// The rules of `[find]`, read again at each walk before the files (FIND-57); `open` is the
    /// number of the open of the panel that asked for the walk, as for `Files` and `Code`.
    Rules { open: u64, rules: Box<FindRules> },
    /// The files of the repository, for the search by path while the panel is open (FIND-39).
    Files { open: u64, files: Vec<PathBuf> },
    /// Which files are code, when the walk read the syntaxes (FIND-50).
    Code { open: u64, code: CodeKinds },
    /// The matches in the text for the query with this number.
    Hits { seq: u64, hits: Vec<Hit> },
}

/// Where the walk reads the rules of `[find]`: the folder of the locks, the config file and the
/// profile of the run (FIND-57).
#[derive(Clone, Debug)]
pub struct Settings {
    pub locks: PathBuf,
    pub config: PathBuf,
    pub profile: Option<String>,
}

enum Job {
    /// The roots to walk, the folder of the syntax plugins, and the settings (FIND-57).
    Walk((Vec<PathBuf>, PathBuf, u64), Option<Settings>),
    Search(u64, Ask),
}

/// The worker thread of the find panel. The UI thread never waits for it.
pub struct Worker {
    jobs: mpsc::Sender<Job>,
    out: mpsc::Receiver<Out>,
    seq: Arc<AtomicU64>,
}

impl Worker {
    /// Start the thread; `wake` tells the event loop that results are there; `walk` lists the
    /// files of the roots: `grep::walk`, or a slow one of a test.
    pub fn start(wake: Arc<Notify>, walk: Walk) -> Self {
        let (jobs, rx) = mpsc::channel();
        let (tx, out) = mpsc::channel();
        let seq = Arc::new(AtomicU64::new(0));
        let g = seq.clone();
        std::thread::spawn(move || run(&rx, &tx, &g, (&wake, walk)));
        Self { jobs, out, seq }
    }

    /// Walk the roots again: the panel opens (FIND-39).
    /// The roots, the folder of the syntax plugins and the number of the open of the panel.
    pub fn walk(&self, (roots, plugins, open): (Vec<PathBuf>, PathBuf, u64), settings: Option<Settings>) {
        let _ = self.jobs.send(Job::Walk((roots, plugins, open), settings));
    }

    /// Search for the query with the number `seq`; the search of an older number stops (FIND-40).
    pub fn search(&self, seq: u64, ask: Ask) {
        self.seq.store(seq, Ordering::SeqCst);
        let _ = self.jobs.send(Job::Search(seq, ask));
    }

    /// No search for now: the running one stops.
    pub fn stop(&self, seq: u64) {
        self.seq.store(seq, Ordering::SeqCst);
    }

    /// What the worker sent, without a wait.
    pub fn poll(&self) -> Vec<Out> {
        self.out.try_iter().collect()
    }

    /// Wait for the next answer, for tests and benchmarks.
    pub fn wait(&self, timeout: Duration) -> Option<Out> {
        self.out.recv_timeout(timeout).ok()
    }
}

/// The walk of the files of roots.
pub type Walk = fn(&[PathBuf]) -> Vec<PathBuf>;

/// The rules of `[find]` of the layers of the settings, read again at each walk (FIND-57).
fn find_rules(s: &Settings) -> FindRules {
    FindRules::of(&crate::setup::config::layers::load_in(&s.locks, &s.config, s.profile.as_deref()).cfg.find.unwrap_or_default())
}

/// The path of `p` as the rules match it: from the root of the repository, the first root; a file
/// of another root, the notes repo, as `notes/…` (FIND-56).
pub(super) fn shown_of(roots: &[PathBuf], p: &Path) -> String {
    let (first, rest) = roots.split_first().map_or((None, &[][..]), |(f, r)| (Some(f), r));
    if let Some(rel) = first.and_then(|r| p.strip_prefix(r).ok()) {
        return rel.to_string_lossy().into_owned();
    }
    rest.iter().find_map(|r| p.strip_prefix(r).ok()).map_or_else(|| p.to_string_lossy().into_owned(), |rel| format!("notes/{}", rel.to_string_lossy()))
}

fn run(jobs: &mpsc::Receiver<Job>, out: &mpsc::Sender<Out>, seq: &AtomicU64, (wake, walk): (&Notify, Walk)) {
    let (mut files, mut text) = (Vec::new(), TextFiles::default());
    let mut pending: Option<(u64, Ask)> = None;
    loop {
        let job = match pending {
            Some(_) => match jobs.recv_timeout(DEBOUNCE) {
                Ok(j) => Some(j),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            },
            None => match jobs.recv() {
                Ok(j) => Some(j),
                Err(_) => return,
            },
        };
        let sent = match job {
            Some(Job::Walk((roots, plugins, open), settings)) => {
                let rules = settings.as_ref().map(find_rules).unwrap_or_default();
                // The recent files wait for the rules, not for the walk (FIND-52).
                if out.send(Out::Rules { open, rules: Box::new(rules.clone()) }).is_err() {
                    return;
                }
                wake.notify_one();
                let shown = |p: &Path| shown_of(&roots, p);
                files = walk(&roots).into_iter().filter(|p| !rules.excluded(&shown(p))).collect();
                text.included = files.iter().filter(|p| rules.included(&shown(p))).cloned().collect();
                // The search by path does not wait for the syntaxes.
                let sent = out.send(Out::Files { open, files: files.clone() });
                wake.notify_one();
                text.code = CodeKinds::load(&plugins);
                sent.and_then(|()| out.send(Out::Code { open, code: text.code.clone() }))
            }
            Some(Job::Search(g, ask)) => {
                pending = Some((g, ask));
                continue;
            }
            None => {
                let Some((g, ask)) = pending.take() else { continue };
                let Some(hits) = search(&files, &ask, &text, &|| seq.load(Ordering::SeqCst) != g) else { continue };
                out.send(Out::Hits { seq: g, hits })
            }
        };
        if sent.is_err() {
            return;
        }
        wake.notify_one();
    }
}

