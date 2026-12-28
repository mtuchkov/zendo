//! Delete, rename and move a file, from the file tree or the notes list. The files do the work on
//! disk; the thread and the session of the file follow through an `Out`.
use super::{FilePrompt, Library, Out};
use crate::core::shared::{At, FileOp, Keep, rank};
use crate::keys::QuestionAct;
use crate::keys::{KeyCode, KeyEvent};
use crate::text::note_names;
use std::collections::HashMap;
use std::iter;
use std::path::{Path, PathBuf};

impl Library {
    /// Ask about a file: `d` delete, `r` rename, `m` move; or `D` delete a folder (FILES-126). The
    /// runtime looks whether the trash keeps the item of a delete (FILES-139).
    pub(super) fn ask_file(&mut self, rel: Option<PathBuf>, what: char) -> Option<Out> {
        self.history.yes_waits = false;
        let Some(rel) = rel else {
            return super::out::flash("select a file first");
        };
        let name = rel
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let dir = rel
            .parent()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let check = matches!(what, 'd' | 'D').then(|| self.check_keep(&rel));
        self.prompt = Some(match what {
            'd' => FilePrompt::Delete { rel, keep: None },
            'D' => FilePrompt::DeleteFolder { rel, keep: None },
            'r' => FilePrompt::Rename(rel, name.into()),
            _ => FilePrompt::Move(rel, dir.into()),
        });
        check
    }

    /// The keys while a question is open: `y` or not for a delete; `tab`, `enter` and `esc` for a
    /// name or a folder. `root` is the repository. The app gives the other keys to the field.
    /// `act` is the action of the key in `[question]`; `esc` is fixed (PANES-48). `y` on a delete
    /// waits while the runtime looks whether the trash keeps the item (FILES-139).
    pub(super) fn key_prompt(
        &mut self,
        k: KeyEvent,
        act: Option<QuestionAct>,
        root: &Path,
        at: At,
    ) -> Option<Out> {
        let mut prompt = self.prompt.take()?;
        self.prompt_asked = Some(prompt.clone());
        self.history.yes_waits = false;
        self.prompt_why = None;
        let Some(text) = prompt.field_mut() else {
            return match (prompt, act) {
                (
                    FilePrompt::Delete {
                        rel,
                        keep: Some(keep),
                    },
                    Some(QuestionAct::Yes),
                ) => self.delete(root, &rel, keep, at),
                (
                    FilePrompt::DeleteFolder {
                        rel,
                        keep: Some(keep),
                    },
                    Some(QuestionAct::Yes),
                ) => self.count_folder(root, &rel, keep),
                (FilePrompt::Undo(_), Some(QuestionAct::Yes)) => self.check_undo(),
                (
                    prompt @ (FilePrompt::Delete { .. } | FilePrompt::DeleteFolder { .. }),
                    Some(QuestionAct::Yes),
                ) => {
                    self.prompt = Some(prompt);
                    self.history.yes_waits = true;
                    None
                }
                _ => None,
            };
        };
        match (k.code, act) {
            (KeyCode::Esc, _) => return None,
            (_, Some(QuestionAct::Ok)) => return self.finish(prompt, root),
            (_, Some(QuestionAct::Complete)) => {
                if let Some(t) = complete_folder(&self.folders, text.text()) {
                    text.set(&t);
                }
            }
            _ => drop(text.key(None, &k)),
        }
        self.prompt = Some(prompt);
        None
    }

    fn finish(&mut self, prompt: FilePrompt, root: &Path) -> Option<Out> {
        match prompt {
            // A question with no field takes its answer in `key_prompt`.
            FilePrompt::Delete { .. }
            | FilePrompt::DeleteFolder { .. }
            | FilePrompt::DeleteAll { .. }
            | FilePrompt::Undo(_) => None,
            FilePrompt::Rename(rel, name) => self.rename(root, &rel, name.text()),
            FilePrompt::Move(rel, folder) => self.move_to(root, &rel, folder.text()),
            FilePrompt::NewFile(path) => self.make_file(root, path.text()),
            FilePrompt::NewFolder(path) => self.make_folder(root, path.text()),
        }
    }

    /// The delete of the file `rel`: into a new folder of the trash when the trash keeps it, else
    /// for good (FILES-137, FILES-139).
    pub(super) fn delete(&mut self, root: &Path, rel: &Path, keep: Keep, at: At) -> Option<Out> {
        let path = root.join(rel);
        let trash = self.trash_slot(keep, at, &path);
        Some(Out::File(FileOp::Delete { path, trash }))
    }

