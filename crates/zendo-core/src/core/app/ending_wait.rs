//! The wait of a quit for its writes, a part of the ending (WRITE-7, WRITE-41 to WRITE-45): since
//! when it waits, the files, the last answer, the fact of the changes in order, the writes that
//! failed, and the window of the quit with its answers.
use crate::core::shared::FileOp;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// A write with no answer for this long opens the window of the quit (WRITE-42; the 10 s limit of
/// attention, Nielsen 1993).
pub const NO_ANSWER: Duration = Duration::from_secs(10);

/// The time that the programs and works have to end after the notice of the quit; then the core
/// asks the runtime to kill what is left and to wait for the board no longer (WRITE-47, WRITE-50).
pub const STOP_LIMIT: Duration = Duration::from_secs(2);

/// How the root sends a failed write again (WRITE-45): the texts and the large documents through
/// the saves of the quit, the state of zendo, a file operation; `Cannot` for a write that the core
/// cannot build again, which stays in the window until the user forces the close or goes back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Again {
    Text,
    State,
    Op(FileOp),
    Cannot,
}

/// A write that failed while the quit waits: its file and its error, as the window shows them
/// (WRITE-43). Only the core builds it (CORE-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failed {
    pub(in crate::core) file: PathBuf,
    pub(in crate::core) error: String,
    pub(in crate::core) again: Again,
}

impl Failed {
    /// The error, without the name of its file at its start, which the runtime puts there: the
    /// row of the window and the words after the exit name the file once (WRITE-43, WRITE-54).
    fn why(&self) -> &str {
        let prefix = format!("{}: ", name(&self.file));
        self.error.strip_prefix(&prefix).unwrap_or(&self.error)
    }
}

/// An answer of the window of the quit (WRITE-44, WRITE-45).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Try the failed writes again; the wait goes on.
    Again,
    /// Force the close: zendo ends without the writes of the window.
    Force,
    /// Back to zendo: the quit ends, the text stays (WRITE-49).
    Back,
}

/// What the line shows of the wait of the quit (WRITE-41).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    /// The whole seconds since the quit.
    pub seconds: u64,
    /// The files that the quit waits for; none when it waits only for changes in order.
    pub files: Vec<PathBuf>,
    /// The files written since the quit, of `total`.
    pub written: usize,
    pub total: usize,
}

/// What the window of the quit shows: a row for each file, with its error or the seconds with no
/// answer (WRITE-42, WRITE-43).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    pub rows: Vec<(String, String)>,
    /// The first `failed` rows are writes that failed; the others gave no answer.
    pub failed: usize,
    /// The window shows only the programs and works that do not stop after the notice of the
    /// quit (WRITE-51).
    pub stops: bool,
    /// The services got the notice of the quit: they ended, so the window offers only the forced
    /// close (WRITE-52).
    pub noticed: bool,
}

impl Window {
    /// The answers that the window offers: only the forced close after the notice of the quit, as
    /// the services that ended do not come back (WRITE-52).
    pub fn answers(&self) -> &'static [Answer] {
        if self.noticed {
            &[Answer::Force]
        } else {
            &[Answer::Again, Answer::Force, Answer::Back]
        }
    }
}

/// What the runtime does for the quit, as the core decided it (WRITE-46, WRITE-47, WRITE-50).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuitCmd {
    /// The notice to the services: the programs of the terminals get their hang-up, and the
    /// journal of the board takes no new ask.
    Notice,
    /// What still stops after `STOP_LIMIT`: the programs are killed, and the ask of the board is
    /// waited for no longer.
    Kill,
}

/// The wait of a quit for its writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Wait {
    /// The time of the quit.
    since: Instant,
    /// The time of the last message of the wait: the screen counts the seconds up to it.
    at: Instant,
    /// The last answer: a change of the files that the quit waits for, the end of the changes in
    /// order, or a try again.
    answered: Instant,
    /// The files that the quit waits for now.
    files: Vec<PathBuf>,
    /// The texts of documents whose write failed, as the documents told it at the last step.
    unsaved: Vec<PathBuf>,
    /// Each file that the quit waited for since its start.
    seen: Vec<PathBuf>,
    /// A change in order waits or runs, as the runtime told it; none since the steps of the quit
    /// ran, until the runtime tells it again.
    in_order: Option<bool>,
    /// The writes that failed during the wait (WRITE-43).
    failures: Vec<Failed>,
    /// The user forced the close in the window (WRITE-44).
    forced: bool,
    /// The programs and works that still stop after the notice of the quit; none before the
    /// runtime told the count (WRITE-46).
    stopping: Option<usize>,
    /// The time of the notice of the quit, once the core decided it (WRITE-46).
    noticed: Option<Instant>,
    /// The core asked to kill what still stops after `STOP_LIMIT` (WRITE-47, WRITE-50).
    killed: bool,
}

