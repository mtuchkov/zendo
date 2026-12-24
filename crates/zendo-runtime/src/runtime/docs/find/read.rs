//! The threads that read the text of the files for one search (ADR 0017): the query compiles once,
//! and the threads stay for all the chunks of a page of dir (ADR 0038).
use super::{file, is_md};
use crate::core::shared::find_grep::{Ask, Hit};
use crate::text::find_member;
use grep_regex::{RegexMatcher, RegexMatcherBuilder};
use grep_searcher::{BinaryDetection, Searcher, SearcherBuilder};
use std::path::PathBuf;
use std::sync::{Mutex, mpsc};
use std::thread;

/// The query of a search, compiled once: the matcher of the candidate lines and the marks of a
/// match in a line.
pub(super) struct Compiled {
    matcher: RegexMatcher,
    mark: Option<regex::Regex>,
}

impl Compiled {
    /// None: the query has no matcher, so no file has a match.
    pub(super) fn of(ask: &Ask) -> Option<Self> {
        Some(Self {
            matcher: prefilter(ask)?,
            mark: ask.mark(),
        })
    }
}

/// The matcher of the candidate files. For a query across lines it is the longest word of its
/// first line without the marks of headings, quotes and lists, as the search of lines reads a line
/// without white space and marks (FIND-20).
fn prefilter(ask: &Ask) -> Option<RegexMatcher> {
    let source = match ask {
        Ask::Lines(q) => regex::escape(
            find_member::first_words(q)
                .max_by_key(|w| w.chars().count())
                .unwrap_or(""),
        ),
        _ => ask.source(),
    };
    RegexMatcherBuilder::new()
        .case_insensitive(true)
        .build(&source)
        .ok()
}

/// The threads of a search: each takes the next file that the caller gives, so that a folder of
/// large files does not load one thread.
pub(super) struct Readers<'f, 's> {
    jobs: mpsc::Sender<&'f PathBuf>,
    hits: mpsc::Receiver<Option<Hit>>,
    stop: &'s (dyn Fn() -> bool + Sync),
}

impl<'f> Readers<'f, '_> {
    /// The hits of `files`; None when `stop` says the search is old (FIND-40).
    pub(super) fn read(&self, files: impl Iterator<Item = &'f PathBuf>) -> Option<Vec<Hit>> {
        let sent = files.take_while(|p| self.jobs.send(p).is_ok()).count();
        let hits: Vec<Hit> = self.hits.iter().take(sent).flatten().collect();
        (!(self.stop)()).then_some(hits)
    }
}

/// Run `body` with the threads of a search of `ask`; they end with it.
pub(super) fn with_readers<'f, R>(
    ask: &Ask,
    query: &Compiled,
    stop: &(dyn Fn() -> bool + Sync),
    body: impl FnOnce(&Readers<'f, '_>) -> R,
) -> R {
    run_readers(
        |searcher, p| {
            file::search_file(
                searcher,
                &query.matcher,
                (ask, query.mark.as_ref()),
                p,
                is_md(p),
            )
        },
        stop,
        body,
    )
}

/// Run `body` with threads that read each file that it gives with `read_file`; they end with it.
pub(super) fn run_readers<'f, R>(
    read_file: impl Fn(&mut Searcher, &PathBuf) -> Option<Hit> + Sync,
    stop: &(dyn Fn() -> bool + Sync),
    body: impl FnOnce(&Readers<'f, '_>) -> R,
) -> R {
    let threads = thread::available_parallelism()
        .map_or(2, |n| n.get())
        .clamp(1, 8);
    let (jobs, todo) = mpsc::channel::<&'f PathBuf>();
    let (done, hits) = mpsc::channel();
    let todo = Mutex::new(todo);
    thread::scope(|s| {
        for _ in 0..threads {
            let (todo, done, read_file) = (&todo, done.clone(), &read_file);
            s.spawn(move || {
                let mut searcher = SearcherBuilder::new()
                    .binary_detection(BinaryDetection::quit(0))
                    .line_number(true)
                    .build();
                loop {
                    // The lock is held only for the wait of the next file, not for its search.
                    let next = todo.lock().expect("no panic holds the lock").recv();
                    let Ok(p) = next else { return };
                    let mut answer = Answer {
                        done: &done,
                        hit: None,
                    };
                    answer.hit = (!stop()).then(|| read_file(&mut searcher, p)).flatten();
                }
            });
        }
        drop(done);
        let readers = Readers { jobs, hits, stop };
        let out = body(&readers);
        // The threads see the end of the files and stop before the scope ends.
        drop(readers);
        out
    })
}

/// The answer of a reader for one file. In a test, where a panic unwinds, it goes also when the
/// reader unwinds in the middle of the file, so that the search does not wait for it for good; the
/// scope passes the panic on. In zendo a panic ends the program (FAIL-9).
struct Answer<'a> {
    done: &'a mpsc::Sender<Option<Hit>>,
    hit: Option<Hit>,
}

impl Drop for Answer<'_> {
    fn drop(&mut self) {
        // The search waits for the answers until it ends: no one is left to tell of a failed send.
        let _ = self.done.send(self.hit.take());
    }
}