    /// The runtime deleted `path`: the lists have it no more. Gives the key of its thread.
    pub(super) fn deleted(&mut self, path: &Path) -> String {
        let key = self.rel(path);
        // A deleted folder takes the files in it along (FILES-127).
        let gone = |p: &Path| p.starts_with(path);
        if self.current.as_deref().is_some_and(gone) {
            self.current = None;
        }
        // The file that opens is gone: its answer has no file to show (DOC-12).
        if self.opening().is_some_and(|p| p.starts_with(path)) {
            self.drop_open();
        }
        self.notes.edit().retain(|n| !gone(&n.path));
        self.extra.retain(|p| !gone(p));
        self.notes_changed();
        key
    }

    fn rename(&mut self, root: &Path, rel: &Path, name: &str) -> Option<Out> {
        let old = root.join(rel);
        match rename_target(&old, name) {
            Ok(target) => self.relocate(&old, &target, "renamed"),
            Err(e) => super::out::flash(e),
        }
    }

    /// Move a file to a folder of the repository; a folder that is not there yet is made.
    fn move_to(&mut self, root: &Path, rel: &Path, folder: &str) -> Option<Out> {
        let old = root.join(rel);
        let folder = folder.trim().trim_matches('/');
        if folder.split('/').any(|p| p == "..") {
            return super::out::flash("give a folder inside the repository");
        }
        let target = root.join(folder).join(old.file_name().unwrap_or_default());
        self.relocate(&old, &target, "moved")
    }

    /// Ask for the rename or the move of a file; `done` is the word for the message.
    fn relocate(&mut self, old: &Path, target: &Path, done: &'static str) -> Option<Out> {
        if target == old {
            return None;
        }
        Some(Out::File(FileOp::Move {
            old: old.to_path_buf(),
            target: target.to_path_buf(),
            done: Some(done),
        }))
    }

    /// The runtime moved `old` to `target`: what the parent hears, and the open of the file that
    /// opens under its new name. The model follows a move that it made by itself (no `done`)
    /// already, since it asked for the move (`move_file`); else the file that opens, or its
    /// folder, moved (B4B-262, B4B-282).
    pub(super) fn move_done(
        &mut self,
        old: PathBuf,
        target: PathBuf,
        done: Option<&'static str>,
    ) -> (Out, Option<Out>) {
        let Some(done) = done else {
            return (Out::Followed { old, target }, None);
        };
        let file = self.open_moved(|path| (path == old.as_path()).then(|| target.clone()));
        self.moved(&old, &target);
        let reopen = self.moved_inside(&old, &target).or(file);
        (Out::Moved { old, target, done }, reopen)
    }

    /// The file `old` is `target` now: the open document and the lists follow it, with no read.
    pub(super) fn moved(&mut self, old: &Path, target: &Path) {
        if self.current.as_deref() == Some(old) {
            self.current = Some(target.to_path_buf());
        }
        // The file that opens has another name: its answer names the old one (DOC-12).
        if self.opening().is_some_and(|p| p == old) {
            self.drop_open();
        }
        // The note of a spec task shows as it is under its new name too (SPEC-11).
        if self.as_is.as_deref() == Some(old) {
            self.as_is = Some(target.to_path_buf());
        }
        for path in self.extra.iter_mut().filter(|p| *p == old) {
            *path = target.to_path_buf();
        }
        if let Some(note) = self.notes.edit().iter_mut().find(|n| n.path == old) {
            *note = note.renamed(target);
        }
        // A file that left the top of the notes folder, which the loads read, stays in the lists
        // as a file opened from outside it (B4B-224).
        if !self.loads_read(target) && !self.extra.iter().any(|p| p == target) {
            self.extra.push(target.to_path_buf());
        }
        self.notes_changed();
    }

    /// A load of the notes reads the file `path`: a note in the top of the notes folder.
    pub(super) fn loads_read(&self, path: &Path) -> bool {
        path.parent() == Some(self.store.dir.as_path())
            && path.extension().is_some_and(|e| e == "md")
    }

