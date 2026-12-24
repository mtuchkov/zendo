//! The worker thread of the find panel: the walk of the files with the rules of `[find]`, and the
//! search in the text, off the UI thread (FIND-36, FIND-39, FIND-57).
use super::pages::{Kinds, Ordered, Pager};
use super::{TextFiles, search};
use crate::core::shared::find_grep::{Ask, DirAsk, Out};
use crate::core::shared::find_rules::FindRules;
use crate::runtime::platform::syntax_load;
use crate::setup::config::layers;
use crate::text::code_kinds::CodeKinds;
use crate::text::find_member::shown_of;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;
use tokio::sync::Notify;

/// The search starts when the user stops typing for this long.
const DEBOUNCE: Duration = Duration::from_millis(100);

/// Where the walk reads the rules of `[find]`: the folder of the locks, the config file and the
/// files of the run over it (FIND-57, REPO-1).
#[derive(Clone, Debug)]
pub struct Settings {
    pub locks: PathBuf,
    pub config: PathBuf,
    pub layers: layers::Sources,
}

enum Job {
    /// The roots to walk, the notes folders, the folder of the syntax plugins, and the settings
    /// (FIND-57).
    Walk(Where, Option<Settings>),
    /// A query, and for dir its first page (FIND-62).
    Search(u64, Ask, Option<DirAsk>),
    /// The next page of dir of the query with this number: the mode in view, the number of its
    /// files, the number of this `more`, and the place where the page starts (FIND-66, FIND-74,
    /// FIND-75).
    More(u64, usize, usize, u64, usize),
    /// The panel closed: the worker forgets the files and the search of dir (ADR 0038).
    Close,
}

/// What a walk walks: the roots, the notes folders, the folder of the syntax plugins, and the
/// number of the open of the panel.
pub type Where = (Vec<PathBuf>, Vec<PathBuf>, PathBuf, u64);

/// The worker thread of the find panel. The UI thread never waits for it.
pub struct Worker {
    jobs: mpsc::Sender<Job>,
    out: mpsc::Receiver<Out>,
    seq: Arc<AtomicU64>,
    /// The number of the first `more` that still counts: a mode change stops the older ones.
    fill: Arc<AtomicU64>,
}

impl Worker {
    /// Start the thread; `wake` tells the event loop that results are there; `walk` lists the
    /// files of the roots: `find::walk`, or a slow one of a test.
    pub fn start(wake: Arc<Notify>, walk: Walk) -> Self {
        let (jobs, rx) = mpsc::channel();
        let (tx, out) = mpsc::channel();
        let (seq, fill) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicU64::new(0)));
        let (g, f) = (seq.clone(), fill.clone());
        thread::spawn(move || run(&rx, &tx, (&g, &f), (&wake, walk)));
        Self {
            jobs,
            out,
            seq,
            fill,
        }
    }

    /// Walk the roots again: the panel opens (FIND-39).
    pub fn walk(&self, at: Where, settings: Option<Settings>) {
        let _ = self.jobs.send(Job::Walk(at, settings));
    }

    /// Search for the query with the number `seq`, in dir by pages (FIND-62); the search of an
    /// older number stops (FIND-40).
    pub fn search(&self, seq: u64, ask: Ask, dir: Option<DirAsk>) {
        self.seq.store(seq, Ordering::SeqCst);
        let _ = self.jobs.send(Job::Search(seq, ask, dir));
    }

    /// The next page of dir of the query `seq`: `want` more files of the mode `view` from the place
    /// `place` in the order of dir; `fill` numbers this `more` (FIND-66, FIND-74, FIND-75).
    pub fn more(&self, seq: u64, view: usize, want: usize, fill: u64, place: usize) {
        let _ = self.jobs.send(Job::More(seq, view, want, fill, place));
    }

    /// The mode in view changed: each `more` before the number `fill` stops, and sends no page
    /// unless it was sent already (FIND-75).
    pub fn halt(&self, fill: u64) {
        self.fill.fetch_max(fill, Ordering::SeqCst);
    }

    /// No search for now: the running one stops.
    pub fn stop(&self, seq: u64) {
        self.seq.store(seq, Ordering::SeqCst);
    }

    /// The panel closed: the search stops, and the worker forgets the files (ADR 0038).
    pub fn close(&self, seq: u64) {
        self.stop(seq);
        let _ = self.jobs.send(Job::Close);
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
    FindRules::of(
        &layers::load_in(&s.locks, &s.config, &s.layers)
            .cfg
            .find
            .unwrap_or_default(),
    )
}

/// What the worker keeps between its jobs: the files of the last walk and how the search reads
/// them, and the query of the search of dir; the panel keeps the place of its stop.
#[derive(Default)]
struct State {
    roots: Vec<PathBuf>,
    notes: Vec<PathBuf>,
    files: Arc<[PathBuf]>,
    text: TextFiles,
    rules: FindRules,
    /// The files in the order of dir, made at the first search of dir after a walk.
    ordered: Option<Ordered>,
    pager: Option<Pager>,
}

