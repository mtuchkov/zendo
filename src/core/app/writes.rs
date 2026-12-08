//! The writes of documents that the runtime has not confirmed yet (chapter 14 of the zendo book).
//! The model shows a text as saved when it asks for the write. This part keeps, for each path,
//! what the file held when the model last knew it and the last text that the model asked for, so
//! that a change of the file from outside is merged with that text and never written over
//! (WRITE-10, WRITE-12, WRITE-13).
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The base of a write (WRITE-13): the hash of the bytes of the file as the model knows it, with
/// the new lines at its end. The runtime writes only over a file with this hash (WRITE-10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BaseHash([u8; 32]);

impl BaseHash {
    pub fn of(text: &str) -> Self {
        Self::of_bytes(text.as_bytes())
    }

    pub fn of_bytes(bytes: &[u8]) -> Self {
        use sha2::Digest;
        Self(sha2::Sha256::digest(bytes).into())
    }
}

/// What a write is built on (WRITE-13, WRITE-2): the text of the file, none for no file; with
/// `queued`, that text is the body of the write before it, which still waits or runs.
#[derive(Debug, PartialEq, Eq)]
pub struct Base {
    pub text: Option<String>,
    pub queued: bool,
}

/// What goes on when no write of a path waits any more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterWrite {
    Undo,
    Redo,
}

#[derive(Debug)]
struct Waiting {
    /// The file as the runtime last told it, or as the model knew it at the first request; none:
    /// no file.
    disk: Option<String>,
    /// The text of the last request.
    latest: String,
    after: Vec<AfterWrite>,
    /// What the file holds is not known: the next change from outside meets the text unless it
    /// is the text (S74-2).
    unknown: bool,
    /// The last write failed: no write runs, and the file still holds `disk`. The exit gives the
    /// text one more try, and the next write goes on `disk` (WRITE-3, WRITE-7, S76-14, S76-15).
    failed: bool,
    /// The last answer of a write of the path was a failure: when the runtime has ended each
    /// request of the path, the path is failed (S76-21).
    last_failed: bool,
    /// An answer told the file that the model knew: when the runtime has ended each request of
    /// the path, the text that waits goes on that file (S76-19).
    known: bool,
    /// The last load did not find the file of a failed write: another program deleted it (S76-17).
    gone: bool,
    /// The paths under which the requests of this text went: the path, and its old names after a
    /// rename or a placed new note (S76-25).
    via: Vec<PathBuf>,
}

/// Texts are the whole texts of the files, with the new lines at their end (WRITE-13).
#[derive(Debug, Default)]
pub struct Writes {
    waiting: HashMap<PathBuf, Waiting>,
    /// The files whose backup waits for the choice of the user: their writes wait (WRITE-26).
    held: std::collections::BTreeSet<PathBuf>,
    /// A write of this path with this text failed during an exit, and zendo stayed open: the next
    /// exit does not stop for it. A new text of the path or a write that ends clears it (WRITE-7,
    /// S76-3).
    exit_stopped: Vec<(PathBuf, String)>,
    /// The requests of each path that the runtime has ended (S76-21).
    ends: ends::Ends,
    /// The files that another program deleted after their write failed, and that the one more
    /// try wrote again (S76-17, S76-24).
    again: Vec<PathBuf>,
}

impl Writes {
    /// The model asks for the write of `text` to `path`, and knows that the file holds `known`.
    /// Gives the base of the command: what the file holds when the command runs, if nothing
    /// changes it from outside. That is the text of the request before this one, while one waits.
    fn ask(&mut self, path: &Path, text: &str, known: Option<&str>) -> Base {
        self.exit_stopped.retain(|(stopped, was)| stopped != path || was == text);
        self.base_of(path, text, known)
    }

    /// The base of a new request of `text` to `path`.
    fn base_of(&mut self, path: &Path, text: &str, known: Option<&str>) -> Base {
        match self.waiting.get_mut(path) {
            // After a failed write, the file holds what it held before it (S76-15).
            Some(waiting) if waiting.failed => {
                (waiting.failed, waiting.latest) = (false, text.to_string());
                Base { text: waiting.disk.clone(), queued: false }
            }
            Some(waiting) => Base { text: Some(std::mem::replace(&mut waiting.latest, text.to_string())), queued: true },
            None => {
                self.waiting.insert(path.to_path_buf(), Waiting { disk: known.map(str::to_string), latest: text.to_string(), after: Vec::new(), unknown: false, failed: false, last_failed: false, known: false, gone: false, via: Vec::new() });
                Base { text: known.map(str::to_string), queued: false }
            }
        }
    }

