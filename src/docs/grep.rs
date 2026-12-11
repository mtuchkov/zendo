//! The search of the find panel, off the UI thread, with the search engine of ripgrep (ADR 0017):
//! one worker walks the repository when the panel opens and searches the text of the files on the
//! disk for each query. It keeps no copy of the text (FIND-36 to FIND-40).
use crate::text::code_kinds::CodeKinds;

#[path = "grep_file.rs"]
mod file;
use grep_regex::{RegexMatcher, RegexMatcherBuilder};
use grep_searcher::{BinaryDetection, SearcherBuilder};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;
use tokio::sync::Notify;

/// The form of a requirement ID when `project-structure.toml` sets no tag pattern (FIND-34).
pub const DEFAULT_ID: &str = "[A-Z][A-Z0-9]*-[0-9]+";
/// The search starts when the user stops typing for this long.
const DEBOUNCE: Duration = Duration::from_millis(100);

/// A line with a match.
#[derive(Clone, Debug)]
pub struct Snippet {
    /// The line in the file, from 0.
    pub line: usize,
    pub text: String,
    /// Byte ranges of the matches in `text`.
    pub hits: Vec<(usize, usize)>,
}

/// A file with matches in its text.
#[derive(Clone, Debug)]
pub struct Hit {
    pub path: PathBuf,
    /// The number of matches: of the text in each line, or of the lines with the tag or the ID.
    pub count: usize,
    /// For an ID: the file has the whole ID, not only an ID that starts with it.
    pub exact: bool,
    /// Up to two lines, not the title line.
    pub snippets: Vec<Snippet>,
}

/// What to look for in the text.
#[derive(Clone, Debug)]
pub enum Ask {
    /// The query in the markdown and the code files: plain text, or a regular expression (FIND-49).
    Text { query: String, regex: bool },
    /// A tag that starts with the word, in markdown files (FIND-33).
    Tag(String),
    /// Lines that follow one another, a `⏎` between two lines of the query, in the markdown and the
    /// code files (FIND-20, FIND-53).
    Lines(String),
    /// A requirement ID of one of the patterns that starts with the word, in every text file
    /// (FIND-32, FIND-34).
    Id { word: String, patterns: Vec<regex::Regex> },
}

impl Ask {
    /// The expression that finds the candidate lines; the line test of `Tag` and `Id` comes after
    /// it.
    fn source(&self) -> String {
        match self {
            Ask::Text { query, regex: true } => query.clone(),
            Ask::Text { query, .. } => regex::escape(query),
            Ask::Tag(w) => format!("#{}", regex::escape(w)),
            Ask::Id { word, .. } => regex::escape(word),
            // The words of the first line of the query mark the match, with any white space between.
            Ask::Lines(q) => first_words(q).map(regex::escape).collect::<Vec<_>>().join(r"\s+"),
        }
    }

    /// The marks of a match in a line, without regard to letter case; None for a bad expression.
    pub fn mark(&self) -> Option<regex::Regex> {
        let source = self.source();
        (!source.is_empty()).then(|| regex::RegexBuilder::new(&source).case_insensitive(true).build().ok()).flatten()
    }

    /// Whether the search reads the file `p`: an ID every file, a tag the markdown files only (a
    /// file of code has no tags, FIND-33), the text the markdown and the code files (FIND-49).
    fn reads(&self, p: &Path, code: &CodeKinds) -> bool {
        match self {
            Ask::Id { .. } => true,
            Ask::Tag(_) => is_md(p),
            _ => is_md(p) || code.is_code(p),
        }
    }
}

/// Every file under the roots that git does not ignore, outside hidden folders, sorted by path, with
/// no limit on the number (FIND-67); no backup `name~~` of zendo (WRITE-24).
pub fn walk(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = roots
        .iter()
        .flat_map(|r| ignore::WalkBuilder::new(r).hidden(true).git_ignore(true).require_git(false).build().flatten())
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()) && !crate::atomic::is_backup(e.path()))
        .map(ignore::DirEntry::into_path)
        .collect();
    files.sort();
    files
}

fn is_md(p: &Path) -> bool {
    p.extension().is_some_and(|e| e == "md")
}

