//! The changes of a file from outside while its write waits, and the backups that hold its writes
//! for the choice of the user (WRITE-10, WRITE-18, WRITE-26).
use super::{Out, Waiting, Writes};
use crate::text::merge3;
use crate::text::shared::Shared;
use std::mem;
use std::path::{Path, PathBuf};

impl Writes {
    /// The text that waits, `latest`, made on `base`, with its edits moved onto the version
    /// `chosen` that the file holds; none when its edits meet that version (S74-3).
    pub fn onto(base: &str, latest: &str, chosen: &str) -> Option<String> {
        merge3::merge3(base, latest, chosen)
    }

    /// The text `own` that the editor made on `saved` meets the change of the file to `text`
    /// (WRITE-18).
    pub fn meets(saved: &str, own: &str, text: &str) -> bool {
        merge3::meet(saved, own, text)
    }

    /// The runtime did not write: the file holds `disk`, which no request of the model made.
    /// Gives the text to write over it: the last request with the change from outside merged in;
    /// or, when the change meets that request, the request, which no merge changes (WRITE-18).
    /// None when the model knows this change already, from the answer to an earlier request: the
    /// text that waits goes on that file when the runtime has ended each request of the path
    /// (S76-19). None while a backup of the path waits: no write starts (WRITE-26, S76-23). A text
    /// to write is a request that starts.
    pub(super) fn outside(&mut self, path: &Path, disk: &str) -> Option<Result<String, String>> {
        let held = self.held.contains(path);
        let waiting = self.waiting.get_mut(path).filter(|_| !held)?;
        // An answer that is no failure: the last one of the path did not fail.
        waiting.last_failed = false;
        let told = match mem::take(&mut waiting.unknown) {
            true if waiting.latest == disk => Ok(disk.to_string()),
            true => Err(waiting.latest.to_string()),
            false if waiting.disk.as_deref() == Some(disk) => {
                waiting.known = true;
                return None;
            }
            false => {
                let base = waiting.disk.as_deref().unwrap_or("");
                merge3::merge3(base, &waiting.latest, disk)
                    .ok_or_else(|| waiting.latest.to_string())
            }
        };
        waiting.disk = Some(disk.into());
        if let Ok(text) = &told {
            waiting.latest = text.into();
        }
        Some(told)
    }

    /// A backup of `path` waits: so do its writes, with `text` as the text that waits when none
    /// does yet, on the file that holds `disk` (WRITE-26).
    pub(super) fn hold(&mut self, path: PathBuf, text: Option<String>, disk: Option<String>) {
        let (text, disk) = (text.map(Shared::from), disk.map(Shared::from));
        if let Some(latest) = text.filter(|_| !self.waiting.contains_key(&path)) {
            self.waiting
                .insert(path.clone(), Waiting::new(disk.clone(), latest));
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

    /// The user chose a backup that was there: the file holds `chosen`. The text that waits, when
    /// the file does not hold it, waits for a new backup, held on that file; else no backup holds
    /// the path any more, and nothing is written (S74-14).
    pub(super) fn apart(&mut self, path: PathBuf, chosen: Option<String>) -> Option<Out> {
        let latest = self.waiting.get(&path).map(|w| w.latest.to_string());
        match latest.filter(|latest| Some(latest) != chosen.as_ref()) {
            Some(latest) => {
                self.hold(path, None, chosen);
                Some(Out::Apart(latest))
            }
            None => {
                drop(self.release(&path, None, false, None));
                None
            }
        }
    }

    /// No backup of `path` waits; the file holds `disk`, or what the model knew. With `write`, the
    /// text that waits goes on that file, when it differs; else it goes, with its steps.
    pub(super) fn release(
        &mut self,
        path: &Path,
        disk: Option<String>,
        write: bool,
        text: Option<String>,
    ) -> Option<Out> {
        self.held.remove(path);
        let waiting = self.waiting.get_mut(path)?;
        if let Some(text) = text {
            waiting.latest = text.into();
        }
        if let Some(disk) = disk {
            waiting.disk = Some(disk.into());
        }
        if !write || waiting.disk.as_ref() == Some(&waiting.latest) {
            self.waiting.remove(path);
            return None;
        }
        Some(Out::Again {
            body: waiting.latest.clone(),
            base: waiting.disk.clone(),
        })
    }

    /// The backup of `path` went with no choice of this zendo: the text that waits goes on no
    /// known base, so that the runtime answers with the file (WRITE-10, S74-2).
    pub(super) fn unknown(&mut self, path: &Path) -> Option<Out> {
        self.held.remove(path);
        let waiting = self.waiting.get_mut(path)?;
        waiting.unknown = true;
        Some(Out::Again {
            body: waiting.latest.clone(),
            base: None,
        })
    }
}