    /// The file of the writes that wait for `old` is `new` now; a file written again has its new
    /// name in the words of the exit.
    fn renamed(&mut self, old: &Path, new: &Path) {
        // A rename of a folder takes the writes of the files in it too (B4B-171).
        let moved = |path: &Path| path.strip_prefix(old).ok().map(|rest| if rest.as_os_str().is_empty() { new.to_path_buf() } else { new.join(rest) });
        let inside: Vec<PathBuf> = self.waiting.keys().filter(|path| path.starts_with(old)).cloned().collect();
        for path in inside {
            if let (Some(waiting), Some(to)) = (self.waiting.remove(&path), moved(&path)) {
                self.waiting.insert(to, waiting);
            }
        }
        self.again.iter_mut().for_each(|again| if let Some(to) = moved(again) { *again = to });
    }

    /// `step` goes on when the writes of `path` are done. False when none runs, also after a failed
    /// write: the caller does the step at once.
    fn then(&mut self, path: &Path, step: AfterWrite) -> bool {
        self.waiting.get_mut(path).filter(|waiting| !waiting.failed).map(|waiting| waiting.after.push(step)).is_some()
    }

    /// The runtime wrote: the file holds `disk`. Gives the steps that go on now, when that was
    /// the last request for the path.
    fn written(&mut self, path: &Path, disk: &str) -> Vec<AfterWrite> {
        self.exit_stopped.retain(|(stopped, _)| stopped != path);
        let Some(waiting) = self.waiting.get_mut(path) else { return Vec::new() };
        (waiting.disk, waiting.last_failed) = (Some(disk.to_string()), false);
        // A file that another program deleted after a failed write has the text again (S76-24).
        if std::mem::take(&mut waiting.gone) && waiting.latest == disk {
            self.again.push(path.to_path_buf());
        }
        if waiting.latest != disk {
            return Vec::new();
        }
        self.waiting.remove(path).map(|waiting| waiting.after).unwrap_or_default()
    }

    /// The runtime did not write: the file holds `disk`, which no request of the model made.
    /// Gives the text to write over it: the last request with the change from outside merged in;
    /// or, when the change meets that request, the request, which no merge changes (WRITE-18).
    /// None when the model knows this change already, from the answer to an earlier request: the
    /// text that waits goes on that file when the runtime has ended each request of the path
    /// (S76-19). None while a backup of the path waits: no write starts (WRITE-26, S76-23). A text
    /// to write is a request that starts.
    fn outside(&mut self, path: &Path, disk: &str) -> Option<Result<String, String>> {
        let held = self.held.contains(path);
        let waiting = self.waiting.get_mut(path).filter(|_| !held)?;
        // An answer that is no failure: the last one of the path did not fail.
        waiting.last_failed = false;
        let told = match std::mem::take(&mut waiting.unknown) {
            true if waiting.latest == disk => Ok(disk.to_string()),
            true => Err(waiting.latest.clone()),
            false if waiting.disk.as_deref() == Some(disk) => {
                waiting.known = true;
                return None;
            }
            false => crate::text::merge3::merge3(waiting.disk.as_deref().unwrap_or(""), &waiting.latest, disk).ok_or_else(|| waiting.latest.clone()),
        };
        waiting.disk = Some(disk.to_string());
        if let Ok(text) = &told {
            waiting.latest = text.clone();
        }
        Some(told)
    }

    /// A backup of `path` waits: so do its writes, with `text` as the text that waits when none
    /// does yet, on the file that holds `disk` (WRITE-26).
    fn hold(&mut self, path: PathBuf, text: Option<String>, disk: Option<String>) {
        if let Some(latest) = text.filter(|_| !self.waiting.contains_key(&path)) {
            self.waiting.insert(path.clone(), Waiting { disk: disk.clone(), latest, after: Vec::new(), unknown: false, failed: false, last_failed: false, known: false, gone: false, via: Vec::new() });
        }
        if let (Some(waiting), Some(disk)) = (self.waiting.get_mut(&path), disk) {
            waiting.disk = Some(disk);
        }
        // The writes wait for the choice, not for one more try (S76-21).
        if let Some(waiting) = self.waiting.get_mut(&path) {
            waiting.last_failed = false;
        }
        self.held.insert(path);
    }