/// The files with a match, in parallel: the markdown files, the code files of `code` (FIND-49), and
/// for an ID every file; None when `stop` says the search is old.
pub fn search(files: &[PathBuf], ask: &Ask, code: &CodeKinds, stop: &(dyn Fn() -> bool + Sync)) -> Option<Vec<Hit>> {
    let Some(matcher) = prefilter(ask) else { return Some(Vec::new()) };
    let mark = ask.mark();
    let todo: Vec<&PathBuf> = files.iter().filter(|p| ask.reads(p, code)).collect();
    let out = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 8);
    // Each thread takes the next file, so that a folder of large files does not load one thread.
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let mut searcher = SearcherBuilder::new().binary_detection(BinaryDetection::quit(0)).line_number(true).build();
                while let Some(p) = todo.get(next.fetch_add(1, Ordering::Relaxed)).filter(|_| !stop()) {
                    if let Some(hit) = file::search_file(&mut searcher, &matcher, (ask, mark.as_ref()), p, is_md(p)) {
                        out.lock().expect("no panic holds the lock").push(hit);
                    }
                }
            });
        }
    });
    (!stop()).then(|| out.into_inner().expect("no panic holds the lock"))
}

/// The words of the first line of a query across lines, without the marks of headings, quotes,
/// lists and numbered lists, as the search of lines reads a line (FIND-20).
fn first_words(q: &str) -> std::str::SplitWhitespace<'_> {
    let numbered = |w: &str| w.strip_suffix(['.', ')']).is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    // The marks stand only at the start of the line, as the search of lines reads them.
    let mut line = q.split(crate::docs::search::NEW_LINE).next().unwrap_or("").trim_start();
    loop {
        let rest = line.trim_start_matches(['#', '>', '-', '*', '+', '•']).trim_start();
        let rest = rest.split_whitespace().next().filter(|w| numbered(w)).map_or(rest, |w| rest[w.len()..].trim_start());
        if rest.len() == line.len() {
            return line.split_whitespace();
        }
        line = rest;
    }
}

/// The matcher of the candidate files. For a query across lines it is the longest word of its
/// first line without the marks of headings, quotes and lists, as the search of lines reads a line
/// without white space and marks (FIND-20).
fn prefilter(ask: &Ask) -> Option<RegexMatcher> {
    let source = match ask {
        Ask::Lines(q) => regex::escape(first_words(q).max_by_key(|w| w.chars().count()).unwrap_or("")),
        _ => ask.source(),
    };
    RegexMatcherBuilder::new().case_insensitive(true).build(&source).ok()
}

/// What the worker sends.
#[derive(Debug)]
pub enum Out {
    /// The files of the repository, for the search by path while the panel is open (FIND-39).
    Files(Vec<PathBuf>),
    /// The matches in the text for the query with this number.
    Hits { seq: u64, hits: Vec<Hit> },
}

enum Job {
    /// The roots to walk, and the folder of the syntax plugins (FIND-57).
    Walk(Vec<PathBuf>, PathBuf),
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
    pub fn walk(&self, roots: Vec<PathBuf>, plugins: PathBuf) {
        let _ = self.jobs.send(Job::Walk(roots, plugins));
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

fn run(jobs: &mpsc::Receiver<Job>, out: &mpsc::Sender<Out>, seq: &AtomicU64, (wake, walk): (&Notify, Walk)) {
    let (mut files, mut code) = (Vec::new(), CodeKinds::default());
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
            Some(Job::Walk(roots, plugins)) => {
                files = walk(&roots);
                // The search by path does not wait for the syntaxes.
                let sent = out.send(Out::Files(files.clone()));
                wake.notify_one();
                code = CodeKinds::load(&plugins);
                sent
            }
            Some(Job::Search(g, ask)) => {
                pending = Some((g, ask));
                continue;
            }
            None => {
                let Some((g, ask)) = pending.take() else { continue };
                let Some(hits) = search(&files, &ask, &code, &|| seq.load(Ordering::SeqCst) != g) else { continue };
                out.send(Out::Hits { seq: g, hits })
            }
        };
        if sent.is_err() {
            return;
        }
        wake.notify_one();
    }
}

#[cfg(test)]
#[path = "grep_tests.rs"]
mod tests;