impl Wait {
    pub(super) fn new(now: Instant) -> Self {
        Wait {
            since: now,
            at: now,
            answered: now,
            files: Vec::new(),
            unsaved: Vec::new(),
            seen: Vec::new(),
            in_order: None,
            failures: Vec::new(),
            forced: false,
            stopping: None,
            noticed: None,
            killed: false,
        }
    }

    /// The files of a step at `now`: each change of them is an answer; the time only goes forward.
    /// The texts not saved are rows of the window (WRITE-43).
    pub(super) fn follow(&mut self, files: Vec<PathBuf>, unsaved: Vec<PathBuf>, now: Instant) {
        self.at = self.at.max(now);
        self.unsaved = unsaved;
        if self.files != files {
            self.answered = self.answered.max(now);
            let new: Vec<PathBuf> = files
                .iter()
                .filter(|file| !self.seen.contains(file))
                .cloned()
                .collect();
            self.seen.extend(new);
            self.files = files;
        }
    }

    /// The runtime told whether a change in order waits; its end is an answer.
    pub(super) fn in_order(&mut self, busy: bool) {
        if self.in_order.unwrap_or(false) != busy {
            self.answered = self.answered.max(self.at);
        }
        self.in_order = Some(busy);
    }

    /// The steps of the quit run: they can return changes in order of their own, so the fact of
    /// before them is old until the runtime tells it again (WRITE-46).
    pub(super) fn settle(&mut self) {
        self.in_order = None;
    }

    /// The runtime told how many programs and works still stop; a change is an answer.
    pub(super) fn stop(&mut self, count: usize) {
        if self.stopping != Some(count) {
            self.answered = self.answered.max(self.at);
        }
        self.stopping = Some(count);
    }

    /// The programs and works that still stop; none before the notice.
    pub(super) fn stopping(&self) -> Option<usize> {
        self.stopping
    }

    /// A write failed: the window shows it, once for its file.
    pub(super) fn failed(&mut self, failed: Failed) {
        self.failures.retain(|old| old.file != failed.file);
        self.failures.push(failed);
    }

    /// Try again: the writes that the core can build again leave the window and go again; the
    /// others stay. The wait for an answer starts again (WRITE-45).
    pub(super) fn again(&mut self, now: Instant) -> Vec<Again> {
        self.answered = self.answered.max(now);
        let (kept, again): (Vec<Failed>, Vec<Failed>) = self
            .failures
            .drain(..)
            .partition(|failed| failed.again == Again::Cannot);
        self.failures = kept;
        let texts = (!self.unsaved.is_empty()).then_some(Again::Text);
        again
            .into_iter()
            .map(|failed| failed.again)
            .chain(texts)
            .collect()
    }

    /// The user forced the close (WRITE-44).
    pub(super) fn force(&mut self) {
        self.forced = true;
    }

    /// The quit still waits: for a failed write, a text not saved, a change in order, a write of
    /// user data while `writes_done` is false, or a work that stops; not once the user forced the
    /// close.
    pub(super) fn holds(&self, writes_done: bool) -> bool {
        !self.forced && (self.writes(writes_done) || self.stopping.is_some_and(|count| count > 0))
    }

    /// A write waits or failed, or a change in order runs.
    fn writes(&self, writes_done: bool) -> bool {
        let failed = !self.failures.is_empty() || !self.unsaved.is_empty();
        failed || self.busy() || !writes_done
    }