impl State {
    /// The walk of the roots with the rules of `[find]`; the rules, the files and the kinds go out
    /// as they come (FIND-39, FIND-52, FIND-57).
    fn walk(
        &mut self,
        (roots, notes, plugins, open): Where,
        settings: Option<&Settings>,
        (out, wake, walk): (&mpsc::Sender<Out>, &Notify, Walk),
    ) -> Result<(), mpsc::SendError<Out>> {
        let rules = settings.map(find_rules).unwrap_or_default();
        // The recent files wait for the rules, not for the walk (FIND-52).
        out.send(Out::Rules {
            open,
            rules: Box::new(rules.clone()),
        })?;
        wake.notify_one();
        let shown = |p: &Path| shown_of(&roots, p);
        self.files = walk(&roots)
            .into_iter()
            .filter(|p| !rules.excluded(&shown(p)))
            .collect::<Vec<_>>()
            .into();
        self.text.included = self
            .files
            .iter()
            .filter(|p| rules.included(&shown(p)))
            .cloned()
            .collect();
        let lower = self.files.iter().map(|p| shown(p).to_lowercase()).collect();
        (self.roots, self.notes, self.rules, self.ordered, self.pager) =
            (roots, notes, rules, None, None);
        // The search by path does not wait for the syntaxes.
        out.send(Out::Files {
            open,
            files: self.files.to_vec(),
            lower,
        })?;
        wake.notify_one();
        self.text.code = CodeKinds::known(&syntax_load::load_plugins(&plugins).0);
        out.send(Out::Code {
            open,
            code: self.text.code.clone(),
        })
    }

    /// The first page of a new query of dir, or the next page of the query `seq`, from the place
    /// `from`; None for a query that is old or stopped (FIND-40, FIND-62, FIND-66, FIND-74).
    fn page(
        &mut self,
        (seq, fill): (u64, Option<u64>),
        (from, view, want): (usize, usize, usize),
        stop: &(dyn Fn() -> bool + Sync),
    ) -> Option<Out> {
        let roots = &self.roots;
        let ordered = self
            .ordered
            .get_or_insert_with(|| Ordered::of(&self.files, |p| shown_of(roots, p)));
        let pager = self.pager.as_ref().filter(|p| p.seq == seq)?;
        let kinds = Kinds {
            files: &self.files,
            roots: &self.roots,
            rules: &self.rules,
            text: &self.text,
            notes: &self.notes,
        };
        let page = pager.next(ordered, &kinds, (from, view, want), stop)?;
        Some(Out::Page {
            seq,
            fill,
            from,
            to: page.to,
            paths: page.paths,
            hits: page.hits,
            end: page.end,
        })
    }
}

fn run(
    jobs: &mpsc::Receiver<Job>,
    out: &mpsc::Sender<Out>,
    (seq, fill): (&AtomicU64, &AtomicU64),
    (wake, walk): (&Notify, Walk),
) {
    let mut state = State::default();
    let mut pending: Option<(u64, Ask, Option<DirAsk>)> = None;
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
        let old = |g: u64| move || seq.load(Ordering::SeqCst) != g;
        let sent = match job {
            Some(Job::Walk(at, settings)) => state.walk(at, settings.as_ref(), (out, wake, walk)),
            Some(Job::Search(g, ask, dir)) => {
                pending = Some((g, ask, dir));
                continue;
            }
            Some(Job::More(g, view, want, f, from)) => {
                let left = move || old(g)() || fill.load(Ordering::SeqCst) > f;
                match state.page((g, Some(f)), (from, view, want), &left) {
                    Some(o) => out.send(o),
                    None if left() => continue,
                    // A page of the query of now that the worker cannot serve is the end (FIND-76).
                    None => out.send(Out::Page {
                        seq: g,
                        fill: Some(f),
                        from,
                        to: from,
                        paths: Vec::new(),
                        hits: Vec::new(),
                        end: true,
                    }),
                }
            }
            Some(Job::Close) => {
                (state, pending) = (State::default(), None);
                continue;
            }
            None => {
                let Some((g, ask, dir)) = pending.take() else {
                    continue;
                };
                let found = match dir {
                    Some(dir) => {
                        state.pager = Some(Pager::new(g, ask));
                        state.page((g, None), (0, dir.view, dir.want), &old(g))
                    }
                    None => search(&state.files, &ask, &state.text, &old(g))
                        .map(|hits| Out::Hits { seq: g, hits }),
                };
                let Some(found) = found else { continue };
                out.send(found)
            }
        };
        if sent.is_err() {
            return;
        }
        wake.notify_one();
    }
}
