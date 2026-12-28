//! The delete of a folder from the file tree: the first question, the count of what the folder
//! holds, the second question with the count, and the command (FILES-126, FILES-127, FILES-133).
//! The runtime counts and deletes; the library decides.
use super::{FilePrompt, Library, Msg, Out};
use crate::core::shared::library_io::Cmd;
use crate::core::shared::{At, FileOp, FolderCount, Keep};
use crate::keys::{KeyEvent, KeyEventKind, QuestionAct};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// After the second question shows, and after each early `y`, `y` waits this long, so that the
/// user reads the second question before a `y` counts, and the first repeat of a held key comes
/// within the wait: 2 s, the decision of the user of 2026-12-27, in place of the 700 ms derived
/// from the timing skill (FILES-133).
pub const READY_AFTER: Duration = Duration::from_secs(2);

/// The count of a folder that the question of its delete waits for: the ticket of the last count
/// that the library asked for; an answer with another ticket is dropped (TICKET-1).
#[derive(Debug, Default)]
pub(in crate::core::docs) struct Counting {
    pub(super) ticket: u64,
}

impl Library {
    /// `y` on the first question: the runtime counts what the folder `rel` holds, and the question
    /// waits for the count (FILES-127), with whether the trash keeps it (FILES-139).
    pub(super) fn count_folder(&mut self, root: &Path, rel: &Path, keep: Keep) -> Option<Out> {
        self.count_once_more(root, rel, (keep, false))
    }

    /// The question waits for a new count of the folder `rel`; `changed`: the folder changed
    /// since the last count, and the question says so (FILES-130).
    fn count_once_more(
        &mut self,
        root: &Path,
        rel: &Path,
        (keep, changed): (Keep, bool),
    ) -> Option<Out> {
        self.prompt = Some(FilePrompt::DeleteAll {
            rel: rel.to_path_buf(),
            count: None,
            ready: None,
            keep,
            changed,
        });
        self.counting.ticket += 1;
        Some(Out::Do(Cmd::CountFolder {
            ticket: self.counting.ticket,
            root: root.to_path_buf(),
            path: root.join(rel),
            // The navigation group gives the view of the tree (`Navigation::in_view`).
            text: true,
        }))
    }

    /// The folder changed after the count: the question counts it again and says why (FILES-130),
    /// and the count says again whether the trash keeps it. A question that opened while the
    /// delete ran stays with what the user typed: the status bar says why nothing went.
    pub(super) fn count_again(&mut self, path: &Path) -> Vec<Out> {
        if self.prompt.is_some() {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let why = format!("delete failed: {name}/ changed since the question");
            return super::out::flash(why).into_iter().collect();
        }
        let root = self.store.root.clone();
        let rel = path.strip_prefix(&root).unwrap_or(path).to_path_buf();
        self.count_once_more(&root, &rel, (Keep::Trash, true))
            .into_iter()
            .collect()
    }

    /// The tree moved the folder of a question that waits for its count, or that has it: the
    /// question counts the folder again under its new name, and the count of the old name is
    /// dropped (TICKET-1).
    pub(super) fn count_moved(&mut self, was: Option<PathBuf>) -> Option<Out> {
        let Some(FilePrompt::DeleteAll { rel, keep, .. }) = &self.prompt else {
            return None;
        };
        let moved = was.is_some_and(|was| was != *rel);
        let (rel, keep, root) = (rel.clone(), *keep, self.store.root.clone());
        moved
            .then(|| self.count_folder(&root, &rel, keep))
            .flatten()
    }

    /// Another overlay took a key while the second question of a delete of a folder was open, or
    /// the question opened again: `y` waits again from `at` on, so that a held `y` that closed the
    /// overlay does not answer the question when it gets the keys back (FILES-133).
    pub(super) fn wait_again(&mut self, at: At) {
        if let Some(FilePrompt::DeleteAll {
            count: Some(_),
            ready,
            ..
        }) = &mut self.prompt
        {
            *ready = Some(at.instant + READY_AFTER);
        }
    }

