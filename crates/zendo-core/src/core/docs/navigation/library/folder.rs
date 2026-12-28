//! The delete of a folder from the file tree: the first question, the count of what the folder
//! holds, the second question with the count, and the command (FILES-126, FILES-127, FILES-133).
//! The runtime counts and deletes; the library decides.
use super::{FilePrompt, Library, Out};
use crate::core::shared::library_io::Cmd;
use crate::core::shared::{FileOp, FolderCount};
use crate::keys::{KeyEvent, KeyEventKind, QuestionAct};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// After the second question shows, and after each early `y`, `y` waits this long, so that the
/// user reads the second question before a `y` counts, and the first repeat of a held key comes
/// within the wait: 2 s, the decision of the user of 2026-12-27, in place of the 700 ms derived
/// from the timing skill (FILES-133).
pub const READY_AFTER: Duration = Duration::from_secs(2);

impl Library {
    /// `y` on the first question: the runtime counts what the folder `rel` holds, and the question
    /// waits for the count (FILES-127).
    pub(super) fn count_folder(&mut self, root: &Path, rel: &Path) -> Option<Out> {
        self.prompt = Some(FilePrompt::DeleteAll {
            rel: rel.to_path_buf(),
            count: None,
            ready: None,
        });
        Some(Out::Do(Cmd::CountFolder {
            root: root.to_path_buf(),
            path: root.join(rel),
        }))
    }

    /// The folder changed after the count: the question counts it again (FILES-130).
    pub(super) fn count_again(&mut self, path: &Path) -> Vec<Out> {
        let root = self.store.root.clone();
        let rel = path.strip_prefix(&root).unwrap_or(path).to_path_buf();
        let changed = "the folder changed since the question: it is counted again";
        let flash = super::out::flash(changed);
        self.count_folder(&root, &rel)
            .into_iter()
            .chain(flash)
            .collect()
    }

    /// The runtime counted the folder `path`: an empty folder goes; else the second question asks,
    /// and `y` counts from `READY_AFTER` on. A count that no question waits for is dropped
    /// (TICKET-1).
    pub(super) fn folder_counted(
        &mut self,
        path: PathBuf,
        count: Result<FolderCount, String>,
        now: Instant,
    ) -> Option<Out> {
        let Some(FilePrompt::DeleteAll {
            rel, count: None, ..
        }) = &self.prompt
        else {
            return None;
        };
        if self.store.root.join(rel) != path {
            return None;
        }
        let rel = rel.clone();
        self.prompt = None;
        match count {
            Err(why) => super::out::flash(format!("delete failed: {why}")),
            Ok(count) if count.is_empty() => Some(Out::File(FileOp::DeleteFolder { path })),
            Ok(count) => {
                self.prompt = Some(FilePrompt::DeleteAll {
                    rel,
                    count: Some(count),
                    ready: Some(now + READY_AFTER),
                });
                None
            }
        }
    }

    /// A key while a question about a file is open: the second question of the delete of a
    /// folder takes it here, with the time (FILES-133); the other questions in `key_prompt`.
    pub(super) fn prompt_key(
        &mut self,
        k: KeyEvent,
        act: Option<QuestionAct>,
        root: &Path,
        now: Instant,
    ) -> Option<Out> {
        match self.prompt.take() {
            Some(prompt @ FilePrompt::DeleteAll { .. }) => self.key_delete_all(prompt, k, act, now),
            prompt => {
                self.prompt = prompt;
                self.key_prompt(k, act, root)
            }
        }
    }

    /// A key on the second question. `y` deletes only when the count is there and `ready` is
    /// past, and only as a key that goes down. Any other `y` that goes down or repeats starts the
    /// wait again, so that a held key, which many terminals send as presses, does not answer while
    /// its repeats come faster than the wait: the user lets it go and presses again. A first repeat
    /// later than the wait looks like a press (a known limit: the usual repeat delays are shorter).
    /// Any other key that goes down is no; a release changes nothing (FILES-133).
    fn key_delete_all(
        &mut self,
        prompt: FilePrompt,
        k: KeyEvent,
        act: Option<QuestionAct>,
        now: Instant,
    ) -> Option<Out> {
        let FilePrompt::DeleteAll { rel, count, ready } = prompt else {
            return None;
        };
        let yes = act == Some(QuestionAct::Yes);
        let (down, up) = (
            k.kind == KeyEventKind::Press,
            k.kind == KeyEventKind::Release,
        );
        let due = ready.is_some_and(|ready| now >= ready);
        let ready = match (count, yes && !up) {
            (Some(count), true) if down && due => {
                let path = self.store.root.join(&rel);
                return Some(Out::File(FileOp::DeleteAll { path, count }));
            }
            (Some(_), true) => Some(now + READY_AFTER),
            _ => ready,
        };
        if yes || !down {
            self.prompt = Some(FilePrompt::DeleteAll { rel, count, ready });
        }
        None
    }
}

#[cfg(test)]
#[path = "folder_tests.rs"]
mod tests;