    /// The folder `old` is `target` now, by a move that the library did not follow at its ask: the
    /// notes in it, and the open document, are in the new folder (B4B-190, B4B-243).
    pub(super) fn moved_inside(&mut self, old: &Path, target: &Path) -> Option<Out> {
        let inside = |path: &Path| {
            path.strip_prefix(old)
                .ok()
                .filter(|rest| !rest.as_os_str().is_empty())
                .map(|rest| target.join(rest))
        };
        for note in self.notes.edit().iter_mut() {
            if let Some(to) = inside(&note.path) {
                *note = note.renamed(&to);
            }
        }
        // The loads look at the files of the folder under its new name (B4B-224); the open
        // document and the note of a spec task follow it too (B4B-243).
        for path in self
            .extra
            .iter_mut()
            .chain([&mut self.current, &mut self.as_is].into_iter().flatten())
        {
            if let Some(to) = inside(path) {
                *path = to;
            }
        }
        self.notes_changed();
        // The file that opens has another name: its answer would name the old one (DOC-12), so
        // the open goes on under the new name (B4B-262).
        self.open_moved(inside)
    }

    /// A path for a note with `title` in `dir` that no document of the lists has:
    /// `<dir>/<date>-<slug>.md`. The runtime gives a new note a free name when a file is there (NOTE-35).
    pub fn free_path(
        &self,
        dir: &Path,
        title: &str,
        date: chrono::NaiveDate,
        known: impl Fn(&Path) -> bool,
    ) -> PathBuf {
        let slug = Some(note_names::slug(title))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "note".to_string());
        let base = format!("{}-{slug}", date.format("%Y-%m-%d"));
        // The model knows the notes that it loaded. A file that it does not know, of a
        // worktree or of another program, can have the name: the runtime then gives the new
        // note the next free name (`writes::News::Placed`).
        let taken = |path: &Path| self.notes().iter().any(|n| n.path == path) || known(path);
        let names = iter::once(format!("{base}.md")).chain((2..).map(|n| format!("{base}-{n}.md")));
        names
            .map(|name| dir.join(name))
            .find(|path| !taken(path))
            .expect("a free name")
    }
}

/// The folder of a typed path, and its last part: `docs/zen` → (`docs`, `zen`).
fn parent_and_part(text: &str) -> (&str, &str) {
    text.rsplit_once('/').unwrap_or(("", text))
}

/// The best folder for the last part of a typed path: `docs/zen` → `docs/zendo/`. `folders` has
/// the names of the folders in each folder that the runtime listed.
pub fn complete_folder(folders: &Folders, text: &str) -> Option<String> {
    let (parent, part) = parent_and_part(text);
    if part.is_empty() {
        return None;
    }
    let names = folders.get(parent)?.as_ref()?;
    let best = rank::rank(names, part).into_iter().next()?;
    let best = best.display();
    Some(if parent.is_empty() {
        format!("{best}/")
    } else {
        format!("{parent}/{best}/")
    })
}

/// The folders in each folder of the repository that a question about a file asked for; none:
/// the answer of the runtime has not come.
pub(in crate::core) type Folders = HashMap<String, Option<Vec<PathBuf>>>;

impl Library {
    /// The folder of the typed path of the open question, when the model does not know its
    /// folders and has not asked: it counts as asked. Without a question the folders are
    /// forgotten: the next question reads them again.
    pub(super) fn folders_wanted(&mut self) -> Option<String> {
        let Some(text) = self.prompt.as_ref().and_then(FilePrompt::field) else {
            self.folders.clear();
            return None;
        };
        let parent = parent_and_part(text.text()).0.to_string();
        (!self.folders.contains_key(&parent)).then(|| {
            self.folders.insert(parent.clone(), None);
            parent
        })
    }

    pub(super) fn folders_listed(&mut self, parent: String, names: Vec<PathBuf>) {
        if self.prompt.is_some() {
            self.folders.insert(parent, Some(names));
        }
    }

    /// The best folder for the last part of a typed path, from the folders that the model knows.
    pub fn complete_folder(&self, text: &str) -> Option<String> {
        complete_folder(&self.folders, text)
    }
}

/// The new path of `old` for a typed name: in the same folder, with the old extension when the
/// name has none.
fn rename_target(old: &Path, name: &str) -> Result<PathBuf, String> {
    let name = name.trim();
    if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\']) {
        return Err("give a file name, without a folder".into());
    }
    let mut target = old.with_file_name(name);
    if target.extension().is_none()
        && let Some(ext) = old.extension()
    {
        target.set_extension(ext);
    }
    Ok(target)
}

#[cfg(test)]
#[path = "ops_tests.rs"]
mod tests;