    /// The message of a count of a folder (`folder_counted`).
    pub(super) fn counted_msg(&mut self, msg: Msg, at: At) -> Option<Out> {
        let Msg::FolderCounted {
            ticket,
            path,
            count,
            keep,
        } = msg
        else {
            return None;
        };
        self.folder_counted((ticket, path), (count, keep), at)
    }

    /// The runtime counted the folder `path` for the count `ticket`, and found whether the trash
    /// keeps it (`keep`): an empty folder goes; else the second question asks, and `y` counts from
    /// `READY_AFTER` on. A count that no question waits for, also the count of a question that
    /// closed before another question of the same folder, is dropped (TICKET-1).
    fn folder_counted(
        &mut self,
        (ticket, path): (u64, PathBuf),
        (count, keep): (Result<FolderCount, String>, Keep),
        at: At,
    ) -> Option<Out> {
        let Some(FilePrompt::DeleteAll {
            rel,
            count: None,
            changed,
            ..
        }) = &self.prompt
        else {
            return None;
        };
        let changed = *changed;
        if ticket != self.counting.ticket || self.store.root.join(rel) != path {
            return None;
        }
        let rel = rel.clone();
        self.prompt = None;
        match count {
            Err(why) => super::out::flash(format!("delete failed: {why}")),
            Ok(count) if count.is_empty() => {
                let trash = self.trash_slot(keep, at, &path);
                Some(Out::File(FileOp::DeleteFolder { path, trash }))
            }
            Ok(count) => {
                self.prompt = Some(FilePrompt::DeleteAll {
                    rel,
                    count: Some(count),
                    ready: Some(at.instant + READY_AFTER),
                    keep,
                    changed,
                });
                None
            }
        }
    }

    /// Why write mode does not start on the document that shows: the delete of its folder waits
    /// for its answer (FILES-129).
    pub(super) fn being_deleted(&self) -> Option<String> {
        let current = self.current.as_ref()?;
        let folder = self
            .deleting
            .iter()
            .find(|folder| current.starts_with(folder))?;
        let name = folder.file_name().unwrap_or_default().to_string_lossy();
        Some(format!(
            "{name}/ is being deleted: write mode waits for the answer"
        ))
    }

    /// A key while a question about a file is open: the second question of the delete of a
    /// folder takes it here, with the time (FILES-133); the other questions in `key_prompt`.
    pub(super) fn prompt_key(
        &mut self,
        k: KeyEvent,
        act: Option<QuestionAct>,
        root: &Path,
        at: At,
    ) -> Option<Out> {
        match self.prompt.take() {
            Some(prompt @ FilePrompt::DeleteAll { .. }) => self.key_delete_all(prompt, k, act, at),
            prompt => {
                self.prompt = prompt;
                self.key_prompt(k, act, root, at)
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
        at: At,
    ) -> Option<Out> {
        let FilePrompt::DeleteAll {
            ref rel,
            count,
            ready,
            keep,
            changed,
        } = prompt
        else {
            return None;
        };
        let now = at.instant;
        let yes = act == Some(QuestionAct::Yes);
        let (down, up) = (
            k.kind == KeyEventKind::Press,
            k.kind == KeyEventKind::Release,
        );
        let due = ready.is_some_and(|ready| now >= ready);
        let ready = match (count, yes && !up) {
            (Some(count), true) if down && due => {
                let path = self.store.root.join(rel);
                let trash = self.trash_slot(keep, at, &path);
                // The question opens again when the delete waits for a move (B4B-245).
                self.prompt_asked = Some(prompt);
                self.prompt_why = None;
                let unsaved = Vec::new();
                let op = FileOp::DeleteAll {
                    path,
                    count,
                    trash,
                    unsaved,
                };
                return Some(Out::File(op));
            }
            (Some(_), true) => Some(now + READY_AFTER),
            _ => ready,
        };
        if yes || !down {
            self.prompt = Some(FilePrompt::DeleteAll {
                rel: rel.clone(),
                count,
                ready,
                keep,
                changed,
            });
        }
        None
    }
}

#[cfg(test)]
#[path = "folder_tests.rs"]
mod tests;