    /// The step at `now` of a quit that the steps decided: the notice once no write waits or
    /// failed, and the kill of what still stops `STOP_LIMIT` after it, each once (WRITE-46,
    /// WRITE-47, WRITE-50). None once the user forced the close: the end of the exit stops all.
    pub(super) fn decide(&mut self, writes_done: bool, now: Instant) -> Option<QuitCmd> {
        if self.forced {
            return None;
        }
        let Some(at) = self.noticed else {
            let notice = !self.writes(writes_done) && self.in_order == Some(false);
            self.noticed = notice.then_some(now);
            return notice.then_some(QuitCmd::Notice);
        };
        let kill = !self.killed && now >= at + STOP_LIMIT;
        self.killed |= kill;
        kill.then_some(QuitCmd::Kill)
    }

    /// The core gave the notice of the quit.
    pub(super) fn noticed(&self) -> bool {
        self.noticed.is_some()
    }

    /// The user forced the close (WRITE-44).
    pub(super) fn forced(&self) -> bool {
        self.forced
    }

    /// A change in order waits or runs.
    pub(super) fn busy(&self) -> bool {
        self.in_order == Some(true)
    }

    /// The fact of the changes in order; none until the runtime told it after the steps of the
    /// quit.
    pub(super) fn in_order_fact(&self) -> Option<bool> {
        self.in_order
    }

    /// The window at `now`: each failed write with its error, and, after `NO_ANSWER` with no
    /// answer, each file that the quit waits for with its seconds, or else the programs and works
    /// that still stop; none when it has no row or the user forced the close.
    pub(super) fn window(&self, now: Instant) -> Option<Window> {
        let mut rows: Vec<(String, String)> = self
            .failures
            .iter()
            .map(|failed| (name(&failed.file), failed.why().to_string()))
            .collect();
        let unsaved: Vec<String> = self.unsaved.iter().map(|path| name(path)).collect();
        for file in unsaved {
            if !rows.iter().any(|(row, _)| *row == file) {
                rows.push((file, "not saved".to_string()));
            }
        }
        let failed = rows.len();
        let silent = now.max(self.at).saturating_duration_since(self.answered);
        let mut stops = false;
        if silent >= NO_ANSWER {
            let words = format!("no answer for {} s", silent.as_secs());
            let mut silent_rows: Vec<(String, String)> = self
                .files
                .iter()
                .map(|file| (name(file), words.clone()))
                .collect();
            if silent_rows.is_empty() && self.busy() {
                silent_rows.push(("a file of zendo or the config".to_string(), words.clone()));
            }
            rows.extend(silent_rows);
            let stopping = self.stopping.unwrap_or(0);
            if rows.is_empty() && stopping > 0 {
                rows.push((programs(stopping), words));
                stops = true;
            }
        }
        (!self.forced && !rows.is_empty()).then_some(Window {
            rows,
            failed,
            stops,
            noticed: self.noticed.is_some(),
        })
    }

    /// The line of the wait (WRITE-41).
    pub(super) fn waiting(&self) -> Waiting {
        Waiting {
            seconds: self.at.saturating_duration_since(self.since).as_secs(),
            files: self.files.clone(),
            written: self.seen.len() - self.files.len(),
            total: self.seen.len(),
        }
    }

    /// The words of each failed write, for the terminal after a forced close (WRITE-54, FAIL-6).
    pub(super) fn failed_words(&self) -> Vec<String> {
        self.failures
            .iter()
            .map(|failed| format!("{} is not saved: {}", failed.file.display(), failed.why()))
            .collect()
    }

    /// The next whole second of the count, or the time of the window, while it waits.
    pub(super) fn wake_at(&self) -> Option<Instant> {
        let seconds = self.at.saturating_duration_since(self.since).as_secs();
        let tick = self.since + Duration::from_secs(seconds + 1);
        let window = Some(self.answered + NO_ANSWER).filter(|at| *at > self.at);
        let kill = self
            .noticed
            .filter(|_| !self.killed)
            .map(|at| at + STOP_LIMIT);
        let next = [window, kill]
            .into_iter()
            .flatten()
            .fold(tick, Instant::min);
        (!self.forced).then_some(next)
    }
}

/// The row of the programs and works that still stop: `2 programs`.
fn programs(count: usize) -> String {
    let word = if count == 1 { "program" } else { "programs" };
    format!("{count} {word}")
}

/// The name of the file of `path`.
fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}