    /// No backup of `path` waits; the file holds `disk`, or what the model knew. With `write`, the
    /// text that waits goes on that file, when it differs; else it goes, with its steps.
    fn release(&mut self, path: &Path, disk: Option<String>, write: bool, text: Option<String>) -> Option<writes_msg::Out> {
        self.held.remove(path);
        let waiting = self.waiting.get_mut(path)?;
        if let Some(text) = text {
            waiting.latest = text;
        }
        if let Some(disk) = disk {
            waiting.disk = Some(disk);
        }
        if !write || waiting.disk.as_deref() == Some(waiting.latest.as_str()) {
            self.waiting.remove(path);
            return None;
        }
        Some(writes_msg::Out::Again { body: waiting.latest.clone(), base: waiting.disk.clone() })
    }

    /// The backup of `path` went with no choice of this zendo: the text that waits goes on no
    /// known base, so that the runtime answers with the file (WRITE-10, S74-2).
    fn unknown(&mut self, path: &Path) -> Option<writes_msg::Out> {
        self.held.remove(path);
        let waiting = self.waiting.get_mut(path)?;
        waiting.unknown = true;
        Some(writes_msg::Out::Again { body: waiting.latest.clone(), base: None })
    }

    /// What the file `path` held when the model knew it last, and the text that waits for it.
    pub(crate) fn text_of(&self, path: &Path) -> Option<(Option<&str>, &str)> {
        self.waiting.get(path).map(|waiting| (waiting.disk.as_deref(), waiting.latest.as_str()))
    }

    /// The files that another program deleted after their write failed, and that a write of zendo
    /// made again (S76-24).
    pub fn written_again(&self) -> &[PathBuf] {
        &self.again
    }

    /// The paths whose writes wait, also after a failure.
    pub fn waiting_paths(&self) -> Vec<PathBuf> {
        self.waiting.keys().cloned().collect()
    }

    /// A write of `path` waits for an answer of the runtime, or for the choice of a version.
    pub fn runs(&self, path: &Path) -> bool {
        self.waiting.get(path).is_some_and(|waiting| !waiting.failed)
    }

    /// The paths whose writes run: no failed one, and none that waits for a choice.
    pub fn running_paths(&self) -> Vec<PathBuf> {
        self.waiting.iter().filter(|(path, waiting)| !waiting.failed && !self.held.contains(*path)).map(|(path, _)| path.clone()).collect()
    }

    /// A write of `path` waits for its answer.
    pub fn waits(&self, path: &Path) -> bool {
        self.waiting.contains_key(path)
    }

    /// The paths whose writes wait for the choice of a version (WRITE-26).
    pub(crate) fn held_paths(&self) -> impl Iterator<Item = &PathBuf> {
        self.held.iter()
    }

    /// The exit stopped once for the text of `path` that waits now (S74-20).
    pub fn stopped_for(&self, path: &Path) -> bool {
        self.exit_stopped.iter().any(|(stopped, text)| stopped == path && self.waiting.get(path).is_some_and(|w| w.latest == *text))
    }

    /// No write waits for an answer of the runtime: the writes that wait for the choice of a
    /// version get none, and the exit does not wait for them (S74-20).
    pub fn none_runs(&self) -> bool {
        self.running_paths().is_empty()
    }


    /// A write of `path` failed during an exit, which stopped for it (S76-3).
    fn stop_exit(&mut self, path: PathBuf) {
        let text = self.waiting.get(&path).map(|w| w.latest.clone()).unwrap_or_default();
        self.exit_stopped.retain(|(stopped, _)| *stopped != path);
        self.exit_stopped.push((path, text));
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }
}

#[path = "writes_ends.rs"]
mod ends;

#[path = "writes_msg.rs"]
pub(crate) mod writes_msg;

#[cfg(test)]
#[path = "writes_tests.rs"]
mod tests;
